//! # Continuous Integration
//!
//! ## GitHub Actions
//!
//! Add [Freya Action](https://github.com/freya-rs/freya-action) to
//! your workflow after checking out your app and setting up Rust:
//!
//! ```yaml
//! - uses: freya-rs/freya-action@v0.1.0
//! - run: cargo build --locked
//! ```
//!
//! The action installs native desktop build dependencies on Ubuntu runners. It skips macOS and
//! Windows, where GitHub-hosted runners already provide the native build tools. Install app-specific
//! tools like FFmpeg for video or Xvfb for headless window tests separately.
