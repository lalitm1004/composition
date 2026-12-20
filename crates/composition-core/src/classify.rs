//! Byte-based line classification into code, comment, and blank buckets.
//!
//! A [`CommentSpec`] is compiled once into a [`CompiledCommentSpec`], then
//! reused to classify many files. Classification is deterministic and follows
//! the "code line wins" rule documented on [`LineKind`]:
//!
//! * **Blank** - the line is empty or whitespace-only.
//! * **Code** - the line contains at least one code token (including string
//!   literals). A trailing comment does not change this.
//! * **Comment** - the entire non-whitespace content of the line is a comment.

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use bstr::ByteSlice;
use memchr::memmem;

use crate::model::{LineCounts, LineKind};
use crate::profile::CommentSpec;

/// Errors produced while compiling a [`CommentSpec`].
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CompileError {
    #[error("line-comment introducer must not be empty")]
    EmptyLineComment,
    #[error("block-comment start delimiter must not be empty")]
    EmptyBlockStart,
    #[error("block-comment end delimiter must not be empty")]
    EmptyBlockEnd,
    #[error("string start delimiter must not be empty")]
    EmptyStringStart,
    #[error("string end delimiter must not be empty")]
    EmptyStringEnd,
    #[error("doc-string delimiter must not be empty")]
    EmptyDocString,
}

/// A compiled, ready-to-classify comment specification.
///
/// Build one with [`CompiledCommentSpec::compile`], then reuse it across many
/// files with [`CompiledCommentSpec::classify`]. The spec owns its delimiters
/// as bytes, so it carries no borrows and can be stored in a registry.
#[derive(Debug, Clone)]
pub struct CompiledCommentSpec {
    blocks: Vec<Block>,
    strings: Vec<StringLit>,
    /// Every opener (line comment, block start, string start), indexed by the
    /// pattern IDs of `ac`.
    openers: Vec<Opener>,
    /// Aho-Corasick automaton over the opener byte strings, or `None` when the
    /// spec has no openers (every non-blank line is code).
    ac: Option<AhoCorasick>,
}

#[derive(Debug, Clone)]
struct Block {
    start: Vec<u8>,
    end: Vec<u8>,
    nestable: bool,
}

#[derive(Debug, Clone)]
struct StringLit {
    end: Vec<u8>,
    escapes: bool,
    multiline: bool,
}

#[derive(Debug, Clone)]
struct Opener {
    bytes: Vec<u8>,
    kind: OpenerKind,
}

#[derive(Debug, Clone)]
enum OpenerKind {
    /// The rest of the line is a comment.
    Line,
    /// Enter the block comment at this index.
    Block(usize),
    /// Enter the string literal at this index.
    String(usize),
}

/// Scanner state carried across line boundaries.
#[derive(Debug, Default)]
struct State {
    /// `(block index, nesting depth)` when inside a block comment.
    block: Option<(usize, u32)>,
    /// String literal index when inside a string.
    string: Option<usize>,
}

