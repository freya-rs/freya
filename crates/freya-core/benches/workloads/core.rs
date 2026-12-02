use std::hint::black_box;

use freya_core::{
    accessibility::tree::AccessibilityTree,
    integration::*,
    prelude::*,
};
use freya_engine::prelude::{
    FontCollection,
    FontMgr,
    TypefaceFontProvider,
};
use ragnarok::{
    EventsExecutorRunner,
    EventsMeasurerRunner,
};
use torin::{
    prelude::Size2D,
    size::Size,
};

pub(crate) const ROWS: usize = 1000;
pub(crate) const SPARSE_ROWS: usize = 10_000;
const CONTAINERS: usize = 100;
const CASCADE_ROWS: usize = 100;
const GRID_SIDE: usize = 30;
const ITERATIONS: usize = 30;

pub(crate) fn bench<T>(name: &'static str, mut scenario: impl FnMut() -> T) {
    let started = std::time::Instant::now();
    for _ in 0..ITERATIONS {
        hotpath::measure_block!(name, {
            black_box(scenario());
        });
    }
    println!(
        "{name}: {:?} per iteration",
        started.elapsed() / ITERATIONS as u32
    );
}

fn mounted_runner(app: impl Fn() -> Element + 'static) -> (Runner, Tree, NodeId) {
    let mut runner = Runner::new(app);
    let mut tree = Tree::default();
    tree.apply_mutations(runner.sync_and_update(), 1.0);
    let target = tree
        .listeners
        .get(&EventName::MouseUp)
        .and_then(|listeners| listeners.first().copied())
        .expect("no mouse up listener was registered");
    (runner, tree, target)
}

fn update(runner: &mut Runner, tree: &mut Tree, target: NodeId, event: EventName) {
    runner.handle_event(
        target,
        event,
        EventType::Mouse(MouseEventData::default()),
        false,
    );
    tree.apply_mutations(runner.sync_and_update(), 1.0);
}

fn build_row(index: usize) -> Element {
    rect()
        .horizontal()
        .width(Size::px(300.0))
        .height(Size::px(40.0))
        .padding(8.0)
        .spacing(4.0)
        .background((250, 250, 250))
        .corner_radius(6.0)
        .child(
            label()
                .text(format!("Row {index}"))
                .font_size(14.0)
                .max_lines(1),
        )
        .child(
            rect()
                .width(Size::px(24.0))
                .height(Size::px(24.0))
                .corner_radius(12.0)
                .background((0, 119, 255)),
        )
        .into_element()
}

#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn elements() {
    bench("elements: build 1000 rows", || {
        rect()
            .vertical()
            .expanded()
            .spacing(2.0)
            .children((0..ROWS).map(build_row))
            .into_element()
    });
}

#[derive(Clone, Copy)]
pub(crate) enum RunnerReorder {
    None,
    Rotate,
    SwapTail,
}

fn runner_app(reorder: RunnerReorder, row_count: usize) -> Element {
    let mut version = use_state(|| 0u64);
    let version_value = *version.read() as usize;

    rect()
        .on_mouse_up(move |_| *version.write() += 1)
        .children((0..row_count).map(|slot| {
            let index = match reorder {
                RunnerReorder::None => slot,
                RunnerReorder::Rotate => (slot + version_value) % row_count,
                RunnerReorder::SwapTail if version_value % 2 == 1 && slot == row_count - 2 => {
                    row_count - 1
                }
                RunnerReorder::SwapTail if version_value % 2 == 1 && slot == row_count - 1 => {
                    row_count - 2
                }
                RunnerReorder::SwapTail => slot,
            };
            rect()
                .key(index)
                .child(label().text(format!("Row {index}")))
                .into_element()
        }))
        .into()
}

pub(crate) fn mount_flat() {
    bench("mount flat rows", || {
        mounted_runner(|| runner_app(RunnerReorder::None, ROWS))
    });
}

