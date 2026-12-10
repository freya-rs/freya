# Examples

This folder contains 164 single-file examples and 10 example crates. Each
single-file example is a standalone `examples/<name>.rs` program.

Run one from the repository root:

```shell
cargo run --example <name>
```

Or with the repo `justfile`:

```shell
just e <name>
```

Make sure the development setup is ready and the git submodules are initialized,
as explained in the [root README](../README.md).

## Animation

| Example | Description |
| --- | --- |
| `animation_color` | A full-size rect animates its background color with `AnimColor`, with Start and Reverse buttons. |
| `animation_infinity` | A rect automatically cycles its background color with `AnimColor` and reverses each cycle. |
| `animation_portal` | Cards open into a `Popup` through animated `Portal`s. |
| `animation_position` | A blue square moves horizontally with `AnimNum`, controlled by Start and Reverse buttons. |
| `animation_router` | Animated route transitions with `FloatingTab` and `Link`. |
| `animation_sequential` | Runs several `AnimNum` animations in sequence. |
| `animation_transition` | The window background animates to a new random color when Random is pressed. |
| `animation_virtual_scrollview` | A `VirtualScrollView` whose items slide in from the right as they are created. |

## Components

| Example | Description |
| --- | --- |
| `component_accordion` | Three `Click to expand!` headers that reveal Lorem ipsum text. |
| `component_attached` | A Toggle button reveals an attached button below it. |
| `component_button` | A grid of normal, filled, outline, flat, expanded and compact buttons, plus disabled ones. |
| `component_calendar` | Month calendar with navigation using `CalendarMonth` and `CalendarGrid`. |
| `component_card` | Filled and outline `Card` variants, including compact, hoverable and clickable states. |
| `component_checkbox` | Three `Tile`s with `Checkbox`es of increasing size that toggle when clicked. |
| `component_chip` | Two rows of `Chip` labels with toggleable selection and disabled states. |
| `component_color_picker` | A `ColorPicker` that updates a color and shows its RGB value below. |
| `component_combobox` | Editable combo box with suggestions and a placeholder. |
| `component_context_menu` | An Open button toggles a menu with nested Options and Other Options submenus. |
| `component_controlled_scrollview` | Two `ScrollView`s sharing one `use_scroll_controller` so they scroll together. |
| `component_docking` | Draggable tabs move between docked panels or split a panel, with New tab and Close tab buttons. |
| `component_drag_drop` | Three drop zones; drag the green square into another zone to move it. |
| `component_draggable_canvas` | Draggable and resizable items on a canvas. |
| `component_floating_tab` | Home and Settings pages with a bottom bar of floating tabs. |
| `component_gif` | Three `GifViewer`s loading the same GIF from a URL, a file path and embedded bytes. |
| `component_image_viewer` | Four `ImageViewer`s from URL, file path, embedded bytes, and a broken source with an error renderer. |
| `component_image_viewer_decode_size` | An `ImageViewer` switching between `DecodeMode` presets with buttons. |
| `component_image_viewer_dynamic` | Loads an image dynamically and shows a `Skeleton` meanwhile. |
| `component_input` | Enabled and disabled `Input`s showing normal, filled, flat, expanded and compact styles. |
| `component_input_form` | Password `Input` with a lock icon and an eye button toggling visibility. |
| `component_input_multiline` | A multiline `Input` with a placeholder and a fixed 300x150 size. |
| `component_input_validation` | An `Input` using `on_validate` with colored helper text for length and character rules. |
| `component_lazy` | Lazy loaded items inside a `ScrollView`. |
| `component_loaders` | A centered spinning `CircularLoader`. |
| `component_markdown` | `MarkdownViewer` rendering headings, lists, tables and Rust code with custom inline badge and counter elements. |
| `component_menu` | An `Attached` button opens a `Menu` of `MenuButton` items and nested `SubMenu`s. |
| `component_menu_checkbox` | Attached View menu with checkbox items for toolbar, sidebar and status bar. |
| `component_overflowed_content` | Truncated and overflowing content in RTL and LTR. |
| `component_popup` | Popup with title, content and buttons. |
| `component_portal` | A grid of numbered squares using `Portal` that animate when Shuffle, Order, Reverse, Increase or Decrease is pressed. |
| `component_progressbar` | A `ProgressBar` at a random percentage; clicking the window picks a new value. |
| `component_radio_item` | Three `Tile`s with `RadioItem`s in three sizes sharing one toggle state. |
| `component_resizable_container` | Nested `ResizableContainer`s with 250px and 50% panels; New and Pop buttons add or remove inner panels. |
| `component_resizable_panel_controller` | Two 50% panels resized by dragging, with a Reset sizes button restoring them. |
| `component_ripple` | Click a button or the purple tile to see the Material Design ripple. |
| `component_scrollview` | Two `ScrollView`s: a vertical list of orange rows and a horizontal one with always-visible scrollbars. |
| `component_scrollview_auto` | A `ScrollView` sized by its content but capped at half the window height with `max_height`. |
| `component_scrollview_custom_bar` | A `ScrollView` with a custom-styled scrollbar. |
| `component_segmented_button` | A `SegmentedButton` of four `ButtonSegment`s that toggles a multi-selection shown below. |
| `component_select` | Dropdown that switches the selected language between Rust, Turbofish and Crabs. |
| `component_selectable_text` | `SelectableText` with an inline image and button. |
| `component_sidebar` | Sidebar navigation with `SideBarItem` and `Link`. |
| `component_skeleton` | Two shimmering `Skeleton` placeholders that swap to real content when a button toggles loading. |
| `component_slider` | Horizontal, vertical and disabled `Slider`s plus a 25% stepped one, each showing its percentage. |
| `component_svg_viewer` | A 300x300 `SvgViewer` rendering ferris.svg in black with async rasterization enabled. |
| `component_switch` | Four `Switch`es sharing one state: normal, disabled, expanded, and expanded plus disabled. |
| `component_table` | Table with sortable rows and scrolling. |
| `component_table_virtual` | A sortable `Table` whose rows render in a `VirtualScrollView` as fixed 35px rows. |
| `component_tooltip` | Buttons showing tooltips on all four sides plus a custom tooltip. |
| `component_virtual_scrollview` | A vertical `VirtualScrollView` of 300 fixed rows and a horizontal one with alternating 140 and 80px items. |
| `component_virtual_scrollview_auto` | A `VirtualScrollView` that sizes its own height between `min_height` and `max_height`, with Increase and Decrease buttons. |
| `component_virtual_scrollview_infinite` | More rows load as you scroll to the last item. |