impl CompiledCommentSpec {
    /// Validate and compile a [`CommentSpec`] into byte delimiters.
    ///
    /// An entirely empty spec is valid and simply classifies every non-blank
    /// line as code (useful for plain-text "languages").
    pub fn compile(spec: &CommentSpec) -> Result<Self, CompileError> {
        let mut blocks = Vec::new();
        let mut strings = Vec::new();
        let mut openers = Vec::new();

        for line in &spec.line {
            if line.is_empty() {
                return Err(CompileError::EmptyLineComment);
            }
            openers.push(Opener {
                bytes: line.as_bytes().to_vec(),
                kind: OpenerKind::Line,
            });
        }

        for block in &spec.block {
            if block.start.is_empty() {
                return Err(CompileError::EmptyBlockStart);
            }
            if block.end.is_empty() {
                return Err(CompileError::EmptyBlockEnd);
            }
            let index = blocks.len();
            blocks.push(Block {
                start: block.start.as_bytes().to_vec(),
                end: block.end.as_bytes().to_vec(),
                nestable: block.nestable,
            });
            openers.push(Opener {
                bytes: block.start.as_bytes().to_vec(),
                kind: OpenerKind::Block(index),
            });
        }

        // Doc strings become non-nestable blocks whose start equals their end.
        for doc in &spec.doc_strings {
            if doc.is_empty() {
                return Err(CompileError::EmptyDocString);
            }
            let index = blocks.len();
            blocks.push(Block {
                start: doc.as_bytes().to_vec(),
                end: doc.as_bytes().to_vec(),
                nestable: false,
            });
            openers.push(Opener {
                bytes: doc.as_bytes().to_vec(),
                kind: OpenerKind::Block(index),
            });
        }

        for string in &spec.strings {
            if string.start.is_empty() {
                return Err(CompileError::EmptyStringStart);
            }
            if string.end.is_empty() {
                return Err(CompileError::EmptyStringEnd);
            }
            let index = strings.len();
            strings.push(StringLit {
                end: string.end.as_bytes().to_vec(),
                escapes: string.escapes,
                multiline: string.multiline,
            });
            openers.push(Opener {
                bytes: string.start.as_bytes().to_vec(),
                kind: OpenerKind::String(index),
            });
        }

        let ac = if openers.is_empty() {
            None
        } else {
            Some(
                AhoCorasickBuilder::new()
                    .match_kind(MatchKind::LeftmostLongest)
                    .build(openers.iter().map(|opener| opener.bytes.as_slice()))
                    .expect("openers are non-empty and valid"),
            )
        };

        Ok(Self {
            blocks,
            strings,
            openers,
            ac,
        })
    }

    /// Classify every line of `bytes` into buckets, returning the totals.
    pub fn classify(&self, bytes: &[u8]) -> LineCounts {
        let Some(ac) = &self.ac else {
            // No comment syntax at all: every non-blank line is code.
            let mut counts = LineCounts::default();
            for line in bytes.lines() {
                let blank = line.iter().all(|byte| byte.is_ascii_whitespace());
                counts.add(if blank {
                    LineKind::Blank
                } else {
                    LineKind::Code
                });
            }
            return counts;
        };

        let mut counts = LineCounts::default();
        let mut state = State::default();

        for line in bytes.lines() {
            // A blank line is blank regardless of any open block comment or
            // multi-line string; delimiters never appear in whitespace, so the
            // scanner state simply carries across it.
            if line.iter().all(|byte| byte.is_ascii_whitespace()) {
                counts.add(LineKind::Blank);
                continue;
            }
            let code = self.classify_line(line, &mut state, ac);
            counts.add(if code {
                LineKind::Code
            } else {
                LineKind::Comment
            });
        }

        counts
    }

    fn classify_line(&self, line: &[u8], state: &mut State, ac: &AhoCorasick) -> bool {
        let mut code = false;
        let mut i = 0;

        while i < line.len() {
            if let Some(index) = state.string {
                let string = &self.strings[index];
                code = true;
                if let Some(end) = find_string_end(line, i, string) {
                    i = end;
                    state.string = None;
                } else if string.multiline {
                    i = line.len();
                } else {
                    // A single-line string left unterminated closes at the end
                    // of the line rather than swallowing the rest of the file.
                    i = line.len();
                    state.string = None;
                }
            } else if let Some((index, depth)) = state.block {
                let block = &self.blocks[index];
                let (depth, next) = scan_block(line, i, block, depth);
                state.block = if depth == 0 {
                    None
                } else {
                    Some((index, depth))
                };
                i = next;
            } else {
                // Code context: jump to the next opener, treating the bytes
                // before it (except whitespace) as code.
                let remaining = &line[i..];
                let Some(mat) = ac.find(remaining) else {
                    if remaining.iter().any(|byte| !byte.is_ascii_whitespace()) {
                        code = true;
                    }
                    i = line.len();
                    continue;
                };

                if remaining[..mat.start()]
                    .iter()
                    .any(|byte| !byte.is_ascii_whitespace())
                {
                    code = true;
                }

                let opener = &self.openers[mat.pattern().as_usize()];
                match opener.kind {
                    OpenerKind::Line => {
                        i = line.len();
                    }
                    OpenerKind::Block(index) => {
                        state.block = Some((index, 1));
                        i += mat.end();
                    }
                    OpenerKind::String(index) => {
                        code = true;
                        state.string = Some(index);
                        i += mat.end();
                    }
                }
            }
        }

        code
    }
}