pub(crate) fn mount_nested() {
    bench("runner: mount 1000 nested components", || {
        mounted_runner(|| {
            rect()
                .on_mouse_up(|_| {})
                .children((0..ROWS).map(|index| {
                    rect()
                        .key(index)
                        .child(freya::helpers::from_fn_captured(move || {
                            rect().child(format!("Row {index}")).into()
                        }))
                }))
                .into()
        })
    });
}

pub(crate) fn reconcile(reorder: RunnerReorder, row_count: usize) {
    let (mut runner, mut tree, target) = mounted_runner(move || runner_app(reorder, row_count));
    bench("reconcile rows", || {
        update(&mut runner, &mut tree, target, EventName::MouseUp)
    });
}

fn cascade_app() -> Element {
    let mut color_version = use_state(|| 0u64);
    let mut effect_version = use_state(|| 0u64);
    let mut layer_version = use_state(|| 0u64);

    rect()
        .color((255, (*color_version.read() % 255) as u8, 0))
        .opacity(0.5 + (*effect_version.read() % 4) as f32 * 0.1)
        .layer((*layer_version.read() % 4) as i16)
        .on_mouse_up(move |_| *color_version.write() += 1)
        .on_mouse_down(move |_| *effect_version.write() += 1)
        .on_mouse_move(move |_| *layer_version.write() += 1)
        .children((0..CONTAINERS).map(|container| {
            rect()
                .key(container)
                .font_size(14.0 + (container % 4) as f32)
                .children(
                    (0..CASCADE_ROWS)
                        .map(|row| rect().key(row).color((row as u8, 100, container as u8))),
                )
                .into_element()
        }))
        .into()
}

pub(crate) fn mount_grid() {
    bench("mount nested grid", || mounted_runner(cascade_app));
}

pub(crate) fn measure_layout(tree: &mut Tree) {
    let (events_sender, _events_receiver) = futures_channel::mpsc::unbounded();
    let mut font_collection = FontCollection::new();
    let font_manager: FontMgr = TypefaceFontProvider::new().into();
    font_collection.set_default_font_manager(FontMgr::default(), None);
    font_collection.set_dynamic_font_manager(font_manager.clone());
    let mut nodes_state = NodesState::default();
    tree.measure_layout(
        Size2D::new(1000.0, 1000.0),
        &mut font_collection,
        &font_manager,
        &events_sender,
        &mut nodes_state,
        1.0,
        &[],
    );
}

fn grid_app(global_listeners: bool) -> Element {
    rect()
        .on_mouse_up(|_| {})
        .children((0..GRID_SIDE).map(move |row| {
            rect()
                .key(row)
                .horizontal()
                .height(Size::percent(100.0 / GRID_SIDE as f32))
                .children((0..GRID_SIDE).map(move |column| {
                    rect()
                        .key(column)
                        .width(Size::percent(100.0 / GRID_SIDE as f32))
                        .maybe(global_listeners, |el| el.on_global_pointer_up(|_| {}))
                        .maybe(!global_listeners, |el| {
                            el.on_mouse_move(|_| {}).on_mouse_down(|_| {})
                        })
                        .child(
                            rect()
                                .width(Size::px(20.0))
                                .height(Size::px(20.0))
                                .background((0, 119, 255)),
                        )
                        .into_element()
                }))
                .into_element()
        }))
        .into()
}

pub(crate) fn hit_test_grid() {
    let (_runner, mut tree, _) = mounted_runner(|| grid_app(false));
    measure_layout(&mut tree);

    let mut nodes_state = NodesState::default();
    let mut cursor_x = 0.0;
    bench("events: hit test a grid of listeners", || {
        cursor_x = (cursor_x + 1.0) % 400.0;
        EventsMeasurerAdapter {
            tree: &mut tree,
            scale_factor: 1.0,
        }
        .run(
            &mut vec![PlatformEvent::Mouse {
                name: MouseEventName::MouseMove,
                cursor: (cursor_x, 200.0).into(),
                button: None,
            }],
            &mut nodes_state,
            None,
        )
    });
}

