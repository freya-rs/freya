use freya_core::{
    damage::{
        Damage,
        PaintMemory,
    },
    integration::*,
    prelude::*,
};
use freya_engine::prelude::{
    BlendMode,
    FontCollection,
    FontMgr,
    Paint,
    SamplingOptions,
    SkRect,
    SkSurface,
    TypefaceFontProvider,
    raster_n32_premul,
};
use torin::{
    prelude::Size2D,
    size::Size,
};

const WIDTH: f32 = 400.;
const HEIGHT: f32 = 300.;

/// Cells that stay as they are and one square that changes with the state.
fn app() -> Element {
    let lit = use_consume::<State<bool>>();

    rect()
        .width(Size::fill())
        .height(Size::fill())
        .padding(8.)
        .spacing(4.)
        .children((0..6).map(|row| {
            rect()
                .horizontal()
                .spacing(4.)
                .children((0..6).map(move |column| {
                    rect()
                        .width(Size::px(56.))
                        .height(Size::px(28.))
                        .corner_radius(6.)
                        .background((255, 255, 255))
                        .shadow((0., 1., 3., 0., (0, 0, 0, 40)))
                        .child(format!("{row}:{column}"))
                        .into_element()
                }))
                .into_element()
        }))
        .child(
            rect()
                .width(Size::px(28.))
                .height(Size::px(28.))
                .corner_radius(6.)
                .background(if lit() {
                    (205, 86, 86)
                } else {
                    (246, 240, 240)
                }),
        )
        .into()
}

/// A window that keeps its last frame and draws again only the damage, as `freya-winit` does.
struct Window {
    runner: Runner,
    lit: State<bool>,
    tree: Tree,
    nodes_state: NodesState<NodeId>,
    font_collection: FontCollection,
    font_manager: FontMgr,
    memory: PaintMemory,
    kept: SkSurface,
    part: SkSurface,
}

impl Window {
    fn new() -> Self {
        let mut runner = Runner::new(app);
        let lit = runner.provide_root_context(|| State::create(false));
        let mut font_collection = FontCollection::new();
        let font_manager: FontMgr = TypefaceFontProvider::new().into();
        font_collection.set_default_font_manager(FontMgr::default(), None);
        font_collection.set_dynamic_font_manager(font_manager.clone());
        let mut window = Self {
            runner,
            lit,
            tree: Tree::default(),
            nodes_state: NodesState::default(),
            font_collection,
            font_manager,
            memory: PaintMemory::default(),
            kept: surface(),
            part: surface(),
        };
        window.update();
        window
    }

    fn update(&mut self) {
        let (events_sender, _events_receiver) = futures_channel::mpsc::unbounded();
        self.tree
            .apply_mutations(self.runner.sync_and_update(), 1.0);
        self.tree.measure_layout(
            Size2D::new(WIDTH, HEIGHT),
            &mut self.font_collection,
            &self.font_manager,
            &events_sender,
            &mut self.nodes_state,
            1.0,
            &default_fonts(),
        );
    }

    fn toggle(&mut self) {
        self.lit.toggle();
        self.update();
    }

    fn pipeline<'a>(&'a mut self, surface: &'a mut SkSurface) -> RenderPipeline<'a> {
        RenderPipeline {
            font_collection: &mut self.font_collection,
            font_manager: &self.font_manager,
            tree: &self.tree,
            canvas: surface.canvas(),
            scale_factor: 1.0,
            background: Color::WHITE,
        }
    }

    /// Draw the next frame into the kept one and tell what was drawn again.
    fn frame(&mut self) -> Damage {
        let damage = self.memory.damage(
            &mut self.tree,
            Size2D::new(WIDTH, HEIGHT),
            Color::WHITE,
            1.0,
        );
        match damage {
            Damage::Nothing => {}
            Damage::Everything => {
                let mut kept = self.kept.clone();
                self.pipeline(&mut kept).render();
            }
            Damage::Area(area) => {
                let mut part = self.part.clone();
                RenderPipeline {
                    font_collection: &mut self.font_collection,
                    font_manager: &self.font_manager,
                    tree: &self.tree,
                    canvas: part.canvas(),
                    scale_factor: 1.0,
                    background: Color::WHITE,
                }
                .render_area(area, &self.memory);
                let mut copy = Paint::default();
                copy.set_blend_mode(BlendMode::Src);
                let canvas = self.kept.canvas();
                let layer = canvas.save();
                canvas.clip_rect(
                    SkRect::new(area.min_x(), area.min_y(), area.max_x(), area.max_y()),
                    None,
                    false,
                );
                part.draw(canvas, (0, 0), SamplingOptions::default(), Some(&copy));
                canvas.restore_to_count(layer);
            }
        }
        damage
    }

    /// The pixels of the kept frame, and those of the same frame drawn whole.
    fn kept_and_whole(&mut self) -> (Vec<u8>, Vec<u8>) {
        let mut whole = surface();
        self.pipeline(&mut whole).render();
        let mut kept = self.kept.clone();
        (pixels(&mut kept), pixels(&mut whole))
    }
}

fn surface() -> SkSurface {
    raster_n32_premul((WIDTH as i32, HEIGHT as i32)).expect("Failed to create the surface.")
}

fn pixels(surface: &mut SkSurface) -> Vec<u8> {
    surface
        .peek_pixels()
        .and_then(|pixmap| pixmap.bytes().map(<[u8]>::to_vec))
        .expect("A raster surface has pixels.")
}

#[test]
fn a_part_drawn_again_gives_the_frame_drawn_whole() {
    let mut window = Window::new();
    assert_eq!(window.frame(), Damage::Everything);

    for _ in 0..3 {
        window.toggle();
        let Damage::Area(area) = window.frame() else {
            panic!("one small square changed, the damage has to be a part of the window");
        };
        assert!(area.area() < WIDTH * HEIGHT / 10.);
        let (kept, whole) = window.kept_and_whole();
        assert!(
            kept == whole,
            "the kept frame differs from the frame drawn whole"
        );
    }

    assert_eq!(window.frame(), Damage::Nothing);
}

#[test]
fn changes_made_while_nobody_asks_draw_everything() {
    let mut window = Window::new();
    assert_eq!(window.frame(), Damage::Everything);
    window.toggle();
    assert!(matches!(window.frame(), Damage::Area(_)));

    // The window rested: the frame drawn meanwhile did not go through the memory.
    window.memory.forget(&mut window.tree);
    window.toggle();
    assert_eq!(window.frame(), Damage::Everything);
    let (kept, whole) = window.kept_and_whole();
    assert!(
        kept == whole,
        "the kept frame differs from the frame drawn whole"
    );

    window.toggle();
    assert!(matches!(window.frame(), Damage::Area(_)));
    let (kept, whole) = window.kept_and_whole();
    assert!(
        kept == whole,
        "the kept frame differs from the frame drawn whole"
    );
}
