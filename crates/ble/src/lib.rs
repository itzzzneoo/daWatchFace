//! Bluetooth upload transport for daWatchFace.
//!
//! v1.0 ships with the transport gated off: the JieLi watch-face transfer
//! protocol has not been verified end to end yet. The UI checks
//! [`upload_supported`] before offering any upload action.

/// Whether this build can transfer a watch face over Bluetooth.
///
/// Flipped to `true` only after the JieLi transfer protocol has been verified
/// end to end on a real watch.
pub const fn upload_supported() -> bool {
    false
}

/// Human-readable status of the Bluetooth backend in this build.
pub fn transport_status() -> &'static str {
    "Bluetooth upload is not available in this build yet."
}