## Features

| Example | Description |
| --- | --- |
| `feature_a11y_grouping` | Two accessibility focus groups of items, navigated with Tab and arrow keys. |
| `feature_background_tasks` | A background task launches and closes a window every second. |
| `feature_clipboard` | Copy input text, then paste text or file paths using async `Clipboard` calls. |
| `feature_code_editor` | A Rust code editor with syntax highlighting. |
| `feature_controlled_focus` | First, Previous, Next and Last buttons move focus across fruit rows via `request_focus`. |
| `feature_crash` | A single button panics on press with an intentional `panic!` message. |
| `feature_cursor` | Hover targets showing pointer and grab cursors, plus one with a hidden cursor. |
| `feature_custom_event_loop` | Launches Freya with a custom winit event loop. |
| `feature_debug` | A button and a rectangle with `.debug()`, which draws a red border only in debug builds. |
| `feature_element` | A custom `ElementExt` rounded rect drawn with Skia, recolored by Increase and Decrease buttons. |
| `feature_embedded` | Renders six frames headlessly from `freya_core` and writes each one to a PNG file. |
| `feature_events_combos` | Counts single, double, triple and quadruple presses with `EventsCombos` and shows progress dots. |
| `feature_font` | Default, startup-embedded and dynamically loaded fonts from one bundled OTF file. |
| `feature_hover` | A full-window panel switches background color on pointer enter and leave. |
| `feature_i18n` | English and Spanish FTL locales switched at runtime with `use_init_i18n` and `t!`. |
| `feature_icons` | Three Lucide icons in `SvgViewer` with different tint and stroke width. |
| `feature_inlined_text_elements` | Inline images, links and buttons inside text. |
| `feature_layer` | Five overlapping absolute rects showing `layer` values, overlay and overlay levels. |
| `feature_material_design` | Material Design ripple button, context menu, floating tabs and sidebar items. |
| `feature_multi_monitor` | Opens a window on each monitor showing its name, resolution and position. |
| `feature_multi_window` | Open child windows that share a global counter with an Increase button. |
| `feature_multi_window_i18n` | Two windows share a global i18n, with buttons switching English and Spanish. |
| `feature_multi_window_queries` | A query shown in one window and invalidated from a second window. |
| `feature_multi_window_radio` | A counter with Increase and Open another window buttons sharing radio state. |
| `feature_multi_window_router` | Router shared across windows, so route changes apply to every open window. |
| `feature_platform_drag_drop` | Drag a text card onto a drop zone or another app, reading dropped text and files. |
| `feature_plot_3d` | Cursor-driven 3D surface and line chart rendered with `PlotSkiaBackend`. |
| `feature_render_callback` | Draw a Skia circle and recolor text with `RenderCallback`; click to alternate. |
| `feature_router` | Home and Settings routes under a shared layout, switched with replace buttons. |
| `feature_router_complex` | Nested layouts, route params, links, active route tabs and back navigation. |
| `feature_scroll_to_focus` | Nested horizontal scroll views that scroll focused buttons into view. |
| `feature_secondary_press` | Right-click a label to open a context menu that copies text. |
| `feature_snapshot` | Write two snapshots to PNG, clicking an accessibility-named element in between. |
| `feature_struct_component` | Implement `App` on a struct and launch it with `WindowConfig::new_app`. |
| `feature_terminal` | Interactive bash PTY terminal with mouse selection, wheel, clipboard and links. |
| `feature_terminal_canvas` | Add, drag, resize and close multiple terminal panels on a draggable canvas. |
| `feature_terminal_custom` | A custom `TerminalBackend` echo shell with help, clear and exit commands. |
| `feature_testing` | Headless `TestingRunner` clicks, asserts the counter and writes a PNG. |
| `feature_titlebar` | Undecorated window with a custom draggable titlebar and window control buttons. |
| `feature_transform` | Offset, scale and rotate a rect, also setting its transform origin. |
| `feature_transparent_window` | Undecorated window with a transparent background showing a clickable counter. |

