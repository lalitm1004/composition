//! A terminal spinner shown while a task runs, cleared on completion.

use std::io::{self, IsTerminal, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// Braille spinner frames.
const FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Run `f`, showing an animated spinner with `message` on stderr until it
/// returns, then clearing the line. The spinner only appears when stderr is a
/// terminal, so piped or redirected output stays clean.
pub fn with_spinner<T>(message: &str, f: impl FnOnce() -> T) -> T {
    if !io::stderr().is_terminal() {
        return f();
    }

    let running = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&running);
    let label = message.to_string();

    let handle = thread::spawn(move || {
        let mut frame = 0;
        while flag.load(Ordering::Relaxed) {
            eprint!("\r{} {}", FRAMES[frame % FRAMES.len()], label);
            io::stderr().flush().ok();
            frame += 1;
            thread::sleep(Duration::from_millis(80));
        }
        // Erase the line and return the cursor to the start.
        eprint!("\r\x1b[2K");
        io::stderr().flush().ok();
    });

    let result = f();
    running.store(false, Ordering::Relaxed);
    let _ = handle.join();
    result
}
