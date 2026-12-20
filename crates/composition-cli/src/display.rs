//! Contribution rendering for the `composition` CLI.

use std::fmt::Write as _;

use composition_core::Report;

use crate::utils::{Align, digits, pad};

/// Print a table of code, comment, and blank buckets per language, with a
/// solid-bar distribution column proportional to each language's share of code.
pub fn display(report: &Report, scale: f32, bar_width: usize) {
    print!("{}", render(report, scale, bar_width));
}

/// Render the report table to a string (used by [`display`] and tests).
fn render(report: &Report, scale: f32, bar_width: usize) -> String {
    if report.per_language.is_empty() {
        return "No files matched any language profile.\n".to_string();
    }

    let total_code = report.total.code.max(1);

    // Pre-compute each bar so the column can be sized to the longest actual
    // run rather than the theoretical `bar_width`.
    let bars: Vec<String> = report
        .per_language
        .iter()
        .map(|stats| bar(stats.counts.code, total_code, scale, bar_width))
        .collect();
    let max_bar_len = bars
        .iter()
        .map(|bar| bar.chars().count())
        .max()
        .unwrap_or(0);

    let name_width = report
        .per_language
        .iter()
        .map(|stats| stats.name.len())
        .max()
        .unwrap_or(0)
        .max("Language".len());

    let num_width = report
        .per_language
        .iter()
        .flat_map(|stats| {
            [
                stats.counts.code,
                stats.counts.comment,
                stats.counts.blank,
                stats.counts.total(),
            ]
        })
        .chain([
            report.total.code,
            report.total.comment,
            report.total.blank,
            report.total.total(),
        ])
        .map(digits)
        .max()
        .unwrap_or(0)
        .max("Comment".len());

    let widths = [
        name_width,
        num_width,
        num_width,
        num_width,
        num_width,
        max_bar_len.max("Distribution".len()),
    ];
    let aligns = [
        Align::Left,
        Align::Right,
        Align::Right,
        Align::Right,
        Align::Right,
        Align::Left,
    ];

    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}",
        row(
            &[
                "Language",
                "Code",
                "Comment",
                "Blank",
                "Total",
                "Distribution"
            ],
            &widths,
            &aligns,
        )
    );
    let _ = writeln!(out, "{}", separator(&widths));

    for (stats, bar) in report.per_language.iter().zip(&bars) {
        let cells = [
            stats.name.clone(),
            stats.counts.code.to_string(),
            stats.counts.comment.to_string(),
            stats.counts.blank.to_string(),
            stats.counts.total().to_string(),
            bar.clone(),
        ];
        let _ = writeln!(out, "{}", row(&cells, &widths, &aligns));
    }

    let _ = writeln!(out, "{}", separator(&widths));
    let totals = [
        "Total".to_string(),
        report.total.code.to_string(),
        report.total.comment.to_string(),
        report.total.blank.to_string(),
        report.total.total().to_string(),
        String::new(),
    ];
    let _ = writeln!(out, "{}", row(&totals, &widths, &aligns));

    out
}

/// A solid-bar distribution: filled `█` blocks proportional to a language's
/// share of the total code, up to `bar_width` blocks and scaled by `scale`.
fn bar(code: u64, total: u64, scale: f32, bar_width: usize) -> String {
    let filled = (code as f32 / total as f32 * bar_width as f32 * scale).round() as usize;
    "█".repeat(filled.min(bar_width))
}

fn row<S: AsRef<str>>(cells: &[S], widths: &[usize], aligns: &[Align]) -> String {
    let mut out = String::new();
    for (i, cell) in cells.iter().enumerate() {
        if i > 0 {
            out.push('│');
        }
        out.push(' ');
        out.push_str(&pad(cell.as_ref(), widths[i], aligns[i]));
        out.push(' ');
    }
    out
}

fn separator(widths: &[usize]) -> String {
    let mut out = String::new();
    for (i, width) in widths.iter().enumerate() {
        if i > 0 {
            out.push('┼');
        }
        out.push_str(&"─".repeat(width + 2));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{LanguageStats, LineCounts};

    const WIDTH: usize = 50;

    fn report(langs: &[(&str, LineCounts)]) -> Report {
        let per_language = langs
            .iter()
            .map(|(name, counts)| LanguageStats {
                name: name.to_string(),
                counts: *counts,
                files: 1,
            })
            .collect::<Vec<_>>();
        let total = per_language
            .iter()
            .fold(LineCounts::default(), |acc, s| acc + s.counts);
        Report {
            per_language,
            total,
            total_files: langs.len() as u64,
        }
    }

    #[test]
    fn bar_fills_proportionally() {
        let full = bar(100, 100, 1.0, WIDTH);
        assert_eq!(full.chars().filter(|&c| c == '█').count(), WIDTH);

        let half = bar(50, 100, 1.0, WIDTH);
        assert_eq!(half.chars().filter(|&c| c == '█').count(), WIDTH / 2);

        let tiny = bar(1, 100, 1.0, WIDTH);
        assert_eq!(tiny.chars().filter(|&c| c == '█').count(), 1);
    }

    #[test]
    fn bar_scales_with_scale() {
        let doubled = bar(50, 100, 2.0, WIDTH);
        assert_eq!(doubled.chars().filter(|&c| c == '█').count(), WIDTH);
    }

    #[test]
    fn bar_clamps_at_full_width() {
        let over = bar(60, 100, 2.0, WIDTH);
        assert_eq!(over.chars().filter(|&c| c == '█').count(), WIDTH);
    }

    #[test]
    fn bar_edges_are_empty() {
        // Zero code, zero scale, or zero width all produce an empty bar.
        assert!(bar(0, 100, 1.0, WIDTH).is_empty());
        assert!(bar(100, 100, 0.0, WIDTH).is_empty());
        assert!(bar(100, 100, 1.0, 0).is_empty());
    }

    #[test]
    fn render_empty_report_is_a_message() {
        let report = report(&[]);
        assert_eq!(
            render(&report, 1.0, WIDTH),
            "No files matched any language profile.\n"
        );
    }

    #[test]
    fn render_contains_headers_rows_and_totals() {
        let report = report(&[
            (
                "Rust",
                LineCounts {
                    code: 10,
                    comment: 2,
                    blank: 1,
                },
            ),
            (
                "Python",
                LineCounts {
                    code: 5,
                    comment: 1,
                    blank: 0,
                },
            ),
        ]);

        let out = render(&report, 1.0, WIDTH);

        // Header and total rows are present.
        assert!(out.contains("Language"));
        assert!(out.contains("Code"));
        assert!(out.contains("Comment"));
        assert!(out.contains("Blank"));
        assert!(out.contains("Total"));
        assert!(out.contains("Distribution"));

        // Each language and its counts appear.
        assert!(out.contains("Rust"));
        assert!(out.contains("Python"));
        assert!(out.contains("10"));
        assert!(out.contains("5"));

        // Sorted by total descending: Rust (13) before Python (6).
        assert!(out.find("Rust").unwrap() < out.find("Python").unwrap());

        // header + separator + 2 language rows + separator + total row.
        assert_eq!(out.lines().count(), 1 + 1 + 2 + 1 + 1);
    }
}