/// Scan a block comment starting at `i`, returning the resulting depth and the
/// position just past the closing delimiter (or the end of the line).
fn scan_block(line: &[u8], i: usize, block: &Block, depth: u32) -> (u32, usize) {
    if !block.nestable {
        return match memmem::find(&line[i..], &block.end) {
            Some(pos) => (0, i + pos + block.end.len()),
            None => (1, line.len()),
        };
    }

    let mut depth = depth;
    let mut j = i;
    while j < line.len() {
        if line[j..].starts_with(&block.start) {
            depth += 1;
            j += block.start.len();
        } else if line[j..].starts_with(&block.end) {
            depth -= 1;
            j += block.end.len();
            if depth == 0 {
                return (0, j);
            }
        } else {
            j += 1;
        }
    }
    (depth, j)
}

/// Find the closing delimiter of a string literal, honoring escapes when the
/// spec requests them. Returns the index just past the closing delimiter.
fn find_string_end(line: &[u8], i: usize, string: &StringLit) -> Option<usize> {
    let end = &string.end;
    if !string.escapes {
        return memmem::find(&line[i..], end).map(|pos| i + pos + end.len());
    }

    let mut j = i;
    while let Some(pos) = memmem::find(&line[j..], end) {
        let absolute = j + pos;
        if !is_escaped(line, absolute) {
            return Some(absolute + end.len());
        }
        j = absolute + end.len();
    }
    None
}

