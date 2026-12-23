//! Bounded delimited-record syntax for `FMT-DIALECT-1` consumers in separate closures.
//!
//! This codec owns quoting and record framing only. It performs no I/O, character-set or
//! container decoding, header normalization, source validation, or quarantine policy.

use std::fmt;
use std::iter::FusedIterator;

use serde::{Deserialize, Serialize};

/// How a publisher treats a quote inside a quoted cell (`quote_rule` in `FMT-DIALECT-1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteRule {
    /// Inner quotes are doubled, and a quoted cell may hold separators and newlines.
    #[default]
    Rfc4180,
    /// Text is wrapped in quotes and inner quotes are not escaped. Every record must have as many
    /// cells as the first. With W - 1 separators there is one way to split a record into W cells,
    /// so no cell holds a separator and inner quotes are text. Any other count refuses.
    PublisherUnescaped,
}

/// Explicit bounds on decoded input and the records produced from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DelimitedBudget {
    pub max_input_bytes: usize,
    pub max_record_bytes: usize,
    pub max_fields: usize,
    pub max_records: u64,
}

impl Default for DelimitedBudget {
    fn default() -> Self {
        // These bounds exceed the CLI's existing 512 KiB local-input limit, including
        // its largest possible field/record counts and Latin-1-to-UTF-8 expansion.
        Self {
            max_input_bytes: 256 * 1024 * 1024,
            max_record_bytes: 256 * 1024 * 1024,
            max_fields: 1024 * 1024,
            max_records: 16 * 1024 * 1024,
        }
    }
}

/// A complete logical record. Embedded newlines remain inside both `raw` and its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelimitedRecord<'a> {
    /// Original record bytes as text, excluding its terminating newline and an initial BOM.
    pub raw: &'a str,
    pub fields: Vec<String>,
    /// One-based logical ordinal, including the header if the consumer uses one.
    pub record_number: u64,
    /// One-based physical source line on which this record begins.
    pub start_line: u64,
    /// Byte range in the original decoded input, excluding the terminating newline.
    pub byte_start: usize,
    pub byte_end: usize,
}

impl DelimitedRecord<'_> {
    /// The record rebuilt from its decoded cells. `raw` only says which cells have an outer pair of
    /// quotes. The result equals `raw` exactly when `QuoteRule::PublisherUnescaped` lost nothing.
    pub fn rejoined(&self, delimiter: char) -> String {
        let mut out = String::with_capacity(self.raw.len());
        for (index, field) in self.fields.iter().enumerate() {
            if index > 0 {
                out.push(delimiter);
            }
            // While the rebuilt part matches, this cell starts at `out.len()` in `raw`.
            let rest = self.raw.get(out.len()..).unwrap_or_default();
            let quote = if rest.starts_with('"') { "\"" } else { "" };
            out.push_str(quote);
            out.push_str(field);
            out.push_str(quote);
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelimitedErrorKind {
    InvalidDelimiter,
    InvalidLineEnding,
    InputBudgetExceeded,
    RecordBudgetExceeded,
    FieldBudgetExceeded,
    RecordCountBudgetExceeded,
    QuoteInUnquotedField,
    CharactersAfterClosingQuote,
    UnterminatedQuotedField,
    UnexpectedDelimiterCount,
    UnexpectedLineEnding,
}

impl DelimitedErrorKind {
    pub const fn reason(self) -> &'static str {
        match self {
            Self::InvalidDelimiter => "invalid_delimited_separator",
            Self::InvalidLineEnding => "invalid_delimited_line_ending",
            Self::InputBudgetExceeded => "delimited_input_budget_exceeded",
            Self::RecordBudgetExceeded => "delimited_record_budget_exceeded",
            Self::FieldBudgetExceeded => "delimited_field_budget_exceeded",
            Self::RecordCountBudgetExceeded => "delimited_record_count_budget_exceeded",
            Self::QuoteInUnquotedField => "quote_in_unquoted_field",
            Self::CharactersAfterClosingQuote => "characters_after_closing_quote",
            Self::UnterminatedQuotedField => "unterminated_quoted_field",
            Self::UnexpectedDelimiterCount => "unexpected_delimiter_count",
            Self::UnexpectedLineEnding => "unexpected_line_ending",
        }
    }
}

/// Content-free diagnostics: source text and field values are never copied into errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelimitedError {
    pub kind: DelimitedErrorKind,
    pub record_number: u64,
    pub start_line: u64,
    pub line: u64,
    pub byte_offset: usize,
}

impl fmt::Display for DelimitedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at byte {} (record {}, source line {}, record starts on line {})",
            self.kind.reason(),
            self.byte_offset,
            self.record_number,
            self.line,
            self.start_line
        )
    }
}

