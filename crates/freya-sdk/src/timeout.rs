use std::time::{
    Duration,
    Instant,
};

use freya_core::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct Timeout {
    elapsed: State<bool>,
    instant: State<Instant>,
}

impl Timeout {
    /// You most likely want to use [use_timeout].
    pub fn create(duration: Duration) -> Self {
        let mut elapsed = State::create(false);
        let instant = State::create(Instant::now());

        let (reset, context) = ReactiveContext::new_for_task();
        spawn(async move {
            loop {
                let remaining = duration.saturating_sub(instant.peek().elapsed());
                if !remaining.is_zero() {
                    timer(remaining).await;
                    continue;
                }

                elapsed.set_if_modified(true);
                // Recheck the elapsed flag on wake so only a reset starts another countdown.
                while ReactiveContext::run(context.clone(), || *elapsed.read()) {
                    reset.notified().await;
                }
                context.clear_subscriptions();
            }
        });

        Timeout { elapsed, instant }
    }

    /// Check if the timeout has passed its specified [Duration].
    pub fn elapsed(&self) -> bool {
        (self.elapsed)()
    }

    /// Reset the timer.
    pub fn reset(&mut self) {
        self.instant.set_if_modified(Instant::now());
        self.elapsed.set_if_modified(false);
    }
}

/// Create a timeout with a given [Duration].
/// This is useful to dynamically render a UI if only the timeout has not elapsed yet.
///
/// You can reset it by calling [Timeout::reset],
/// use [Timeout::elapsed] to check if it has timed out or not.
pub fn use_timeout(duration: impl FnOnce() -> Duration) -> Timeout {
    use_hook(|| Timeout::create(duration()))
}
