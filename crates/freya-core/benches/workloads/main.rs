mod core;
mod painting;

use crate::core::{
    AccessibilityChange,
    ROWS,
    RunnerReorder,
    SPARSE_ROWS,
};

const WORKLOADS: &[(&str, fn())] = &[
    ("build_rows_1000", core::elements),
    ("mount_flat_rows_1000", core::mount_flat),
    ("mount_nested_rows_1000", core::mount_nested),
    ("mount_grid_100x100", core::mount_grid),
    ("rebuild_unchanged_1000", || {
        core::reconcile(RunnerReorder::None, ROWS)
    }),
    ("rotate_keys_1000", || {
        core::reconcile(RunnerReorder::Rotate, ROWS)
    }),
    ("swap_tail_keys_1000", || {
        core::reconcile(RunnerReorder::SwapTail, ROWS)
    }),
    ("swap_tail_keys_10000", || {
        core::reconcile(RunnerReorder::SwapTail, SPARSE_ROWS)
    }),
    ("hit_test_grid", core::hit_test_grid),
    ("dispatch_global_listeners", core::dispatch_global_listeners),
    ("pointer_cross_target", core::pointer_cross_target),
    ("bubble_deep_tree", core::bubble_deep_tree),
    ("a11y_full_build", core::accessibility),
    ("a11y_update_label", || {
        core::accessibility_change(AccessibilityChange::Label)
    }),
    ("a11y_move_focus", || {
        core::accessibility_change(AccessibilityChange::Focus)
    }),
    ("a11y_insert_rows", || {
        core::accessibility_change(AccessibilityChange::Insert)
    }),
    ("a11y_remove_rows", || {
        core::accessibility_change(AccessibilityChange::Remove)
    }),
    ("paint_small_ui", painting::small_ui),
    ("paint_medium_ui", painting::medium_ui),
    ("paint_large_switch_grid", painting::large_switches),
    ("paint_images", painting::images_medium),
    ("paint_medium_text", painting::medium_text),
    ("paint_large_text", painting::large_text),
    ("paint_full_table", || {
        painting::paint_table(painting::TableFrame::Full)
    }),
    ("paint_after_one_row_change", || {
        painting::paint_table(painting::TableFrame::ChangedRow)
    }),
    ("paint_unchanged_frame", || {
        painting::paint_table(painting::TableFrame::Unchanged)
    }),
    ("editor_type", painting::medium_code_editor_typing),
    ("scroll_regular", painting::medium_scrolling),
    ("scroll_virtual", painting::medium_virtualscrolling),
    ("animation_tick", painting::medium_animation),
];

const PREPARED_WORKLOADS: &[(&str, fn())] = &[
    ("clear_rows_3000", || core::change_rows(3000, false, false)),
    ("restore_rows_1000", || core::change_rows(1000, false, true)),
    ("restore_rows_3000", || core::change_rows(3000, false, true)),
    ("restore_rows_new_parent_3000", || {
        core::change_rows(3000, true, true)
    }),
    ("dashboard_search_hide", || {
        painting::dashboard_search(false)
    }),
    ("dashboard_search_restore", || {
        painting::dashboard_search(true)
    }),
];

fn main() {
    let mut arguments = std::env::args()
        .skip(1)
        .filter(|argument| argument != "--bench");
    match (arguments.next().as_deref(), arguments.next()) {
        (None | Some("--list"), None) => {
            for (name, _) in WORKLOADS.iter().chain(PREPARED_WORKLOADS) {
                println!("{name}");
            }
        }
        (Some(name), None) => {
            if let Some((_, workload)) = WORKLOADS.iter().find(|(workload, _)| *workload == name) {
                profile(*workload);
            } else if let Some((_, workload)) = PREPARED_WORKLOADS
                .iter()
                .find(|(workload, _)| *workload == name)
            {
                workload();
            } else {
                eprintln!(
                    "Unknown workload: {name}. Run with --list to see the available workloads."
                );
                std::process::exit(2);
            }
        }
        _ => {
            eprintln!("Pass one workload name, or --list.");
            std::process::exit(2);
        }
    }
}

#[cfg_attr(feature = "hotpath", hotpath::main(percentiles = [50, 95, 99], functions_limit = 0))]
fn profile(workload: impl FnOnce()) {
    workload();
}
