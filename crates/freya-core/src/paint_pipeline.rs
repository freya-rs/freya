use freya_engine::prelude::{
    BlendMode,
    Canvas,
    ClipOp,
    FontCollection,
    FontMgr,
    Paint,
    Recording,
    RenderCanvas,
    SaveLayerRec,
    SkMatrix,
    SkPoint,
    SkRect,
    blur,
};
#[cfg(feature = "experimental-incremental-painting")]
use freya_engine::prelude::{
    PathBuilder,
    RenderRecorder,
};
use torin::prelude::{
    Area,
    LayoutNode,
};

#[cfg(feature = "experimental-incremental-painting")]
use crate::geometry::{
    AreaExt,
    SkRectExt,
};
use crate::{
    data::EffectState,
    element::{
        ClipContext,
        ElementExt,
        RenderContext,
    },
    node_id::NodeId,
    prelude::Color,
    style::{
        render_callback::{
            RenderContext as FillRenderContext,
            RenderTarget,
        },
        shadow::ShadowPosition,
    },
    tree::Tree,
};

pub struct PaintPipeline<'a> {
    pub font_collection: &'a mut FontCollection,
    pub font_manager: &'a FontMgr,
    pub canvas: &'a Canvas,
    pub tree: &'a mut Tree,
    pub scale_factor: f64,
    pub background: Color,
    pub force_full: bool,
}

