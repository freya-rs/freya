use std::collections::HashMap;

use freya::prelude::*;
use freya_engine::prelude::VariationCoordinate;
use freya_testing::prelude::*;

#[test]
fn font_axis_changes_relayout_labels_and_preserve_span_overrides() {
    fn app() -> impl IntoElement {
        let mut expanded = use_state(|| false);
        let on_press = move |_| expanded.set(true);
        let width = if expanded() { 125. } else { 50. };

        rect()
            .font_family("Variable")
            .font_size(30.)
            .font_variation(("wdth", width))
            .font_variation(("wght", 650.))
            .child(label().on_press(on_press).text("abcabc"))
            .child(
                paragraph().span("a").span(
                    Span::new("b")
                        .font_variation(("wdth", 100.))
                        .font_variation(("wdth", 200.))
                        .font_variation(("wdth", f32::NAN)),
                ),
            )
    }

    let mut test = launch_test(app);
    test.set_fonts(HashMap::from([(
        "Variable",
        include_bytes!("../../../examples/fonts/Variable.ttf").as_slice(),
    )]));
    test.sync_and_update();

    let label_area = |test: &TestingRunner| {
        test.find(|node, element| Label::try_downcast(element).map(|_| node.layout().area))
            .expect("label should be in the tree")
    };
    let assert_span_axes = |test: &TestingRunner, inherited_width| {
        let holder = test
            .find(|_, element| Paragraph::try_downcast(element).map(|element| element.sk_paragraph))
            .expect("paragraph should be in the tree");
        let holder_data = holder.0.borrow();
        let paragraph = &holder_data
            .as_ref()
            .expect("paragraph should be laid out")
            .paragraph;

        for (index, width) in [(0, inherited_width), (1, 200.)] {
            let coordinates = paragraph
                .get_font_at(index)
                .typeface()
                .variation_design_position()
                .unwrap();
            assert!(coordinates.iter().any(|coordinate| {
                coordinate.axis == VariationCoordinate::wdth && coordinate.value == width
            }));
            assert!(coordinates.iter().any(|coordinate| {
                coordinate.axis == VariationCoordinate::wght && coordinate.value == 650.
            }));
        }
    };

    let before = label_area(&test);
    assert_span_axes(&test, 50.);

    test.click_cursor(((before.min_x() + 1.) as f64, (before.min_y() + 1.) as f64));

    assert!(label_area(&test).width() > before.width());
    assert_span_axes(&test, 125.);
}
