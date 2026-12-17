use freya_core::prelude::*;
use torin::prelude::{
    Area,
    CursorPoint,
    Position,
    Size,
};

/// HSV-based color picker with a saturation/value gradient and a hue bar.
///
/// ## Example
///
/// ```rust
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     let mut color = use_state(|| Color::from_hsv(0.0, 1.0, 1.0));
///     ColorPicker::new(move |selected| color.set(selected)).value(color())
/// }
/// ```
///
/// See the [interactive components demo](https://freyaui.dev/demo).
#[derive(Clone, PartialEq)]
pub struct ColorPicker {
    value: Color,
    on_change: EventHandler<Color>,
    width: Size,
    key: DiffKey,
}

impl KeyExt for ColorPicker {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl ColorPicker {
    pub fn new(on_change: impl Into<EventHandler<Color>>) -> Self {
        Self {
            value: Color::WHITE,
            on_change: on_change.into(),
            width: Size::px(220.),
            key: DiffKey::None,
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn width(mut self, width: impl Into<Size>) -> Self {
        self.width = width.into();
        self
    }

    fn saturation_value_gradient(hue: Color, indicator: Rect) -> Rect {
        rect()
            .height(Size::px(140.))
            .width(Size::fill())
            .child(
                rect()
                    .expanded()
                    .corner_radius(4.)
                    .overflow(Overflow::Clip)
                    .background(
                        LinearGradient::new()
                            .angle(-90.)
                            .stop((Color::WHITE, 0.))
                            .stop((hue, 100.)),
                    )
                    .child(
                        rect()
                            .position(Position::new_absolute())
                            .expanded()
                            .background(
                                LinearGradient::new()
                                    .stop((Color::TRANSPARENT, 0.))
                                    .stop((Color::BLACK, 100.)),
                            ),
                    ),
            )
            .child(indicator)
    }

    fn hue_gradient(indicator: Rect) -> Rect {
        rect()
            .height(Size::px(18.))
            .width(Size::fill())
            .corner_radius(4.)
            .background(
                LinearGradient::new()
                    .angle(-90.)
                    .stop(((255, 0, 0), 0.))
                    .stop(((255, 255, 0), 16.))
                    .stop(((0, 255, 0), 33.))
                    .stop(((0, 255, 255), 50.))
                    .stop(((0, 0, 255), 66.))
                    .stop(((255, 0, 255), 83.))
                    .stop(((255, 0, 0), 100.)),
            )
            .child(indicator)
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum DragTarget {
    #[default]
    None,
    SaturationValue,
    Hue,
}

impl Component for ColorPicker {
    fn render(&self) -> impl IntoElement {
        let mut color = use_state(|| self.value);
        let mut selection = use_state(|| self.value.to_hsv());
        let mut previous_value = use_state(|| self.value);
        let mut dragging = use_state(DragTarget::default);
        let mut saturation_value_area = use_state(Area::default);
        let mut hue_area = use_state(Area::default);

        if *previous_value.peek() != self.value {
            previous_value.set(self.value);
            if *color.peek() != self.value {
                selection.set_if_modified(self.value.to_hsv());
                color.set(self.value);
            }
        }

        let mut update = {
            let on_change = self.on_change.clone();
            move |target: DragTarget, coordinates: CursorPoint| {
                let mut hsv = *selection.peek();
                match target {
                    DragTarget::SaturationValue => {
                        let area = saturation_value_area.peek().to_f64();
                        if area.is_empty() {
                            return;
                        }
                        hsv.s =
                            ((coordinates.x - area.min_x()) / area.width()).clamp(0., 1.) as f32;
                        hsv.v = 1.0
                            - ((coordinates.y - area.min_y()) / area.height()).clamp(0., 1.) as f32;
                    }
                    DragTarget::Hue => {
                        let area = hue_area.peek().to_f64();
                        if area.is_empty() {
                            return;
                        }
                        let fraction =
                            ((coordinates.x - area.min_x()) / area.width()).clamp(0., 1.);
                        hsv.h = fraction as f32 * 360.0;
                    }
                    DragTarget::None => return,
                }
                selection.set_if_modified(hsv);
                let alpha = color.peek().a();
                let new_color = Color::from_hsv(hsv.h % 360.0, hsv.s, hsv.v).with_a(alpha);
                color.set_if_modified_and_then(new_color, || on_change.call(new_color));
            }
        };
        let start_drag = |target: DragTarget| {
            let mut update = update.clone();
            move |event: Event<PointerEventData>| {
                if event.data().is_primary() {
                    dragging.set(target);
                    update(target, event.global_location());
                    event.stop_propagation();
                    event.prevent_default();
                }
            }
        };
        let on_saturation_value_pointer_down = start_drag(DragTarget::SaturationValue);
        let on_hue_pointer_down = start_drag(DragTarget::Hue);
        let on_global_pointer_move =
            move |event: Event<PointerEventData>| update(*dragging.peek(), event.global_location());
        let on_global_pointer_up = move |_: Event<PointerEventData>| {
            dragging.set_if_modified(DragTarget::None);
        };
        let on_saturation_value_sized = move |event: Event<SizedEventData>| {
            saturation_value_area.set_if_modified(event.area);
        };
        let on_hue_sized = move |event: Event<SizedEventData>| {
            hue_area.set_if_modified(event.area);
        };

        let hsv = selection();
        let hue_color = Color::from_hsv(hsv.h % 360.0, 1.0, 1.0);
        let saturation_value_size = saturation_value_area().size;
        let saturation_value_indicator = rect()
            .position(
                Position::new_absolute()
                    .left(hsv.s * saturation_value_size.width - 7.)
                    .top((1.0 - hsv.v) * saturation_value_size.height - 7.),
            )
            .layer(3)
            .width(Size::px(14.))
            .height(Size::px(14.))
            .corner_radius(7.)
            .background(color())
            .border(
                Border::new()
                    .fill(Color::WHITE)
                    .width(2.)
                    .alignment(BorderAlignment::Inner),
            )
            .shadow(Shadow::new().blur(4.).color((0, 0, 0, 0.4)));
        let hue_indicator = rect()
            .position(
                Position::new_absolute()
                    .left(hsv.h / 360.0 * hue_area().width() - 3.)
                    .top(-1.),
            )
            .layer(3)
            .width(Size::px(6.))
            .height(Size::px(20.))
            .corner_radius(3.)
            .background(hue_color)
            .border(
                Border::new()
                    .fill(Color::WHITE)
                    .width(2.)
                    .alignment(BorderAlignment::Inner),
            )
            .shadow(Shadow::new().blur(4.).color((0, 0, 0, 0.4)));

        rect()
            .width(self.width.clone())
            .spacing(8.)
            .on_global_pointer_move(on_global_pointer_move)
            .on_global_pointer_up(on_global_pointer_up)
            .child(
                Self::saturation_value_gradient(hue_color, saturation_value_indicator)
                    .on_sized(on_saturation_value_sized)
                    .on_pointer_down(on_saturation_value_pointer_down),
            )
            .child(
                Self::hue_gradient(hue_indicator)
                    .on_sized(on_hue_sized)
                    .on_pointer_down(on_hue_pointer_down),
            )
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}
