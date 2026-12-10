//! # Hooks
//!
//! **Hooks** are special functions that let you tap into Freya's reactivity and lifecycle system.
//! They can **only** be called at the top level of your component's `render` method (not inside event handlers, loops, or conditionals).
//!
//! Hooks are always prefixed with `use_`. The [Hook Index](#hook-index) groups them by purpose,
//! and each link goes to that hook's own docs with its signature and a runnable example.
//!
//! ## Rules of Hooks
//!
//! Hooks are not ordinary functions. To ensure correct behavior, follow these rules:
//!
//! ### 1. Only call hooks at the top level of your `render` method
//!
//! Hooks must always be called in the same order on every render.
//!
//! ❌ **Incorrect:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent(bool);
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         if self.0 {
//!             let state = use_state(|| self.0);
//!             // ...
//!         }
//!         rect()
//!     }
//! }
//! ```
//!
//! ✅ **Correct:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent(bool);
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         let state = use_state(|| self.0);
//!         rect()
//!     }
//! }
//! ```
//!
//! Or, move state up to the parent component for even simpler code:
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent(bool);
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         rect()
//!     }
//! }
//! ```
//!
//! ### 2. Only call hooks inside `render` methods
//!
//! Hooks **cannot** be called inside event handlers, async blocks, or outside of components.
//!
//! ❌ **Incorrect:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent;
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         let on_press = |_| {
//!             let state = use_state(|| false); // ❌ Not allowed here
//!         };
//!         rect().on_press(on_press).child("Hello, World!")
//!     }
//! }
//! ```
//!
//! ✅ **Correct:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent;
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         let mut state = use_state(|| false);
//!         let on_press = move |_| {
//!             state.set(true);
//!         };
//!         rect().on_press(on_press).child("Hello, World!")
//!     }
//! }
//! ```
//!
//! ### 3. Do not call hooks inside loops
//!
//! The number of hook calls must not change between renders.
//!
//! ❌ **Incorrect:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent;
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         for i in 0..5 {
//!             let state = use_state(|| i); // ❌ Not allowed in a loop
//!         }
//!         rect().child("Hello, World!")
//!     }
//! }
//! ```
//!
//! ✅ **Correct:**
//! ```rust
//! # use freya::prelude::*;
//! #[derive(PartialEq)]
//! struct MyComponent;
//! impl Component for MyComponent {
//!     fn render(&self) -> impl IntoElement {
//!         let state = use_state(|| (0..5).collect::<Vec<_>>());
//!         rect().child("Hello, World!")
//!     }
//! }
//! ```
//!
//! ## Hook Index
//!
//! ### State and derived values
//!
//! - [`use_state`](crate::prelude::use_state): Creates a component-scoped reactive value.
//! - [`use_memo`](crate::prelude::use_memo): Caches a value and recomputes it when any state read inside the callback changes.
//! - [`use_derived`](crate::prelude::use_derived): Like `use_memo`, but always stores the recomputed value without comparing it.
//! - [`use_reactive`](crate::prelude::use_reactive): Turns a borrowed `&T` into a component-scoped [`State<T>`](crate::prelude::State).
//! - [`use_previous_and_current`](crate::prelude::use_previous_and_current): Tracks the previous and current value of a reactive source.
//!
//! ### Lifecycle and side effects
//!
//! - [`use_hook`](crate::prelude::use_hook): The foundational hook, stores a value for the lifetime of the component.
//! - [`use_side_effect`](crate::prelude::use_side_effect): Runs a callback after every render, rerunning when reactive values read inside change.
//! - [`use_side_effect_with_deps`](crate::prelude::use_side_effect_with_deps): Runs a callback only when the given reactive dependencies change.
//! - [`use_after_side_effect`](crate::prelude::use_after_side_effect): Like `use_side_effect`, but each run happens in its own task.
//! - [`use_future`](crate::prelude::use_future): Runs a future and exposes its progress as a [`FutureTask`](crate::prelude::FutureTask).
//! - [`use_drop`](crate::prelude::use_drop): Runs a callback when the component unmounts.
//! - [`use_id`](crate::prelude::use_id): Returns a unique id per component and type.
//!
//! ### Context
//!
//! - [`use_provide_context`](crate::prelude::use_provide_context): Creates a value once and provides it to descendants.
//! - [`use_consume`](crate::prelude::use_consume): Reads a provided value, panicking if it is missing.
//! - [`use_try_consume`](crate::prelude::use_try_consume): Reads a provided value or returns `None`.
//! - [`use_provide_root_context`](crate::prelude::use_provide_root_context): Provides a value at the window root scope instead of the current component.
//!
//! ### Theming
//!
//! - [`use_init_theme`](crate::prelude::use_init_theme): Provides a theme to descendants, reusing an existing theme context when there is one.
//! - [`use_theme`](crate::prelude::use_theme): Subscribes to the current theme.
//! - [`use_provide_theme`](crate::prelude::use_provide_theme): Always creates a new theme context, even if a parent already provided one.
//!
//! ### Async, time and assets
//!
//! - [`use_timeout`](crate::sdk::use_timeout): Creates a timer that can be rendered against and reset.
//! - [`use_track_watcher`](crate::sdk::use_track_watcher): Subscribes the component to a Tokio `watch` channel.
//! - [`use_asset`](crate::prelude::use_asset): Starts listening to an asset configuration.
//!
//! ### Animation
//!
//! - [`use_animation`](crate::animation::use_animation): Animates values with easing and lifecycle callbacks.
//! - [`use_animation_with_dependencies`](crate::animation::use_animation_with_dependencies): Like `use_animation`, with manual dependencies.
//! - [`use_animation_transition`](crate::animation::use_animation_transition): Animates from the previous value to the new one.
//!
//! ### Interaction and accessibility
//!
//! - [`use_a11y`](crate::prelude::use_a11y): Creates an [`AccessibilityId`](crate::prelude::AccessibilityId) for the component.
//! - [`use_focus`](crate::prelude::use_focus): Tracks the focus state of an `AccessibilityId`.
//! - [`use_editable`](crate::text_edit::use_editable): Creates an editable text buffer. Most apps should use the [`Input`](crate::prelude::Input) component instead.
//! - [`use_cursor_blink`](crate::prelude::use_cursor_blink): Manages cursor blinking and keeps the cursor visible while typing.
//! - [`use_drag`](crate::prelude::use_drag): Reads the payload of the active [`DragZone`](crate::prelude::DragZone).
//! - [`use_is_active`](crate::prelude::use_is_active): Returns whether the closest [`Activable`](crate::prelude::Activable) is active.
//!
//! ### Scrolling and layout
//!
//! - [`use_scroll_controller`](crate::prelude::use_scroll_controller): Creates a controller to scroll a [`ScrollView`](crate::prelude::ScrollView).
//! - [`use_touch_drag`](crate::prelude::use_touch_drag): Tracks touch scrolling for a scroll view.
//!
//! ### Data and global state
//!
//! - [`use_query`](crate::query::use_query): Fetches and caches async data.
//! - [`use_mutation`](crate::query::use_mutation): Runs async mutations and tracks their state.
//! - [`use_radio`](crate::radio::use_radio): Subscribes the component to a radio station channel.
//! - [`use_init_radio_station`](crate::radio::use_init_radio_station): Creates a radio station for descendant components.
//! - [`use_radio_station`](crate::radio::use_radio_station): Reads a radio station from context.
//!
//! ### Routing and i18n
//!
//! - [`use_route`](crate::router::use_route): Returns the route rendered by the nearest [`Router`](crate::router::Router).
//! - [`use_outlet_context`](crate::router::use_outlet_context): Returns the outlet context for nested routes.
//! - [`use_init_i18n`](crate::i18n::use_init_i18n): Initializes i18n and provides it to descendants.
//!
//! ### Camera and video
//!
//! - [`use_camera`](crate::camera::use_camera): Opens a camera and returns a handle.
//! - [`use_video`](crate::video::use_video): Decodes a video and returns a [`VideoPlayer`](crate::video::VideoPlayer).
//!
//! ### Windows
//!
//! - [`use_maximized`](crate::borderless::use_maximized): Returns whether the window is maximized or fullscreen.
//!
//! ## See also
//!
//! - [State Management](crate::_docs::state_management) to choose between local state and global state.
//! - [Context](crate::_docs::context) and [Global Contexts](crate::_docs::global_context) for sharing values without passing props.
//! - [Async](crate::_docs::_async) for tasks and `use_future`.
