//! Bounded delimited-record syntax for `FMT-DIALECT-1` consumers in separate closures.
//!
//! This codec owns quoting and record framing only. It performs no I/O, character-set or
//! container decoding, header normalization, source validation, or quarantine policy.

use std::fmt;
use std::iter::FusedIterator;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelimitedErrorKind {
    InvalidDelimiter,
    InputBudgetExceeded,
    RecordBudgetExceeded,
    FieldBudgetExceeded,
    RecordCountBudgetExceeded,
    QuoteInUnquotedField,
    CharactersAfterClosingQuote,
    UnterminatedQuotedField,
}

impl DelimitedErrorKind {
    pub const fn reason(self) -> &'static str {
        match self {
            Self::InvalidDelimiter => "invalid_delimited_separator",
            Self::InputBudgetExceeded => "delimited_input_budget_exceeded",
            Self::RecordBudgetExceeded => "delimited_record_budget_exceeded",
            Self::FieldBudgetExceeded => "delimited_field_budget_exceeded",
            Self::RecordCountBudgetExceeded => "delimited_record_count_budget_exceeded",
            Self::QuoteInUnquotedField => "quote_in_unquoted_field",
            Self::CharactersAfterClosingQuote => "characters_after_closing_quote",
            Self::UnterminatedQuotedField => "unterminated_quoted_field",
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
/// Quotes may open only at a field boundary. Inside quoted fields, doubled quotes decode to
/// one quote and newlines retain their original bytes. After a closing quote, only a delimiter,
/// record terminator, or EOF is valid. LF, CRLF, and CR terminate unquoted records. Blank
/// physical records are emitted as one empty field; a final terminator does not invent a row.
pub struct DelimitedRecords<'a> {
    text: &'a str,
    delimiter: char,
    budget: DelimitedBudget,
    position: usize,
    line: u64,
    records_seen: u64,
    done: bool,
}

impl<'a> DelimitedRecords<'a> {
    pub fn new(
        text: &'a str,
        delimiter: &str,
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
        if text.len() > budget.max_input_bytes {
            return Err(initial_error(DelimitedErrorKind::InputBudgetExceeded));
        }
        Ok(Self {
            text,
            delimiter,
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