impl std::error::Error for DelimitedError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldState {
    Start,
    Unquoted,
    Quoted,
    AfterQuote,
}

/// Streaming, single-pass record decoder. A failure permanently ends the iterator.
///
/// `QuoteRule::Rfc4180`: quotes may open only at a field boundary. Inside quoted fields, doubled
/// quotes decode to one quote and newlines retain their original bytes. After a closing quote, only
/// a delimiter, record terminator, or EOF is valid. LF, CRLF, and CR terminate unquoted records.
/// Blank physical records are emitted as one empty field.
///
/// `QuoteRule::PublisherUnescaped`: a record ends at the first CR or LF, which must be the
/// dialect's line ending. A cell has no quote, or an outer pair around text kept byte for byte.
///
/// Under both rules a final terminator does not invent a row.
pub struct DelimitedRecords<'a> {
    text: &'a str,
    delimiter: char,
    /// The only line ending allowed; set under `QuoteRule::PublisherUnescaped`.
    unescaped_ending: Option<&'static str>,
    /// Cells in the first record, for `QuoteRule::PublisherUnescaped`.
    width: Option<usize>,
    budget: DelimitedBudget,
    position: usize,
    line: u64,
    records_seen: u64,
    done: bool,
}

impl<'a> DelimitedRecords<'a> {
    /// Records under `QuoteRule::Rfc4180`.
    pub fn new(
        text: &'a str,
        delimiter: &str,
        budget: DelimitedBudget,
    ) -> Result<Self, DelimitedError> {
        Self::with_rule(text, delimiter, QuoteRule::Rfc4180, "", budget)
    }

    /// Records under a dialect's `quote_rule`. `line_ending` is the registry's `crlf` or `lf`;
    /// `QuoteRule::Rfc4180` accepts every ending and ignores it.
    pub fn with_rule(
        text: &'a str,
        delimiter: &str,
        rule: QuoteRule,
        line_ending: &str,
        budget: DelimitedBudget,
    ) -> Result<Self, DelimitedError> {
        let initial_error = |kind| DelimitedError {
            kind,
            record_number: 1,
            start_line: 1,
            line: 1,
            byte_offset: 0,
        };
        let mut delimiter_chars = delimiter.chars();
        let delimiter = match (delimiter_chars.next(), delimiter_chars.next()) {
            (Some(c), None) if !matches!(c, '"' | '\r' | '\n' | '\0') => c,
            _ => return Err(initial_error(DelimitedErrorKind::InvalidDelimiter)),
        };
        let unescaped_ending = match (rule, line_ending) {
            (QuoteRule::Rfc4180, _) => None,
            (QuoteRule::PublisherUnescaped, "crlf") => Some("\r\n"),
            (QuoteRule::PublisherUnescaped, "lf") => Some("\n"),
            _ => return Err(initial_error(DelimitedErrorKind::InvalidLineEnding)),
        };
        if text.len() > budget.max_input_bytes {
            return Err(initial_error(DelimitedErrorKind::InputBudgetExceeded));
        }
        Ok(Self {
            text,
            delimiter,
            unescaped_ending,
            width: None,
            budget,
            position: if text.starts_with('\u{feff}') { 3 } else { 0 },
            line: 1,
            records_seen: 0,
            done: false,
        })
    }

    fn error(&self, kind: DelimitedErrorKind, start_line: u64) -> DelimitedError {
        DelimitedError {
            kind,
            record_number: self.records_seen.saturating_add(1),
            start_line,
            line: self.line,
            byte_offset: self.position,
        }
    }

    fn push_field(
        &self,
        fields: &mut Vec<String>,
        field: &mut String,
        start_line: u64,
    ) -> Result<(), DelimitedError> {
        if fields.len() >= self.budget.max_fields {
            return Err(self.error(DelimitedErrorKind::FieldBudgetExceeded, start_line));
        }
        fields.push(std::mem::take(field));
        Ok(())
    }

    fn read_record(&mut self) -> Result<DelimitedRecord<'a>, DelimitedError> {
        let start = self.position;
        let start_line = self.line;
        if self.records_seen >= self.budget.max_records {
            return Err(self.error(DelimitedErrorKind::RecordCountBudgetExceeded, start_line));
        }
        if let Some(ending) = self.unescaped_ending {
            return self.read_unescaped_record(ending);
        }
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut state = FieldState::Start;
        let end;

