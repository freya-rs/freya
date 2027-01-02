use euclid::Length;
use torin::{
    prelude::*,
    test_utils::*,
};

#[test]
pub fn content_wrap_horizontal() {
    let (mut layout, mut measurer) = test_utils();

    let mut mocked_tree = TestingTree::default();
    let mut root = Node::from_size_and_direction(
        Size::Pixels(Length::new(300.0)),
        Size::Pixels(Length::new(200.0)),
        Direction::Horizontal,
    );
    root.content = Content::Wrap { wrap_spacing: None };

    mocked_tree.add(0, None, vec![1, 2, 3], root);

    mocked_tree.add(
        1,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        2,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        3,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );

    layout.measure(
        0,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(1000.0, 1000.0)),
        &mut measurer,
        &mocked_tree,
    );

    assert_eq!(
        layout.get(&1).unwrap().area,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(150.0, 20.0)),
    );

    assert_eq!(
        layout.get(&2).unwrap().area,
        Rect::new(Point2D::new(150.0, 0.0), Size2D::new(150.0, 20.0)),
    );

    assert_eq!(
        layout.get(&3).unwrap().area,
        Rect::new(Point2D::new(0.0, 20.0), Size2D::new(150.0, 20.0)),
    );
}

#[test]
pub fn content_wrap_vertical() {
    let (mut layout, mut measurer) = test_utils();

    let mut mocked_tree = TestingTree::default();

    mocked_tree.add(
        0,
        None,
        vec![1, 2],
        Node::from_size_and_content(
            Size::Pixels(Length::new(200.0)),
            Size::Pixels(Length::new(200.0)),
            Content::Wrap { wrap_spacing: None },
        ),
    );

    mocked_tree.add(
        1,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(100.0)),
            Size::Pixels(Length::new(150.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        2,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(100.0)),
            Size::Pixels(Length::new(150.0)),
            Direction::Vertical,
        ),
    );

    layout.measure(
        0,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(1000.0, 1000.0)),
        &mut measurer,
        &mocked_tree,
    );

    assert_eq!(
        layout.get(&1).unwrap().area,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(100.0, 150.0)),
    );

    assert_eq!(
        layout.get(&2).unwrap().area,
        Rect::new(Point2D::new(100.0, 0.0), Size2D::new(100.0, 150.0)),
    );
}

#[test]
pub fn content_wrap_horizontal_with_spacing() {
    let (mut layout, mut measurer) = test_utils();

    let mut mocked_tree = TestingTree::default();
    let mut root = Node::from_size_and_direction(
        Size::Pixels(Length::new(300.0)),
        Size::Pixels(Length::new(200.0)),
        Direction::Horizontal,
    );
    root.content = Content::Wrap {
        wrap_spacing: Some(10.0),
    };

    mocked_tree.add(0, None, vec![1, 2, 3], root);

    mocked_tree.add(
        1,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        2,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        3,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(150.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );

    layout.measure(
        0,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(1000.0, 1000.0)),
        &mut measurer,
        &mocked_tree,
    );

    assert_eq!(
        layout.get(&1).unwrap().area,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(150.0, 20.0)),
    );

    assert_eq!(
        layout.get(&2).unwrap().area,
        Rect::new(Point2D::new(150.0, 0.0), Size2D::new(150.0, 20.0)),
    );

    // Third child wraps to y=20+10=30 due to wrap_spacing of 10.0
    assert_eq!(
        layout.get(&3).unwrap().area,
        Rect::new(Point2D::new(0.0, 30.0), Size2D::new(150.0, 20.0)),
    );
}

/// Stands in for a text of three 40 px words: it wraps to the width it is offered and, like a paragraph, takes a
/// whole number of words per line.
struct Words;

impl LayoutMeasurer<usize> for Words {
    fn measure(
        &mut self,
        _node_id: usize,
        _node: &Node,
        size: &Size2D,
    ) -> Option<(Size2D, std::rc::Rc<dyn std::any::Any>)> {
        let per_line = ((size.width / 40.0).floor() as usize).clamp(1, 3);
        let lines = 3_usize.div_ceil(per_line);
        Some((
            Size2D::new(per_line as f32 * 40.0, lines as f32 * 20.0),
            std::rc::Rc::new(()),
        ))
    }

    fn should_hook_measurement(&mut self, node_id: usize) -> bool {
        node_id == 2
    }

    fn should_measure_inner_children(&mut self, _node_id: usize) -> bool {
        true
    }
}

#[test]
pub fn content_wrap_moves_a_child_that_wraps_itself_to_the_next_line_whole() {
    let (mut layout, _) = test_utils();
    let mut measurer = Some(Words);

    let mut mocked_tree = TestingTree::default();
    let mut root = Node::from_size_and_direction(
        Size::Pixels(Length::new(300.0)),
        Size::Pixels(Length::new(200.0)),
        Direction::Horizontal,
    );
    root.content = Content::Wrap { wrap_spacing: None };

    mocked_tree.add(0, None, vec![1, 2], root);
    mocked_tree.add(
        1,
        Some(0),
        vec![],
        Node::from_size_and_direction(
            Size::Pixels(Length::new(200.0)),
            Size::Pixels(Length::new(20.0)),
            Direction::Vertical,
        ),
    );
    mocked_tree.add(
        2,
        Some(0),
        vec![],
        Node::from_size_and_direction(Size::Inner, Size::Inner, Direction::Vertical),
    );

    layout.measure(
        0,
        Rect::new(Point2D::new(0.0, 0.0), Size2D::new(1000.0, 1000.0)),
        &mut measurer,
        &mocked_tree,
    );

    // The words need 120 px on one line and 100 px are left on the first row: the text goes to the second row
    // at its own size, rather than squeezing into the 100 px as two lines.
    assert_eq!(
        layout.get(&2).unwrap().area,
        Rect::new(Point2D::new(0.0, 20.0), Size2D::new(120.0, 20.0)),
    );
}
