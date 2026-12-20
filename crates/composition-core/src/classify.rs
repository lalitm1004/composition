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

use memchr::memmem;

use crate::model::{LineCounts, LineKind};
use crate::profile::{BlockComment, CommentSpec, StringSpec};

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
    /// Every opener (line comment, block start, string start), sorted by
    /// length descending so that `"""` wins over `"` and `--[[` over `--`.
    openers: Vec<Opener>,
}

#[derive(Debug, Clone)]
struct Block {
    start: Vec<u8>,
    end: Vec<u8>,
    nestable: bool,
}

#[derive(Debug, Clone)]
struct StringLit {
    start: Vec<u8>,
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
                start: string.start.as_bytes().to_vec(),
                end: string.end.as_bytes().to_vec(),
                escapes: string.escapes,
                multiline: string.multiline,
            });
            openers.push(Opener {
                bytes: string.start.as_bytes().to_vec(),
                kind: OpenerKind::String(index),
            });
        }

        openers.sort_by(|a, b| b.bytes.len().cmp(&a.bytes.len()));

        Ok(Self {
            blocks,
            strings,
            openers,
        })
    }

    /// Classify every line of `bytes` into buckets, returning the totals.
    pub fn classify(&self, bytes: &[u8]) -> LineCounts {
        let mut counts = LineCounts::default();
        let mut state = State::default();

        for_each_line(bytes, |line| {
            // A blank line is blank regardless of any open block comment or
            // multi-line string; delimiters never appear in whitespace, so the
            // scanner state simply carries across it.
            if line.iter().all(|byte| byte.is_ascii_whitespace()) {
                counts.add(LineKind::Blank);
                return;
            }
            let code = self.classify_line(line, &mut state);
            counts.add(if code {
                LineKind::Code
            } else {
                LineKind::Comment
            });
        });

        counts
    }

    fn classify_line(&self, line: &[u8], state: &mut State) -> bool {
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
            } else if line[i].is_ascii_whitespace() {
                i += 1;
            } else if let Some(opener) = self.match_opener(line, i) {
                match opener.kind {
                    OpenerKind::Line => {
                        i = line.len();
                    }
                    OpenerKind::Block(index) => {
                        state.block = Some((index, 1));
                        i += opener.bytes.len();
                    }
                    OpenerKind::String(index) => {
                        code = true;
                        state.string = Some(index);
                        i += opener.bytes.len();
                    }
                }
            } else {
                code = true;
                i += 1;
            }
        }

        code
    }

    fn match_opener(&self, line: &[u8], i: usize) -> Option<&Opener> {
        self.openers
            .iter()
            .find(|opener| line[i..].starts_with(&opener.bytes))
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

/// Iterate over the lines of `bytes`, matching Rust's `.lines()` semantics for
/// `\n` and `\r\n` (a single trailing newline does not produce an empty line).
fn for_each_line(bytes: &[u8], mut f: impl FnMut(&[u8])) {
    let mut start = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' {
            f(strip_cr(&bytes[start..i]));
            start = i + 1;
        }
    }
    if start < bytes.len() {
        f(strip_cr(&bytes[start..]));
    }
}

fn strip_cr(line: &[u8]) -> &[u8] {
    if line.last() == Some(&b'\r') {
        &line[..line.len() - 1]
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
