//! Contribution rendering for the `composition` CLI.

use composition_core::Report;

#[derive(Clone, Copy)]
enum Align {
    Left,
    Right,
}

/// Print a table of code, comment, and blank buckets per language, with a
/// solid-bar distribution column proportional to each language's share of code.
pub fn display(report: &Report, scale: f32, bar_width: usize) {
    if report.per_language.is_empty() {
        println!("No files matched any language profile.");
        return;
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

    println!(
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
    println!("{}", separator(&widths));

    for (stats, bar) in report.per_language.iter().zip(&bars) {
        let cells = [
            stats.name.clone(),
            stats.counts.code.to_string(),
            stats.counts.comment.to_string(),
            stats.counts.blank.to_string(),
            stats.counts.total().to_string(),
            bar.clone(),
        ];
        println!("{}", row(&cells, &widths, &aligns));
    }

    println!("{}", separator(&widths));
    let totals = [
        "Total".to_string(),
        report.total.code.to_string(),
        report.total.comment.to_string(),
        report.total.blank.to_string(),
        report.total.total().to_string(),
        String::new(),
    ];
    println!("{}", row(&totals, &widths, &aligns));
}

/// A solid-bar distribution: filled `█` blocks proportional to a language's
/// share of the total code, up to `bar_width` blocks and scaled by `scale`.
fn bar(code: u64, total: u64, scale: f32, bar_width: usize) -> String {
    let filled = (code as f32 / total as f32 * bar_width as f32 * scale).round() as usize;
    "█".repeat(filled.min(bar_width))
}

fn digits(n: u64) -> usize {
    n.to_string().len()
}

fn pad(s: &str, width: usize, align: Align) -> String {
    let len = s.chars().count();
    if len >= width {
        return s.to_string();
    }
    let fill = " ".repeat(width - len);
    match align {
        Align::Left => format!("{s}{fill}"),
        Align::Right => format!("{fill}{s}"),
    }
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
    fn pad_respects_alignment() {
        assert_eq!(pad("x", 4, Align::Left), "x   ");
        assert_eq!(pad("x", 4, Align::Right), "   x");
    }

    #[test]
    fn display_does_not_panic() {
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
        display(&report, 1.0, WIDTH);
    }
}