pub(crate) fn dispatch_global_listeners() {
    let (mut runner, mut tree, _) = mounted_runner(|| grid_app(true));
    measure_layout(&mut tree);

    let mut nodes_state = NodesState::default();
    bench("events: dispatch to a grid of global listeners", || {
        let processed_events = EventsMeasurerAdapter {
            tree: &mut tree,
            scale_factor: 1.0,
        }
        .run(
            &mut vec![PlatformEvent::Mouse {
                name: MouseEventName::MouseUp,
                cursor: (5.0, 5.0).into(),
                button: Some(MouseButton::Left),
            }],
            &mut nodes_state,
            None,
        );

        EventsExecutorAdapter {
            runner: &mut runner,
        }
        .run(&mut nodes_state, processed_events)
    });
}

#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn accessibility() {
    let (_runner, mut tree, _) = mounted_runner(cascade_app);
    measure_layout(&mut tree);

    let mut accessibility_tree = AccessibilityTree::default();
    bench("accessibility: full build", || {
        accessibility_tree.init(&mut tree, "freya benchmark")
    });
}

fn restore_rows_app(row_count: usize, group_rows: bool, initially_visible: bool) -> Element {
    let mut visible = use_state(|| initially_visible);
    let is_visible = *visible.read();
    let rows = (0..if is_visible { row_count } else { 0 }).map(|index| {
        rect()
            .key(index)
            .horizontal()
            .children((0..5).map(|column| {
                rect()
                    .child(label().text(format!("{index}: {column}")))
                    .child(rect())
            }))
    });

    rect()
        .on_mouse_up(move |_| visible.toggle())
        .map(Some(is_visible && group_rows), |table, grouped| {
            if grouped {
                table.child(rect().children(rows))
            } else {
                table.children(rows)
            }
        })
        .into()
}

pub(crate) fn change_rows(row_count: usize, group_rows: bool, restore: bool) {
    const SAMPLES: usize = 3;
    let fixtures: Vec<_> = (0..SAMPLES)
        .map(|_| mounted_runner(move || restore_rows_app(row_count, group_rows, !restore)))
        .collect();
    crate::profile(|| measure_row_changes(fixtures, row_count, group_rows, restore));
}

fn measure_row_changes(
    fixtures: Vec<(Runner, Tree, NodeId)>,
    row_count: usize,
    group_rows: bool,
    restore: bool,
) {
    let samples = fixtures.len() as u32;
    let mut runner_total = std::time::Duration::ZERO;
    let mut tree_total = std::time::Duration::ZERO;
    for (mut runner, mut tree, target) in fixtures {
        runner.handle_event(
            target,
            EventName::MouseUp,
            EventType::Mouse(MouseEventData::default()),
            false,
        );
        let mutations = hotpath::measure_block!("row change: reconciliation", {
            let started = std::time::Instant::now();
            let mutations = runner.sync_and_update();
            runner_total += started.elapsed();
            mutations
        });
        hotpath::measure_block!("row change: tree mutations", {
            let started = std::time::Instant::now();
            tree.apply_mutations(mutations, 1.0);
            tree_total += started.elapsed();
        });
        let expected = if restore {
            2 + usize::from(group_rows) + 16 * row_count
        } else {
            2
        };
        assert_eq!(tree.elements.len(), expected);
    }
    println!(
        "row change: reconciliation {:?}, tree mutations {:?}",
        runner_total / samples,
        tree_total / samples
    );
}