## State

| Example | Description |
| --- | --- |
| `state_local` | Three buttons, each keeping its own local counter with `use_state`. |
| `state_mutation` | Sets a user name with `use_mutation`, then refetches the `use_query` data. |
| `state_passed` | One `State<i32>` passed to three child buttons that increment the same value. |
| `state_query` | Loads a user with `use_query` and offers a Refresh button. |
| `state_radio` | Adds lists and items to a shared radio, each list updating on its own channel. |
| `state_radio_derive_channel` | Rows with Add and Reset counters that update independently via `derive_channel`. |
| `state_radio_slice` | `slice` and `slice_mut` give independent count and name access to a radio store. |
| `state_radio_thread` | A background thread increments a global radio counter every second. |
| `state_readable_writable` | Clickable panels pass a radio slice as `Readable` and local state as `Writable`. |
| `state_shared` | A counter shared with `use_provide_context`, with Increment, Decrement and Reset buttons. |

## Layout

| Example | Description |
| --- | --- |
| `layout_absolute_position` | Fixed-size child pinned top-left and an auto-sized child pinned bottom-right. |
| `layout_alignments` | Scrollable rows demonstrate each `main_align` option. |
| `layout_content_fit` | `Content::Fit` container whose children size to their content. |
| `layout_content_flex` | `Content::Flex` row where one child stretches with `Size::flex(1)`. |
| `layout_content_wrap` | Five cards wrapping into rows with `Content::wrap` and `wrap_spacing`. |
| `layout_visible_size` | Clips a red box to half its inner height with `VisibleSize::inner_percent`. |

## Style

| Example | Description |
| --- | --- |
| `style_blur` | A blurred background image with backdrop blur tiles at 5, 10 and 20 px. |
| `style_gradients` | Linear, radial and conic gradient panels. |
| `style_mask` | A scrollable list masked by a vertical gradient that fades both edges. |
| `style_shader_fill` | Full-window animated RGB shader fill using `ShaderFill`. |
| `style_shadow` | An inset red shadow plus a box with two offset outer shadows. |

## Theme

| Example | Description |
| --- | --- |
| `theme_color_accent` | A `ColorPicker` sets the accent color used to derive Primary, Secondary and Tertiary. |
| `theme_definition` | Defining a custom component theme with `define_theme!`. |
| `theme_preference` | A button asks you to change the OS theme, and the window follows it. |
| `theme_scales` | Adjusts theme font, density, radius and icon scales with sliders. |
| `theme_switcher` | A Switch toggles the window between light and dark themes. |

## Events

| Example | Description |
| --- | --- |
| `event_on_sized` | Displays the window area and updates it while resizing. |
| `event_on_visible` | Counts how many times a blue rect becomes visible while scrolling. |
| `event_pointer_press_outside` | Counts presses that happen outside an element with `on_pointer_press_outside`. |
| `event_propagation` | Three nested colored rects log presses, and the innermost stops propagation. |

