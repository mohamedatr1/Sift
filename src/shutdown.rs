//! Cooperative graceful-shutdown coordination.
//!
//! A [`Shutdown`] handle is a small set of atomics shared between the
//! signal handler and the processing pipeline:
//!
//! - first signal (SIGINT / Ctrl-C, or SIGTERM on Unix): `requested`
//!   is set with a timestamp. No new input files are scheduled;
//!   in-flight work may continue until the grace timeout
//!   (`PipelineOptions::shutdown_timeout_ms`) expires.
//! - second signal: `forced` is set — cancellation is immediate
//!   regardless of the remaining grace period.
//!
//! The signal handler itself only stores atomics (via the `ctrlc`
//! crate's maintained abstraction: `SetConsoleCtrlHandler` on
//! Windows, signal-hook on Unix). No unsafe code in Sift; the handler
//! never allocates, locks, or does I/O.
//!
//! Library embedders may ignore this entirely (no handle installed →
//! no cancellation). The CLI installs handlers once at startup via
//! [`install_global`].

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Cooperative cancellation state shared across pipeline stages.
#[derive(Debug, Default)]
pub struct Shutdown {
    requested: AtomicBool,
    forced: AtomicBool,
    /// Epoch milliseconds of the first request (0 = never).
    requested_at_ms: AtomicU64,
}

impl Shutdown {
    /// Create a fresh, un-triggered handle.
    pub fn new() -> Arc<Self> {
        Arc::new(Shutdown {
            requested: AtomicBool::new(false),
            forced: AtomicBool::new(false),
            requested_at_ms: AtomicU64::new(0),
        })
    }

    /// Record a shutdown request. The first call starts the grace
    /// clock; a second call forces immediate cancellation.
    pub fn request(&self) {
        if self.requested.swap(true, Ordering::SeqCst) {
            self.forced.store(true, Ordering::SeqCst);
        } else {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            self.requested_at_ms.store(now.max(1), Ordering::SeqCst);
        }
    }

    /// True after the first signal/request.
    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }

    /// True after a second signal/request (immediate abort).
    pub fn is_forced(&self) -> bool {
        self.forced.load(Ordering::SeqCst)
    }

    /// True when cancellation should abort now: either forced, or the
    /// grace timeout has elapsed since the first request.
    pub fn expired(&self, grace: Duration) -> bool {
        if self.is_forced() {
            return true;
        }
        if !self.is_requested() {
            return false;
        }
        let start = self.requested_at_ms.load(Ordering::SeqCst);
        if start == 0 {
            return false;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(start);
        now.saturating_sub(start) >= grace.as_millis() as u64
    }

    /// Install OS signal handlers (Ctrl-C on Windows; SIGINT+SIGTERM
    /// on Unix via ctrlc's `termination` feature) that call
    /// [`Shutdown::request`]. Returns Err if handlers cannot be
    /// installed (e.g. already installed by the embedder).
    pub fn install(self: &Arc<Self>) -> Result<(), String> {
        let me = Arc::clone(self);
        ctrlc::set_handler(move || me.request())
            .map_err(|e| format!("failed to install signal handlers: {e}"))
    }
}

static GLOBAL: OnceLock<Arc<Shutdown>> = OnceLock::new();

/// Install process-wide handlers once and return the shared handle.
/// Subsequent calls return the same handle. Used by the CLI binary;
/// library embedders that set their own `PipelineOptions::shutdown`
/// do not need this.
pub fn install_global() -> Result<Arc<Shutdown>, String> {
    if let Some(existing) = GLOBAL.get() {
        return Ok(Arc::clone(existing));
    }
    let handle = Shutdown::new();
    handle.install()?;
    match GLOBAL.set(Arc::clone(&handle)) {
        Ok(()) => Ok(handle),
        Err(_) => Ok(Arc::clone(GLOBAL.get().expect("global shutdown set"))),
    }
}

/// The process-wide handle, if [`install_global`] has run.
pub fn global() -> Option<Arc<Shutdown>> {
    GLOBAL.get().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_request_starts_grace_second_forces() {
        let s = Shutdown::new();
        assert!(!s.is_requested() && !s.expired(Duration::from_millis(0)));
        s.request();
        assert!(s.is_requested());
        assert!(!s.is_forced());
        assert!(!s.expired(Duration::from_secs(3600)));
        assert!(s.expired(Duration::from_millis(0)));
        s.request();
        assert!(s.is_forced());
        assert!(s.expired(Duration::from_secs(3600)));
    }
}
