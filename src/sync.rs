//! Runtime-agnostic, thread-safe idempotent cancellation and shutdown latch ([`CancelLatch`]).
//!
//! Generalizes the first-reason-winning shutdown broker pattern from `U.N. Virtual Avatar Connect`
//! and cooperative background worker cancellation without requiring an async runtime dependency.
//!
//! ## Example
//!
//! ```rust
//! use usagi::sync::CancelLatch;
//!
//! #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//! enum StopReason { UserClickedCancel, Shutdown }
//!
//! let latch = CancelLatch::new();
//! let worker_latch = latch.clone();
//!
//! assert!(!worker_latch.is_cancelled());
//! assert!(latch.trigger(StopReason::UserClickedCancel)); // First trigger wins -> returns true
//! assert!(!latch.trigger(StopReason::Shutdown));         // Subsequent triggers -> ignored, returns false
//!
//! assert!(worker_latch.is_cancelled());
//! assert_eq!(worker_latch.reason(), Some(StopReason::UserClickedCancel));
//! ```

use std::sync::{
	Arc, Mutex, PoisonError,
	atomic::{AtomicBool, Ordering},
};

#[derive(Debug)]
struct LatchInner<R> {
	cancelled: AtomicBool,
	reason: Mutex<Option<R>>,
}

/// Cheaply cloneable (`Arc`-backed), idempotent cancellation / shutdown token that records the
/// **first** trigger reason `R` (`()` by default).
#[derive(Debug)]
pub struct CancelLatch<R = ()> {
	inner: Arc<LatchInner<R>>,
}

impl<R> Clone for CancelLatch<R> {
	#[inline]
	fn clone(&self) -> Self {
		Self {
			inner: Arc::clone(&self.inner),
		}
	}
}

impl<R> Default for CancelLatch<R> {
	#[inline]
	fn default() -> Self {
		Self::new()
	}
}

impl<R> CancelLatch<R> {
	/// Creates a new un-triggered latch.
	#[must_use]
	pub fn new() -> Self {
		Self {
			inner: Arc::new(LatchInner {
				cancelled: AtomicBool::new(false),
				reason: Mutex::new(None),
			}),
		}
	}

	/// Fast lock-free check returning `true` once [`trigger`](Self::trigger) has been called.
	#[inline]
	#[must_use]
	pub fn is_cancelled(&self) -> bool {
		self.inner.cancelled.load(Ordering::Acquire)
	}

	/// Triggers cancellation with `reason`.
	///
	/// Idempotent: only the **first** call stores `reason` and returns `true`; all subsequent calls
	/// leave the original reason intact and return `false`.
	#[allow(clippy::must_use_candidate)]
	pub fn trigger(&self, reason: R) -> bool {
		let mut guard = self.inner.reason.lock().unwrap_or_else(PoisonError::into_inner);
		if self.inner.cancelled.load(Ordering::Relaxed) {
			return false;
		}
		*guard = Some(reason);
		self.inner.cancelled.store(true, Ordering::Release);
		drop(guard);
		true
	}
}

impl CancelLatch<()> {
	/// Convenience trigger for unit-reason `CancelLatch<()>`.
	#[inline]
	#[allow(clippy::must_use_candidate)]
	pub fn cancel(&self) -> bool {
		self.trigger(())
	}
}

impl<R: Clone> CancelLatch<R> {
	/// Returns a clone of the winning trigger reason, or `None` if not yet triggered.
	#[must_use]
	pub fn reason(&self) -> Option<R> {
		if !self.is_cancelled() {
			return None;
		}
		let guard = self.inner.reason.lock().unwrap_or_else(PoisonError::into_inner);
		guard.clone()
	}

	/// Returns `Ok(())` while active, or `Err(reason)` once cancelled (convenient with `?` inside worker loops).
	///
	/// # Errors
	///
	/// Returns `Err(reason)` if [`trigger`](Self::trigger) has been called.
	pub fn check(&self) -> Result<(), R>
	where
		R: Default,
	{
		if self.is_cancelled() {
			Err(self.reason().unwrap_or_default())
		} else {
			Ok(())
		}
	}
}