## Lifecycle

| Example | Description |
| --- | --- |
| `lifecycle_async_spawn` | Spawns a one second interval on mount and a two second task per press. |
| `lifecycle_effect` | Logs the count to stdout with `use_side_effect` whenever the Increase button changes it. |
| `lifecycle_future_task` | Runs a one second future doubling a counter, with Restart and Increase buttons. |

## Windows

| Example | Description |
| --- | --- |
| `window_customization` | Creates a transparent frameless centered window with cursor hit testing disabled. |
| `window_icon` | Sets the window icon shown in the OS taskbar. |
| `window_on_close` | Close is intercepted, opening a confirm dialog with keep open and close buttons. |

## Floating panels

| Example | Description |
| --- | --- |
| `floating_dock` | Linux-only always-on-top dock showing pinned GNOME apps as clickable hoverable icons. |
| `floating_panel` | Always-on-top 800x56 panel with hoverable shortcut buttons like Home and Search. |

## Plugins

| Example | Description |
| --- | --- |
| `plugin_borderless` | Borderless rounded window with a custom titlebar drag area and close button. |
| `plugin_metrics` | Metrics overlay with buttons to toggle performance and stats over animated shapes. |

## Text

| Example | Description |
| --- | --- |
| `text_editing` | Single-paragraph editable text with cursor and selection handled through `use_editable` events. |
| `text_styling` | Showcase of font sizes, weights, slants, spacing, decorations, shadows, alignment and overflow. |

## Integration

| Example | Description |
| --- | --- |
| `integration_file_picker` | Button opens an rfd dialog to pick a Rust file and shows its path. |
| `integration_hotpath` | Counter instrumented with hotpath profiling when the hotpath feature is enabled. |
| `integration_tokio_spawn` | Runs a Tokio runtime and spawns a task that prints a message. |
| `integration_tokio_watch` | Displays a value sent every second through a Tokio watch channel. |

## Standalone

| Example | Description |
| --- | --- |
| `accessibility` | Shows the focused accessibility id with two buttons. |
| `color_brightness` | Changes a color's red, green and blue channels with sliders and previews it. |
| `counter` | Increment and decrement buttons updating a large number. |
| `cursor_styles` | Shows Line, Block and Underline text cursor styles at different cursor indexes. |
| `custom_scale_factor` | Adjusts the window scale factor with Increase, Decrease and Reset buttons. |
| `hackernews` | Browses Hacker News stories fetched with `use_query`. |
| `images_slideshow` | Scroll wheel selects one of three images whose widths animate on selection. |
| `kanban` | A kanban board with draggable cards and column animations. |
| `learn_building_app` | Task manager with add, filter, complete and delete plus a remaining count. |
| `lists` | Creates and removes keyed lists whose clickable elements add more rows. |
| `log_visualizer` | Live scrolling log list fed with simulated messages. |
| `massive` | Many `Switch` components for a rendering stress test. |
| `overflow_clip` | Clips a larger 600px rectangle inside a 300px container with `Overflow::Clip`. |
| `platform_state` | Prints the window root size read from `Platform::current_window()`. |
| `shader_editor` | Edits a Skia shader on the left and renders it live on the right. |
| `website` | The Freya website rebuilt as a Freya app. |

## Example crates

These live in their own folders and can be built like regular crates. The
Android and web crates have their own README with platform specific steps.

| Example | Description |
| --- | --- |
| [`ai-chat`](./ai-chat) | Chat with an OpenAI model through rig, showing markdown replies and selectable messages. |
| [`android`](./android) | Android demo app with five routed tabs and animated route transitions. |
| [`component_video`](./component_video) | Video player with play, pause, seek and volume controls and a time label. |
| [`feature_camera`](./feature_camera) | Lists available cameras in a sidebar and shows the selected camera feed. |
| [`feature_html`](./feature_html) | Renders an HTML and CSS page with forms, links and inputs using Blitz. |
| [`feature_software_renderer`](./feature_software_renderer) | Displays a message in a window drawn by the CPU software renderer. |
| [`feature_tray`](./feature_tray) | Tray menu with Open, Toggle Visibility, Close All and Exit actions. |
| [`feature_tray_radio_state`](./feature_tray_radio_state) | Tray menu and window share a radio count through Increase and Decrease. |
| [`state_query_sqlite`](./state_query_sqlite) | SQLite todo list using queries plus add, toggle and delete mutations. |
| [`web`](./web) | Responsive multi-route showcase app with sidebar, dark mode and i18n. |
