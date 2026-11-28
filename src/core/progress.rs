use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

/// Live progress update emitted by background tasks for the async UI worker (Stage 4) or CLI.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskProgress {
    /// Completion ratio in `0.0..=1.0`.
    pub fraction: f32,
    /// Human-readable status/log line.
    pub message: String,
    /// True if this line marks a non-fatal warning or step failure.
    pub is_error: bool,
}

impl TaskProgress {
    pub fn info(fraction: f32, message: impl Into<String>) -> Self {
        Self {
            fraction: fraction.clamp(0.0, 1.0),
            message: message.into(),
            is_error: false,
        }
    }

    pub fn error(fraction: f32, message: impl Into<String>) -> Self {
        Self {
            fraction: fraction.clamp(0.0, 1.0),
            message: message.into(),
            is_error: true,
        }
    }
}

/// Sends a progress message if an `mpsc::Sender` channel was provided.
pub fn emit_progress(tx: Option<&Sender<TaskProgress>>, fraction: f32, message: impl Into<String>) {
    if let Some(sender) = tx {
        let _ = sender.send(TaskProgress::info(fraction, message));
    }
}

/// Sends an error/warning line to the progress stream if present.
pub fn emit_progress_error(
    tx: Option<&Sender<TaskProgress>>,
    fraction: f32,
    message: impl Into<String>,
) {
    if let Some(sender) = tx {
        let _ = sender.send(TaskProgress::error(fraction, message));
    }
}

/// Checks cooperative cancellation token safely.
pub fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
}