/// Whether the byte at `pos` is preceded by an odd number of backslashes.
fn is_escaped(line: &[u8], pos: usize) -> bool {
    let mut backslashes = 0;
    let mut j = pos;
    while j > 0 && line[j - 1] == b'\\' {
        backslashes += 1;
        j -= 1;
    }
    backslashes % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{BlockComment, StringSpec};
    use proptest::prelude::*;
    use proptest::prop_oneof;
    use proptest::sample::select;
    use proptest::strategy::Just;

    fn counts(bytes: &[u8], spec: &CommentSpec) -> LineCounts {
        CompiledCommentSpec::compile(spec).unwrap().classify(bytes)
    }

    fn rust_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["//".into()],
            block: vec![BlockComment {
                start: "/*".into(),
                end: "*/".into(),
                nestable: true,
            }],
            strings: vec![
                StringSpec {
                    start: "\"".into(),
                    end: "\"".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "'".into(),
                    end: "'".into(),
                    escapes: true,
                    multiline: false,
                },
            ],
            doc_strings: vec![],
        }
    }

    fn c_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["//".into()],
            block: vec![BlockComment {
                start: "/*".into(),
                end: "*/".into(),
                nestable: false,
            }],
            strings: vec![StringSpec {
                start: "\"".into(),
                end: "\"".into(),
                escapes: true,
                multiline: false,
            }],
            doc_strings: vec![],
        }
    }

    fn python_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["#".into()],
            block: vec![],
            strings: vec![
                StringSpec {
                    start: "\"".into(),
                    end: "\"".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "'".into(),
                    end: "'".into(),
                    escapes: true,
                    multiline: false,
                },
            ],
            doc_strings: vec!["\"\"\"".into(), "'''".into()],
        }
    }

    fn js_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["//".into()],
            block: vec![BlockComment {
                start: "/*".into(),
                end: "*/".into(),
                nestable: false,
            }],
            strings: vec![
                StringSpec {
                    start: "\"".into(),
                    end: "\"".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "'".into(),
                    end: "'".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "`".into(),
                    end: "`".into(),
                    escapes: true,
                    multiline: true,
                },
            ],
            doc_strings: vec![],
        }
    }

    fn lua_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["--".into()],
            block: vec![BlockComment {
                start: "--[[".into(),
                end: "]]".into(),
                nestable: false,
            }],
            strings: vec![
                StringSpec {
                    start: "\"".into(),
                    end: "\"".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "'".into(),
                    end: "'".into(),
                    escapes: true,
                    multiline: false,
                },
                StringSpec {
                    start: "[[".into(),
                    end: "]]".into(),
                    escapes: false,
                    multiline: true,
                },
            ],
            doc_strings: vec![],
        }
    }

    #[test]
    fn empty_input_has_no_lines() {
        assert_eq!(counts(b"", &rust_spec()), LineCounts::default());
    }

    #[test]
    fn code_and_blank_lines() {
        let bytes = b"fn main() {}\n\n    let x = 1;\n";
        let result = counts(bytes, &rust_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.comment, 0);
        assert_eq!(result.blank, 1);
    }

    #[test]
    fn line_comment_is_a_comment_line() {
        let result = counts(b"// a comment\nlet x = 1;\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 1);
    }

    #[test]
    fn trailing_comment_keeps_line_as_code() {
        let result = counts(b"let x = 1; // note\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn block_comment_on_one_line() {
        let result = counts(b"/* whole line */\n", &rust_spec());
        assert_eq!(result.comment, 1);
        assert_eq!(result.code, 0);
    }

    #[test]
    fn block_comment_spanning_lines() {
        let result = counts(b"/* start\nmiddle\nend */\n", &rust_spec());
        assert_eq!(result.comment, 3);
        assert_eq!(result.code, 0);
    }

    #[test]
    fn code_after_closing_block_comment() {
        let result = counts(b"/* c */ let x = 1;\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn nested_block_comments_rust() {
        let result = counts(b"/* /* */ */\n", &rust_spec());
        assert_eq!(result.comment, 1);
        assert_eq!(result.code, 0);
    }

    #[test]
    fn non_nested_block_comments_c() {
        let result = counts(b"/* /* */ */\n", &c_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn comment_marker_inside_string_is_not_a_comment() {
        let result = counts(b"let s = \"// not a comment\";\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn escaped_quote_does_not_close_string() {
        let result = counts(b"let s = \"a\\\"b\";\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn char_literal_with_slash() {
        let result = counts(b"let c = '/';\n", &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn python_docstring_is_a_comment() {
        let bytes = b"def f():\n    \"\"\"doc\n    more\"\"\"\n    pass\n";
        let result = counts(bytes, &python_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.comment, 2);
    }

    #[test]
    fn crlf_line_endings() {
        let result = counts(b"a = 1;\r\n\r\nb = 2;\r\n", &rust_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.blank, 1);
    }

    #[test]
    fn missing_trailing_newline() {
        let result = counts(b"// comment", &rust_spec());
        assert_eq!(result.comment, 1);
    }

    #[test]
    fn empty_spec_treats_everything_as_code() {
        let result = counts(b"plain\n\ntext\n", &CommentSpec::default());
        assert_eq!(result.code, 2);
        assert_eq!(result.blank, 1);
    }

    #[test]
    fn compile_rejects_empty_delimiters() {
        let empty_line = CommentSpec {
            line: vec!["".into()],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_line).unwrap_err(),
            CompileError::EmptyLineComment
        );
    }

    #[test]
    fn compile_rejects_empty_block_and_string_delimiters() {
        let empty_block_start = CommentSpec {
            block: vec![BlockComment {
                start: "".into(),
                end: "*/".into(),
                nestable: false,
            }],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_block_start).unwrap_err(),
            CompileError::EmptyBlockStart
        );

        let empty_block_end = CommentSpec {
            block: vec![BlockComment {
                start: "/*".into(),
                end: "".into(),
                nestable: false,
            }],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_block_end).unwrap_err(),
            CompileError::EmptyBlockEnd
        );

        let empty_string_start = CommentSpec {
            strings: vec![StringSpec {
                start: "".into(),
                end: "\"".into(),
                escapes: false,
                multiline: false,
            }],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_string_start).unwrap_err(),
            CompileError::EmptyStringStart
        );

        let empty_string_end = CommentSpec {
            strings: vec![StringSpec {
                start: "\"".into(),
                end: "".into(),
                escapes: false,
                multiline: false,
            }],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_string_end).unwrap_err(),
            CompileError::EmptyStringEnd
        );

        let empty_doc = CommentSpec {
            doc_strings: vec!["".into()],
            ..CommentSpec::default()
        };
        assert_eq!(
            CompiledCommentSpec::compile(&empty_doc).unwrap_err(),
            CompileError::EmptyDocString
        );
    }

    #[test]
    fn multiline_string_spans_lines() {
        // A backtick template literal spanning lines keeps comment markers from
        // being treated as comments.
        let bytes = b"let s = `// not a comment\nstill not // comment`;\n";
        let result = counts(bytes, &js_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.comment, 0);
        assert_eq!(result.blank, 0);
    }

    #[test]
    fn blank_line_inside_multiline_string_is_blank() {
        // A blank line inside a multi-line string is still counted as blank
        // (delimiters never appear in whitespace, so scanner state carries
        // across it unchanged).
        let bytes = b"let s = `a\n\nb`;\n";
        let result = counts(bytes, &js_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.blank, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn raw_multiline_string_contains_comment_markers() {
        // Lua's `[[ ... ]]` long string is raw and multiline: `--` and `--[[`
        // inside it are not comments.
        let bytes = b"local s = [[\n-- not a comment\n]]\n";
        let result = counts(bytes, &lua_spec());
        assert_eq!(result.code, 3);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn raw_string_does_not_honor_escapes() {
        // With `escapes = false`, a backslash before the closing delimiter does
        // not prevent the string from closing.
        let spec = CommentSpec {
            strings: vec![StringSpec {
                start: "\"".into(),
                end: "\"".into(),
                escapes: false,
                multiline: false,
            }],
            ..CommentSpec::default()
        };
        let result = counts(b"let s = \"a\\\"b\";\n", &spec);
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn blank_line_inside_block_comment_is_blank() {
        let bytes = b"/* start\n\nend */\n";
        let result = counts(bytes, &c_spec());
        assert_eq!(result.comment, 2);
        assert_eq!(result.blank, 1);
        assert_eq!(result.code, 0);
    }

    #[test]
    fn unterminated_block_comment_to_eof() {
        let bytes = b"code();\n/* open\nstill open\n";
        let result = counts(bytes, &rust_spec());
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 2);
        assert_eq!(result.blank, 0);
    }

    #[test]
    fn unterminated_multiline_string_to_eof() {
        let bytes = b"let s = `open\nmore\n";
        let result = counts(bytes, &js_spec());
        assert_eq!(result.code, 2);
        assert_eq!(result.comment, 0);
    }

    #[test]
    fn multiple_line_comment_delimiters() {
        let spec = CommentSpec {
            line: vec!["//".into(), "#".into()],
            ..CommentSpec::default()
        };
        let result = counts(b"// a\n# b\ncode\n", &spec);
        assert_eq!(result.code, 1);
        assert_eq!(result.comment, 2);
    }

    #[test]
    fn single_line_docstring_is_a_comment() {
        let result = counts(b"\"\"\"doc\"\"\"\n", &python_spec());
        assert_eq!(result.comment, 1);
        assert_eq!(result.code, 0);
    }

    #[test]
    fn is_escaped_handles_backslash_parity() {
        // Two preceding backslashes: even -> the quote is not escaped.
        let line = b"a\\\\\"b";
        let pos = line.iter().position(|&b| b == b'"').unwrap();
        assert!(!is_escaped(line, pos));

        // Three preceding backslashes: odd -> the quote is escaped.
        let line = b"a\\\\\\\"b";
        let pos = line.iter().position(|&b| b == b'"').unwrap();
        assert!(is_escaped(line, pos));

        // No preceding backslash.
        assert!(!is_escaped(b"\"", 0));
    }

    // --- Property-based tests -------------------------------------------------

    /// A fixed spec whose delimiters share no prefixes, so the naive reference
    /// below needs no LeftmostLongest tie-breaking.
    fn oracle_spec() -> CommentSpec {
        CommentSpec {
            line: vec!["#".into()],
            block: vec![BlockComment {
                start: "/*".into(),
                end: "*/".into(),
                nestable: false,
            }],
            strings: vec![StringSpec {
                start: "\"".into(),
                end: "\"".into(),
                escapes: true,
                multiline: false,
            }],
            doc_strings: vec![],
        }
    }

    /// A naive, obviously-correct reference classifier for `oracle_spec`,
    /// written independently from the Aho-Corasick implementation.
    fn reference(bytes: &[u8]) -> LineCounts {
        let mut counts = LineCounts::default();
        let mut in_block = false;
        let mut in_string = false;

        for line in bytes.lines() {
            if line.iter().all(|b| b.is_ascii_whitespace()) {
                counts.add(LineKind::Blank);
                continue;
            }

            let mut code = false;
            let mut i = 0;
            while i < line.len() {
                if in_string {
                    code = true;
                    match find_unescaped_quote(line, i) {
                        Some(pos) => {
                            i = pos + 1;
                            in_string = false;
                        }
                        None => {
                            i = line.len();
                            in_string = false;
                        }
                    }
                } else if in_block {
                    match memmem::find(&line[i..], b"*/") {
                        Some(pos) => {
                            i += pos + 2;
                            in_block = false;
                        }
                        None => i = line.len(),
                    }
                } else {
                    match next_opener(line, i) {
                        None => {
                            if line[i..].iter().any(|b| !b.is_ascii_whitespace()) {
                                code = true;
                            }
                            i = line.len();
                        }
                        Some((pos, opener)) => {
                            if line[i..pos].iter().any(|b| !b.is_ascii_whitespace()) {
                                code = true;
                            }
                            match opener {
                                b'#' => i = line.len(),
                                b'/' => {
                                    in_block = true;
                                    i = pos + 2;
                                }
                                b'"' => {
                                    code = true;
                                    in_string = true;
                                    i = pos + 1;
                                }
                                _ => unreachable!(),
                            }
                        }
                    }
                }
            }

            counts.add(if code {
                LineKind::Code
            } else {
                LineKind::Comment
            });
        }

        counts
    }

    fn find_unescaped_quote(line: &[u8], start: usize) -> Option<usize> {
        let mut j = start;
        while let Some(pos) = memmem::find(&line[j..], b"\"") {
            let abs = j + pos;
            if !is_escaped(line, abs) {
                return Some(abs);
            }
            j = abs + 1;
        }
        None
    }

    fn next_opener(line: &[u8], start: usize) -> Option<(usize, u8)> {
        for j in start..line.len() {
            if line[j] == b'#' {
                return Some((j, b'#'));
            }
            if line[j] == b'"' {
                return Some((j, b'"'));
            }
            if line[j] == b'/' && line.get(j + 1) == Some(&b'*') {
                return Some((j, b'/'));
            }
        }
        None
    }

    fn spec_strategy() -> impl Strategy<Value = CommentSpec> {
        prop_oneof![
            Just(CommentSpec::default()),
            Just(rust_spec()),
            Just(c_spec()),
            Just(python_spec()),
            Just(js_spec()),
            Just(CommentSpec {
                line: vec!["//".into(), "#".into()],
                ..CommentSpec::default()
            }),
        ]
    }

    const ALPHABET: &[u8] = b"ab /#\"'*\\=`\t\n";
    const ORACLE_ALPHABET: &[u8] = b"ab /#\"*\\\t\n";

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        #[test]
        fn classify_preserves_line_count_and_is_deterministic(
            spec in spec_strategy(),
            bytes in prop::collection::vec(select(ALPHABET), 0..256),
        ) {
            let compiled = CompiledCommentSpec::compile(&spec).unwrap();
            let counts = compiled.classify(&bytes);
            let line_count = bytes.lines().count() as u64;
            prop_assert_eq!(counts.total(), line_count);
            prop_assert_eq!(compiled.classify(&bytes), counts);
        }

        #[test]
        fn classifier_matches_naive_reference(
            bytes in prop::collection::vec(select(ORACLE_ALPHABET), 0..256),
        ) {
            let compiled = CompiledCommentSpec::compile(&oracle_spec()).unwrap();
            prop_assert_eq!(compiled.classify(&bytes), reference(&bytes));
        }
    }
}
