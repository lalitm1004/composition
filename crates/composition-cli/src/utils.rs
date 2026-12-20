//! Shared helpers for the `composition` CLI.

/// Text alignment for table cells.
#[derive(Clone, Copy)]
pub(crate) enum Align {
    Left,
    Right,
}

/// The number of digits in `n`.
pub(crate) fn digits(n: u64) -> usize {
    n.to_string().len()
}

/// Pad `s` to `width` characters, aligned per `align`. Character-count based,
/// so multi-byte glyphs (like the distribution bar blocks) stay aligned.
pub(crate) fn pad(s: &str, width: usize, align: Align) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_respects_alignment() {
        assert_eq!(pad("x", 4, Align::Left), "x   ");
        assert_eq!(pad("x", 4, Align::Right), "   x");
    }

    #[test]
    fn pad_keeps_multibyte_alignment() {
        assert_eq!(pad("█", 3, Align::Left), "█  ");
    }

    #[test]
    fn digits_counts_decimal_digits() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(9), 1);
        assert_eq!(digits(10), 2);
        assert_eq!(digits(12345), 5);
    }
}