pub(crate) fn pointer_cross_target() {
    let (mut runner, mut tree, _) = mounted_runner(|| {
        rect()
            .horizontal()
            .on_mouse_up(|_| {})
            .children((0..2).map(|_| {
                rect()
                    .width(Size::px(100.0))
                    .height(Size::px(100.0))
                    .on_pointer_enter(|_| {})
                    .on_pointer_leave(|_| {})
            }))
            .into()
    });
    measure_layout(&mut tree);
    let mut nodes_state = NodesState::default();
    let mut right = false;
    bench("pointer crosses target", || {
        right = !right;
        let events = EventsMeasurerAdapter {
            tree: &mut tree,
            scale_factor: 1.0,
        }
        .run(
            &mut vec![PlatformEvent::Mouse {
                name: MouseEventName::MouseMove,
                cursor: (if right { 150.0 } else { 50.0 }, 50.0).into(),
                button: None,
            }],
            &mut nodes_state,
            None,
        );
        EventsExecutorAdapter {
            runner: &mut runner,
        }
        .run(&mut nodes_state, events);
    });
}

pub(crate) fn bubble_deep_tree() {
    let (mut runner, tree, _) = mounted_runner(|| {
        (0..15)
            .fold(rect().on_mouse_up(|_| {}), |child, _| {
                rect().on_mouse_up(|_| {}).child(child)
            })
            .into()
    });
    let mut target = NodeId::ROOT;
    while let Some(child) = tree
        .children
        .get(&target)
        .and_then(|children| children.first())
    {
        target = *child;
    }
    bench("bubble mouse up through 16 nodes", || {
        runner.handle_event(
            target,
            EventName::MouseUp,
            EventType::Mouse(MouseEventData::default()),
            true,
        )
    });
}

#[derive(Clone, Copy)]
pub(crate) enum AccessibilityChange {
    Label,
    Focus,
    Insert,
    Remove,
}

pub(crate) fn accessibility_change(change: AccessibilityChange) {
    use freya_core::accessibility::focus_strategy::AccessibilityFocusStrategy;

    let (mut runner, mut tree, target) = mounted_runner(move || {
        let mut toggled = use_state(|| false);
        let active = *toggled.read();
        let count = match change {
            AccessibilityChange::Insert if active => 1002,
            AccessibilityChange::Remove if !active => 1002,
            _ => 902,
        };
        rect()
            .on_mouse_up(move |_| toggled.toggle())
            .children((0..count).map(|index| {
                rect()
                    .key(index)
                    .a11y_id(AccessibilityId(index as u64 + 10_000))
                    .a11y_role(AccessibilityRole::Button)
                    .a11y_focusable(true)
                    .a11y_alt(if index == 0 && active {
                        "Updated"
                    } else {
                        "Row"
                    })
            }))
            .into()
    });
    measure_layout(&mut tree);
    let mut accessibility_tree = AccessibilityTree::default();
    accessibility_tree.init(&mut tree, "freya benchmark");
    let (sender, mut receiver) = futures_channel::mpsc::unbounded();
    let mut second = false;
    for _ in 0..ITERATIONS {
        match change {
            AccessibilityChange::Focus => {
                second = !second;
                tree.accessibility_diff
                    .request_focus(AccessibilityFocusStrategy::Node(AccessibilityId(
                        if second { 10_001 } else { 10_000 },
                    )));
            }
            _ => {
                update(&mut runner, &mut tree, target, EventName::MouseUp);
                measure_layout(&mut tree);
            }
        }
        let result = hotpath::measure_block!("accessibility update", {
            accessibility_tree.process_updates(&mut tree, &sender, "freya benchmark")
        });
        match change {
            AccessibilityChange::Focus => assert_eq!(
                result.focus,
                AccessibilityId(if second { 10_001 } else { 10_000 })
            ),
            _ => assert!(!result.nodes.is_empty()),
        }
        if matches!(
            change,
            AccessibilityChange::Insert | AccessibilityChange::Remove
        ) {
            update(&mut runner, &mut tree, target, EventName::MouseUp);
            measure_layout(&mut tree);
            accessibility_tree.process_updates(&mut tree, &sender, "freya benchmark");
        }
        while receiver.try_recv().is_ok() {}
    }
}
