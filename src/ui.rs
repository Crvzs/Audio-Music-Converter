// UI module for the music converter app

use crate::{converter::ConversionStatus, MusicConverterApp};

pub mod action_bar;
pub mod central_panel;
pub mod footer;
pub mod log_panel;
pub mod menu_bar;
pub mod naming_editor;
pub mod rail;
pub mod settings_window;

// Re-export the show functions
pub use action_bar::show as action_bar;
pub use central_panel::show as central_panel;
pub use log_panel::show as log_panel;
pub use menu_bar::show as menu_bar;
pub use naming_editor::show as naming_editor;
pub use rail::show as rail;
pub use settings_window::show as settings_window;

/// A frame-local snapshot of the queue, so every panel agrees on the counts.
#[derive(Debug, Clone, Copy, Default)]
pub struct QueueStats {
    pub total: usize,
    pub pending: usize,
    pub running: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
    /// 0.0 – 1.0, with finished work counted as complete.
    pub progress: f32,
    /// Sum of the live conversion speeds.
    pub speed: f64,
    /// Workers currently reported by the converter.
    pub active: usize,
    /// Tasks left alone because the output already existed.
    pub skipped: usize,
}

impl QueueStats {
    pub fn finished(&self) -> usize {
        self.completed + self.failed + self.cancelled + self.skipped
    }

    pub fn is_complete(&self) -> bool {
        self.total > 0 && self.finished() == self.total && self.active == 0
    }
}

/// Read the queue without holding either lock longer than necessary.
pub fn queue_stats(app: &MusicConverterApp) -> QueueStats {
    let active = *app
        .active_conversions
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    let tasks = app.conversions.lock().unwrap_or_else(|e| e.into_inner());

    if tasks.is_empty() {
        let total = app.input_files.len();
        return QueueStats {
            total,
            pending: total,
            active,
            ..Default::default()
        };
    }

    let mut stats = QueueStats {
        total: tasks.len(),
        active,
        ..Default::default()
    };
    let mut progress_sum = 0.0f32;

    for task in tasks.iter() {
        match &task.status {
            ConversionStatus::Pending => stats.pending += 1,
            ConversionStatus::Running => {
                stats.running += 1;
                stats.speed += task.progress.speed.max(0.0);
            }
            ConversionStatus::Completed => stats.completed += 1,
            ConversionStatus::Failed(_) => stats.failed += 1,
            ConversionStatus::Cancelled => stats.cancelled += 1,
            ConversionStatus::Skipped => stats.skipped += 1,
        }

        progress_sum += match &task.status {
            ConversionStatus::Completed
            | ConversionStatus::Failed(_)
            | ConversionStatus::Cancelled
            | ConversionStatus::Skipped => 100.0,
            _ => task.progress.percent.clamp(0.0, 100.0),
        };
    }

    stats.progress = (progress_sum / (stats.total as f32 * 100.0)).clamp(0.0, 1.0);
    stats.active = stats.active.max(stats.running);
    stats
}