impl PaintPipeline<'_> {
    /// Transform an area with the accumulated scale effects of the given nodes.
    fn scale_transformed_area(tree: &Tree, mut area: Area, scale_node_ids: &[NodeId]) -> Area {
        for node_id in scale_node_ids {
            let layout_node = tree.layout.get(node_id).unwrap();
            let effect = tree.effect_state.get(node_id).unwrap();
            let node_area = layout_node.visible_area();
            let origin = effect.transform_origin.origin(&node_area);
            let scale = effect.scale.unwrap();

            area = area.translate(-origin.to_vector());
            area = area.scale(scale.x, scale.y);
            area = area.translate(origin.to_vector());
        }
        area
    }

    /// Paint a complete frame without reading or updating cached recordings.
    pub fn paint_direct(
        tree: &Tree,
        font_collection: &mut FontCollection,
        canvas: &Canvas,
        scale_factor: f64,
        background: Color,
    ) {
        canvas.clear(background);
        for layer in itertools::sorted(tree.layers.keys()) {
            for node_id in &tree.layers[layer] {
                let layout_node = tree.layout.get(node_id).unwrap();
                if layout_node.hidden {
                    continue;
                }
                let checkpoint = canvas.save();
                Self::paint_node(
                    tree,
                    font_collection,
                    scale_factor,
                    node_id,
                    layout_node,
                    RenderCanvas::Direct(canvas),
                );
                canvas.restore_to_count(checkpoint);
            }
        }
    }

    #[cfg(not(feature = "experimental-incremental-painting"))]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn paint(self) {
        Self::paint_direct(
            self.tree,
            self.font_collection,
            self.canvas,
            self.scale_factor,
            self.background,
        );
    }

    #[cfg(feature = "experimental-incremental-painting")]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn paint(mut self) {
        // Masks composite in their owner's coordinate space and are not recorded.
        if !self.tree.paint_state.mask_nodes.is_empty() {
            Self::paint_direct(
                self.tree,
                self.font_collection,
                self.canvas,
                self.scale_factor,
                self.background,
            );
            let state = &mut self.tree.paint_state;
            state.cache.clear();
            state.damage.mark_full();
            state.finish_paint();
            state.damage.mark_full();
            return;
        }

        if self.force_full {
            self.tree.paint_state.damage.mark_full();
        }

        if !self.tree.paint_state.damage.is_full() {
            self.pre_pass();
        }

        if self.tree.paint_state.damage.is_full() {
            self.paint_full();
        } else if !self.tree.paint_state.damage.is_empty() {
            self.paint_partial();
        }

        self.tree.paint_state.finish_paint();
    }

    /// Repaint everything, re-recording only the dirty and volatile nodes.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[cfg(feature = "experimental-incremental-painting")]
    fn paint_full(&mut self) {
        self.canvas.clear(self.background);
        let tree = &mut *self.tree;

        for layer in itertools::sorted(tree.layers.keys()) {
            let nodes = tree.layers.get(layer).unwrap();
            for node_id in nodes {
                let layout_node = tree.layout.get(node_id).unwrap();

                if layout_node.hidden {
                    tree.paint_state.cache.remove(node_id);
                    continue;
                }

                if !self.force_full
                    && !tree.paint_state.dirty_changed.contains(node_id)
                    && !tree.paint_state.dirty_always.contains(node_id)
                    && !tree.paint_state.dirty_invalidated.contains(node_id)
                    && let Some(recording) = tree.paint_state.cache.get(node_id)
                {
                    recording.replay(self.canvas, self.font_collection);
                    continue;
                }

                tree.paint_state.cache.remove(node_id);
                if let Some(recording) = Self::paint_node(
                    tree,
                    self.font_collection,
                    self.scale_factor,
                    node_id,
                    layout_node,
                    RenderCanvas::Recording(RenderRecorder::default()),
                ) {
                    recording.replay(self.canvas, self.font_collection);
                    tree.paint_state.cache.insert(*node_id, recording);
                }
            }
        }
    }

    /// Refresh invalid recordings and collect repaint regions.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[cfg(feature = "experimental-incremental-painting")]
    fn pre_pass(&mut self) {
        let tree = &mut *self.tree;

        let dirty_changed = &tree.paint_state.dirty_changed;
        let dirty_always = tree
            .paint_state
            .dirty_always
            .iter()
            .filter(|node_id| !dirty_changed.contains(node_id));
        let dirty_invalidated = tree.paint_state.dirty_invalidated.iter().filter(|node_id| {
            !dirty_changed.contains(node_id) && !tree.paint_state.dirty_always.contains(node_id)
        });

        for node_id in dirty_changed
            .iter()
            .chain(dirty_always)
            .chain(dirty_invalidated)
        {
            let damage_bounds =
                dirty_changed.contains(node_id) || tree.paint_state.dirty_always.contains(node_id);
            let Some(layout_node) = tree.layout.get(node_id) else {
                continue;
            };
            if !tree.elements.contains_key(node_id) {
                continue;
            }

            if let Some(old_recording) = tree.paint_state.cache.remove(node_id)
                && damage_bounds
            {
                tree.paint_state.damage.push_bounds(old_recording.bounds);
            }

            if !layout_node.hidden
                && let Some(recording) = Self::paint_node(
                    tree,
                    self.font_collection,
                    self.scale_factor,
                    node_id,
                    layout_node,
                    RenderCanvas::Recording(RenderRecorder::default()),
                )
            {
                if damage_bounds {
                    tree.paint_state.damage.push_bounds(recording.bounds);
                }
                tree.paint_state.cache.insert(*node_id, recording);
            }
        }

        hotpath::measure_block!("Backdrop Damage", {
            let paint_state = &mut tree.paint_state;
            let mut backdrop_nodes: Vec<(i16, NodeId)> = paint_state
                .cache
                .iter()
                .filter(|(_, recording)| recording.samples_backdrop)
                .map(|(node_id, _)| {
                    let layer = tree
                        .layer_state
                        .get(node_id)
                        .map(|layer_state| layer_state.layer)
                        .unwrap_or_default();
                    (layer, *node_id)
                })
                .collect();
            backdrop_nodes.sort_unstable();

            // Expand until overlapping backdrop sampling regions stop growing the damage.
            loop {
                let mut expanded = false;
                for (_, node_id) in &backdrop_nodes {
                    match paint_state.cache[node_id].bounds {
                        Some(bounds) => {
                            if paint_state.damage.intersects(&bounds)
                                && !paint_state.damage.contains(&bounds)
                            {
                                paint_state.damage.push(bounds);
                                expanded = true;
                            }
                        }
                        None => {
                            paint_state.damage.mark_full();
                            return;
                        }
                    }
                }
                if !expanded {
                    break;
                }
            }
        });
    }

    /// Repaint only the damaged regions, replaying cached recordings.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[cfg(feature = "experimental-incremental-painting")]
    fn paint_partial(&mut self) {
        let paint_state = &self.tree.paint_state;
        let damage = &paint_state.damage;
        let checkpoint = self.canvas.save();

        if let [single_rect] = damage.rects() {
            self.canvas
                .clip_rect(single_rect.round_out().to_skia(), ClipOp::Intersect, false);
        } else {
            let mut damage_path = PathBuilder::new();
            for rect in damage.rects() {
                damage_path.add_rect(rect.round_out().to_skia(), None, None);
            }
            self.canvas
                .clip_path(&damage_path.detach(), ClipOp::Intersect, false);
        }

        // `canvas.clear` ignores clips, so the background is painted with a draw.
        self.canvas.draw_color(self.background, BlendMode::Src);

        for layer in itertools::sorted(self.tree.layers.keys()) {
            let nodes = self.tree.layers.get(layer).unwrap();
            for node_id in nodes {
                let layout_node = self.tree.layout.get(node_id).unwrap();
                if layout_node.hidden {
                    continue;
                }
                let Some(recording) = paint_state.cache.get(node_id) else {
                    continue;
                };
                let intersects = match recording.bounds {
                    Some(bounds) => damage.intersects(&bounds),
                    None => true,
                };
                if intersects {
                    recording.replay(self.canvas, self.font_collection);
                }
            }
        }

        self.canvas.restore_to_count(checkpoint);
    }

    fn apply_rotations(tree: &Tree, effect_state: &EffectState, recorder: &mut RenderCanvas<'_>) {
        for node_id in effect_state.rotations.iter() {
            let Some(layout_node) = tree.layout.get(node_id) else {
                continue;
            };
            let Some(effect) = tree.effect_state.get(node_id) else {
                continue;
            };
            let Some(rotation) = effect.rotation else {
                continue;
            };
            let origin = effect.transform_origin.origin(&layout_node.visible_area());
            let mut matrix = SkMatrix::new_identity();
            matrix.set_rotate(rotation, Some(SkPoint::new(origin.x, origin.y)));
            recorder.concat(matrix);
        }
    }

    fn apply_scales(tree: &Tree, effect_state: &EffectState, recorder: &mut RenderCanvas<'_>) {
        for node_id in effect_state.scales.iter() {
            let Some(layout_node) = tree.layout.get(node_id) else {
                continue;
            };
            let Some(effect) = tree.effect_state.get(node_id) else {
                continue;
            };
            let Some(scale) = effect.scale else { continue };
            let origin = effect.transform_origin.origin(&layout_node.visible_area());
            recorder.translate(origin.x, origin.y);
            recorder.scale(scale.x, scale.y);
            recorder.translate(-origin.x, -origin.y);
        }
    }

    fn apply_mask(
        tree: &Tree,
        canvas: &Canvas,
        font_collection: &mut FontCollection,
        scale_factor: f64,
        node_id: &NodeId,
    ) {
        let Some(layout_node) = tree.layout.get(node_id) else {
            return;
        };
        let Some(effect) = tree
            .elements
            .get(node_id)
            .and_then(|element| element.effect())
        else {
            return;
        };
        let Some(mask) = &effect.mask else { return };

        let area = layout_node.visible_area();
        let bounds = SkRect::new(area.min_x(), area.min_y(), area.max_x(), area.max_y());
        let mut paint = Paint::default();
        paint.set_blend_mode(BlendMode::DstIn);

        let checkpoint = canvas.save();
        canvas.save_layer(&SaveLayerRec::default().bounds(&bounds).paint(&paint));
        canvas.clip_rect(bounds, ClipOp::Intersect, true);
        if let Some(callback) = mask.render_callback() {
            if let Some(text_style_state) = tree.text_style_state.get(node_id) {
                callback.call(&mut FillRenderContext {
                    target: RenderTarget::Background {
                        canvas,
                        font_collection,
                    },
                    scale_factor,
                    origin: area.origin,
                    size: area.size,
                    text_style_state,
                });
            }
        } else {
            let mut paint = Paint::default();
            mask.apply_to_paint(&mut paint, area);
            canvas.draw_rect(bounds, &paint);
        }
        canvas.restore_to_count(checkpoint);
    }

    fn layer_bounds(element: &dyn ElementExt, area: &Area, scale_factor: f32) -> SkRect {
        let mut bounds = *element.render_rect(area, scale_factor).rect();
        for shadow in element.style().shadows.iter() {
            if shadow.position == ShadowPosition::Normal {
                let outset_x = shadow.x.abs() + shadow.spread + shadow.blur;
                let outset_y = shadow.y.abs() + shadow.spread + shadow.blur;
                bounds = bounds.with_outset((outset_x * scale_factor, outset_y * scale_factor));
            }
        }
        bounds
    }

    /// Paint a node and its inherited effects unless it is fully clipped.
    fn paint_node(
        tree: &Tree,
        font_collection: &mut FontCollection,
        scale_factor: f64,
        node_id: &NodeId,
        layout_node: &LayoutNode,
        mut recorder: RenderCanvas<'_>,
    ) -> Option<Recording> {
        let element = tree.elements.get(node_id).unwrap();
        let effect_state = tree.effect_state.get(node_id);
        if !element.paints_content() && effect_state.is_none_or(|effect| effect.blur.is_none()) {
            return None;
        }
        let text_style_state = tree.text_style_state.get(node_id).unwrap();
        let masks = effect_state.map_or(&[][..], |effect| effect.masks.as_ref());
        let base_matrix = match &recorder {
            RenderCanvas::Direct(canvas) if !masks.is_empty() => Some(canvas.local_to_device()),
            _ => None,
        };

        if let Some(effect_state) = effect_state {
            let visible_area = Self::scale_transformed_area(
                tree,
                layout_node.visible_area(),
                &effect_state.scales,
            );

            let mut clipped_away = false;
            hotpath::measure_block!("Element Clipping", {
                for clip_node_id in effect_state.clips.iter() {
                    let clip_element = tree.elements.get(clip_node_id).unwrap();
                    let clip_layout_node = tree.layout.get(clip_node_id).unwrap();
                    let clip_effect = tree.effect_state.get(clip_node_id).unwrap();
                    let transformed_clip_area = Self::scale_transformed_area(
                        tree,
                        clip_layout_node.visible_area(),
                        &clip_effect.scales,
                    );

                    if !visible_area.intersects(&transformed_clip_area) {
                        clipped_away = true;
                        break;
                    }

                    clip_element.clip(ClipContext {
                        recorder: &mut recorder,
                        visible_area: &transformed_clip_area,
                        scale_factor,
                    });
                }
            });
            if clipped_away {
                return None;
            }

            Self::apply_rotations(tree, effect_state, &mut recorder);
            let scale_factor = scale_factor as f32;

            // Composite backdrop blur before opacity so it samples the content underneath.
            if let Some(blur_radius) = effect_state.blur {
                let render_rect = element.render_rect(&visible_area, scale_factor);
                let style = element.style();
                let blur_sigma = (blur_radius * scale_factor, blur_radius * scale_factor);
                let image_filter = blur(blur_sigma, None, None, render_rect.rect());
                if let Some(image_filter) = image_filter {
                    recorder.save();
                    if style.corner_radius.is_round() {
                        recorder.clip_rrect(render_rect, ClipOp::Intersect, true);
                    }
                    recorder.backdrop_blur(*render_rect.rect(), image_filter, blur_sigma);
                    recorder.restore();
                    recorder.restore();
                }
            }

            let opacity = effect_state
                .opacities
                .iter()
                .fold(1., |acc, opacity| acc * opacity);
            if opacity < 1. {
                let bounds = Self::layer_bounds(element.as_ref(), &visible_area, scale_factor);
                recorder.save_layer(bounds, Some(opacity));
            }

            Self::apply_scales(tree, effect_state, &mut recorder);
        }

        if base_matrix.is_some() {
            let bounds = Self::layer_bounds(
                element.as_ref(),
                &layout_node.visible_area(),
                scale_factor as f32,
            );
            recorder.save_layer(bounds, None);
        }

        #[cfg(feature = "experimental-incremental-painting")]
        let layout_bounds = match &recorder {
            RenderCanvas::Recording(recorder) => Some(
                recorder
                    .transform()
                    .map_rect(layout_node.visible_area().round_out().to_skia())
                    .0,
            ),
            RenderCanvas::Direct(_) => None,
        };
        hotpath::measure_block!("Element Render", {
            element.render(RenderContext {
                font_collection,
                recorder: &mut recorder,
                layout_node,
                text_style_state,
                scale_factor,
            });
        });

        if let (Some(base_matrix), RenderCanvas::Direct(canvas)) = (base_matrix, &recorder) {
            for mask_id in masks {
                let checkpoint = canvas.save();
                canvas.set_matrix(&base_matrix);
                if let Some(effect) = tree.effect_state.get(mask_id) {
                    let mut recorder = RenderCanvas::Direct(canvas);
                    Self::apply_rotations(tree, effect, &mut recorder);
                    Self::apply_scales(tree, effect, &mut recorder);
                }
                Self::apply_mask(tree, canvas, font_collection, scale_factor, mask_id);
                canvas.restore_to_count(checkpoint);
            }
        }

        #[cfg(feature = "experimental-incremental-painting")]
        if let RenderCanvas::Recording(recorder) = recorder {
            let mut recording = recorder.finish();
            if recording.bounds.is_some_and(|bounds| bounds.is_empty())
                && let Some(layout_bounds) = layout_bounds
            {
                recording.bounds = Some(layout_bounds.to_torin().round_out());
            }
            return Some(recording);
        }
        None
    }
}
