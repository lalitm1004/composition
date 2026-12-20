//! Contribution rendering for the `composition` CLI.

use composition_core::Report;

const BAR_WIDTH: usize = 40;

/// Print a table of code, comment, and blank buckets per language, with a bar
/// proportional to each language's code count.
pub fn display(report: &Report, scale: f32) {
    if report.per_language.is_empty() {
        println!("No files matched any language profile.");
        return;
    }

    let max_code = report
        .per_language
        .iter()
        .map(|stats| stats.counts.code)
        .max()
        .unwrap_or(1)
        .max(1);

    println!();
    println!(
        "{:<16} {:>10} {:>10} {:>10} {:>10}",
        "Language", "Code", "Comment", "Blank", "Total"
    );

    for stats in &report.per_language {
        let width = (stats.counts.code as f32 / max_code as f32 * BAR_WIDTH as f32 * scale).round()
            as usize;
        let bar = "#".repeat(width);
        println!(
            "{:<16} {:>10} {:>10} {:>10} {:>10}  {}",
            stats.name,
            stats.counts.code,
            stats.counts.comment,
            stats.counts.blank,
            stats.counts.total(),
            bar,
        );
    }

    println!();
    println!(
        "{:<16} {:>10} {:>10} {:>10} {:>10}",
        "Total",
        report.total.code,
        report.total.comment,
        report.total.blank,
        report.total.total(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{LanguageStats, LineCounts};

    #[test]
    fn bar_scales_with_code() {
        // A trivial smoke test that display does not panic on empty/typical input.
        let report = Report {
            per_language: vec![LanguageStats {
                name: "Rust".to_string(),
                counts: LineCounts {
                    code: 10,
                    comment: 2,
                    blank: 1,
                },
                files: 3,
            }],
            total: LineCounts {
                code: 10,
                comment: 2,
                blank: 1,
            },
            total_files: 3,
        };
        display(&report, 1.0);
    }
}
