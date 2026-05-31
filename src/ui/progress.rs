use std::time::Duration;

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};

pub fn connect_spinner(message: String) -> Result<ProgressBar> {
    let progress = ProgressBar::new_spinner();
    let style = ProgressStyle::with_template("{msg} {spinner}")?
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]);

    progress.set_style(style);
    progress.set_message(message);
    progress.enable_steady_tick(Duration::from_millis(120));

    Ok(progress)
}
