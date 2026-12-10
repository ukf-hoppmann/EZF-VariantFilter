//! The port through which long operations ask whether the host cancelled the call (R-CONC-5).
//!
//! `Application` does not know the host's cancellation token; `Api` wraps it in an adapter of
//! this trait. A cancellation is checked before each database call and before publishing, so
//! that a cancelled load stops in an orderly way and publishes nothing.

/// Answers whether the running call was cancelled by the host.
pub trait CancellationProbe {
    fn is_cancelled(&self) -> bool;
}