        loop {
            let Some(c) = self.text[self.position..].chars().next() else {
                if state == FieldState::Quoted {
                    return Err(self.error(DelimitedErrorKind::UnterminatedQuotedField, start_line));
                }
                end = self.position;
                self.push_field(&mut fields, &mut field, start_line)?;
                break;
            };
            let newline_len = match c {
                '\r' if self.text[self.position..].starts_with("\r\n") => 2,
                '\r' | '\n' => 1,
                _ => 0,
            };
            if newline_len > 0 && state != FieldState::Quoted {
                end = self.position;
                self.push_field(&mut fields, &mut field, start_line)?;
                self.position += newline_len;
                self.line += 1;
                break;
            }

            let consumed = if newline_len > 0 {
                newline_len
            } else {
                c.len_utf8()
            };
            if self.position - start + consumed > self.budget.max_record_bytes {
                return Err(self.error(DelimitedErrorKind::RecordBudgetExceeded, start_line));
            }
            match state {
                FieldState::Start | FieldState::Unquoted => {
                    if c == self.delimiter {
                        self.push_field(&mut fields, &mut field, start_line)?;
                        state = FieldState::Start;
                    } else if c == '"' {
                        if state == FieldState::Unquoted {
                            return Err(
                                self.error(DelimitedErrorKind::QuoteInUnquotedField, start_line)
                            );
                        }
                        state = FieldState::Quoted;
                    } else {
                        field.push(c);
                        state = FieldState::Unquoted;
                    }
                }
                FieldState::Quoted => {
                    if c == '"' {
                        state = FieldState::AfterQuote;
                    } else {
                        field.push_str(&self.text[self.position..self.position + consumed]);
                    }
                }
                FieldState::AfterQuote => {
                    if c == '"' {
                        field.push('"');
                        state = FieldState::Quoted;
                    } else if c == self.delimiter {
                        self.push_field(&mut fields, &mut field, start_line)?;
                        state = FieldState::Start;
                    } else {
                        return Err(
                            self.error(DelimitedErrorKind::CharactersAfterClosingQuote, start_line)
                        );
                    }
                }
            }
            self.position += consumed;
            if newline_len > 0 {
                self.line += 1;
            }
        }

        self.records_seen += 1;
        Ok(DelimitedRecord {
            raw: &self.text[start..end],
            fields,
            record_number: self.records_seen,
            start_line,
            byte_start: start,
            byte_end: end,
        })
    }

    /// One record under `QuoteRule::PublisherUnescaped`: one line, split at every separator.
    fn read_unescaped_record(
        &mut self,
        ending: &str,
    ) -> Result<DelimitedRecord<'a>, DelimitedError> {
        let text = self.text;
        let (start, line) = (self.position, self.line);
        let rest = &text[start..];
        let raw = &rest[..rest.find(['\r', '\n']).unwrap_or(rest.len())];
        let end = start + raw.len();
        if raw.len() > self.budget.max_record_bytes {
            return Err(self.error(DelimitedErrorKind::RecordBudgetExceeded, line));
        }
        let terminated = end < text.len();
        if terminated && !text[end..].starts_with(ending) {
            self.position = end;
            return Err(self.error(DelimitedErrorKind::UnexpectedLineEnding, line));
        }
        let width = raw.matches(self.delimiter).count() + 1;
        if width > self.budget.max_fields {
            return Err(self.error(DelimitedErrorKind::FieldBudgetExceeded, line));
        }
        if *self.width.get_or_insert(width) != width {
            return Err(self.error(DelimitedErrorKind::UnexpectedDelimiterCount, line));
        }

        let mut fields = Vec::with_capacity(width);
        for cell in raw.split(self.delimiter) {
            // An error found in this cell points at its first byte.
            let field = match cell.strip_prefix('"') {
                Some(opened) => opened
                    .strip_suffix('"')
                    .ok_or_else(|| self.error(DelimitedErrorKind::UnterminatedQuotedField, line))?,
                None if cell.contains('"') => {
                    return Err(self.error(DelimitedErrorKind::QuoteInUnquotedField, line));
                }
                None => cell,
            };
            fields.push(field.to_owned());
            self.position += cell.len() + self.delimiter.len_utf8();
        }

        self.position = end;
        if terminated {
            self.position += ending.len();
            self.line += 1;
        }
        self.records_seen += 1;
        Ok(DelimitedRecord {
            raw,
            fields,
            record_number: self.records_seen,
            start_line: line,
            byte_start: start,
            byte_end: end,
        })
    }
}

impl<'a> Iterator for DelimitedRecords<'a> {
    type Item = Result<DelimitedRecord<'a>, DelimitedError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done || self.position >= self.text.len() {
            self.done = true;
            return None;
        }
        let result = self.read_record();
        if result.is_err() {
            self.done = true;
        }
        Some(result)
    }
}

impl FusedIterator for DelimitedRecords<'_> {}
