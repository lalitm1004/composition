//! A terminal spinner shown while a task runs, cleared on completion.

use std::io::IsTerminal;
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

/// Braille spinner frames.
const FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Run `f`, showing an animated spinner with `message` on stderr until it
/// returns, then clearing the line. The spinner only appears when stderr is a
/// terminal, so piped or redirected output stays clean.
pub fn with_spinner<T>(message: &str, f: impl FnOnce() -> T) -> T {
    if !std::io::stderr().is_terminal() {
        return f();
    }

    let bar = ProgressBar::new_spinner();
    bar.set_style(
        ProgressStyle::with_template("{spinner} {msg}")
            .expect("static spinner template is valid")
            .tick_strings(FRAMES),
    );
    bar.set_message(message.to_string());
    bar.enable_steady_tick(Duration::from_millis(80));

    let result = f();

    bar.finish_and_clear();
    result
}
