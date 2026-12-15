//! The timing rules of waiting states, kept pure so they can be tested without a window.

use std::time::Duration;

/// Nothing is drawn for the first moments, so a fast answer never flashes a spinner.
pub const SHOW_AFTER: Duration = Duration::from_millis(150);
/// After this the loading text says that it is taking longer than usual.
pub const SLOW_AFTER: Duration = Duration::from_secs(10);
/// After this the page stops waiting; the caller shows an error or an unreachable state.
pub const GIVE_UP_AFTER: Duration = Duration::from_secs(60);
/// An unreachable server is tried again at this fixed interval.
pub const RETRY_EVERY: Duration = Duration::from_secs(5);
/// Automatic retries stop once the failure is this old; after that only the user retries.
pub const RETRY_UNTIL: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Hidden,
    Spinning,
    Slow,
    GaveUp,
}

pub fn phase(waited: Duration) -> Phase {
    if waited < SHOW_AFTER {
        Phase::Hidden
    } else if waited < SLOW_AFTER {
        Phase::Spinning
    } else if waited < GIVE_UP_AFTER {
        Phase::Slow
    } else {
        Phase::GaveUp
    }
}

/// Time left until the next automatic retry, given how long the failure has lasted.
/// `None` once the cap is reached, or when the failure is older than the cap.
pub fn next_retry(failed_for: Duration) -> Option<Duration> {
    if failed_for >= RETRY_UNTIL {
        return None;
    }
    let into_slot = Duration::from_nanos((failed_for.as_nanos() % RETRY_EVERY.as_nanos()) as u64);
    Some(RETRY_EVERY - into_slot)
}

#[cfg(test)]
mod tests;
