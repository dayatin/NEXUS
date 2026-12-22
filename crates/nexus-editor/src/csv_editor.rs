//! RFC-4180-style CSV/TSV editor preserving delimiter, BOM, line endings & leading zeros.
//!
//! Never evaluates formulas or DDE payloads; exposes formula-injection detection
//! and optional safe export neutralization (`FORMAT_MATRIX.md`).

use crate::session::EditSession;
use crate::text_editor::{LineEnding, detect_line_ending};
use nexus_documents::looks_binary;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

const UTF8_BOM: &[u8; 3] = b"\xEF\xBB\xBF";

/// Editable tabular CSV/TSV document keeping all cell values as exact strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvDocument {
    delimiter: char,
    has_utf8_bom: bool,
    line_ending: LineEnding,
    trailing_newline: bool,
    rows: Vec<Vec<String>>,
    quoted: Vec<Vec<bool>>,
}

impl CsvDocument {
    /// Parse UTF-8 CSV or TSV bytes using `delimiter` (typically `','` or `'\t'`).
    pub fn parse(bytes: &[u8], delimiter: char) -> NexusResult<Self> {
        if delimiter == '"' || delimiter == '\n' || delimiter == '\r' {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "invalid CSV delimiter",
                false,
            ));
        }
        if looks_binary(bytes) {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "binary bytes detected in delimited document",
                false,
            ));
        }
        let (has_utf8_bom, body) = if bytes.starts_with(UTF8_BOM) {
            (true, &bytes[3..])
        } else {
            (false, bytes)
        };
        let text = std::str::from_utf8(body).map_err(|_| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "delimited file is not valid UTF-8",
                false,
            )
        })?;

        let line_ending = detect_line_ending(text);
        let trailing_newline = text.ends_with('\n');
        let (rows, quoted) = parse_rfc4180(text, delimiter)?;

        Ok(Self {
            delimiter,
            has_utf8_bom,
            line_ending,
            trailing_newline,
            rows,
            quoted,
        })
    }

    /// Configured delimiter character.
    pub fn delimiter(&self) -> char {
        self.delimiter
    }

    /// All parsed rows (including header row if present).
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// Detected line-ending convention.
    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    /// Whether a UTF-8 BOM was present on open.
    pub fn has_utf8_bom(&self) -> bool {
        self.has_utf8_bom
    }

    /// Update a cell value by 0-based `(row, col)` without numeric coercion.
    pub fn set_cell(
        &mut self,
        row: usize,
        col: usize,
        value: impl Into<String>,
    ) -> NexusResult<()> {
        let r = self.rows.get_mut(row).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("row index {row} out of bounds"),
                false,
            )
        })?;
        let c = r.get_mut(col).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("col index {col} out of bounds"),
                false,
            )
        })?;
        *c = value.into();
        Ok(())
    }

    /// Append a new row.
    pub fn append_row(&mut self, row: Vec<String>) {
        self.quoted.push(vec![false; row.len()]);
        self.rows.push(row);
    }

    /// Remove a row by 0-based index, returning the removed cells.
    pub fn remove_row(&mut self, row: usize) -> NexusResult<Vec<String>> {
        if row >= self.rows.len() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("row index {row} out of bounds"),
                false,
            ));
        }
        self.quoted.remove(row);
        Ok(self.rows.remove(row))
    }

    /// Return `(row, col)` coordinates of cells starting with formula-injection triggers.
    pub fn formula_injection_cells(&self) -> Vec<(usize, usize)> {
        let mut risky = Vec::new();
        for (r_idx, row) in self.rows.iter().enumerate() {
            for (c_idx, cell) in row.iter().enumerate() {
                if is_formula_risk(cell) {
                    risky.push((r_idx, c_idx));
                }
            }
        }
        risky
    }

    /// Serialize back to UTF-8 bytes preserving delimiter, BOM, line endings & RFC-4180 quoting.
    ///
    /// When `neutralize_formulas` is `true`, cells starting with formula-injection characters
    /// are prefixed with `'` on export (never executed).
    pub fn to_bytes(&self, neutralize_formulas: bool) -> Vec<u8> {
        let sep = match self.line_ending {
            LineEnding::CrLf => "\r\n",
            LineEnding::Lf | LineEnding::Mixed => "\n",
        };
        let mut out = String::new();
        for (r_idx, row) in self.rows.iter().enumerate() {
            if r_idx > 0 {
                out.push_str(sep);
            }
            for (c_idx, raw_cell) in row.iter().enumerate() {
                if c_idx > 0 {
                    out.push(self.delimiter);
                }
                let cell = if neutralize_formulas && is_formula_risk(raw_cell) {
                    format!("'{raw_cell}")
                } else {
                    raw_cell.clone()
                };
                let keep_quote = self
                    .quoted
                    .get(r_idx)
                    .and_then(|rq| rq.get(c_idx))
                    .copied()
                    .unwrap_or(false);
                if keep_quote || needs_quoting(&cell, self.delimiter) {
                    out.push('"');
                    for ch in cell.chars() {
                        if ch == '"' {
                            out.push('"');
                        }
                        out.push(ch);
                    }
                    out.push('"');
                } else {
                    out.push_str(&cell);
                }
            }
        }
        if self.trailing_newline && !self.rows.is_empty() {
            out.push_str(sep);
        }

        let mut bytes = Vec::with_capacity(out.len() + usize::from(self.has_utf8_bom) * 3);
        if self.has_utf8_bom {
            bytes.extend_from_slice(UTF8_BOM);
        }
        bytes.extend_from_slice(out.as_bytes());
        bytes
    }

    /// Commit serialized CSV/TSV bytes into an [`EditSession`].
    pub fn apply_to_session(&self, session: &mut EditSession, neutralize_formulas: bool) {
        session.apply_edit(self.to_bytes(neutralize_formulas));
    }
}

fn is_formula_risk(cell: &str) -> bool {
    cell.starts_with(['=', '+', '-', '@', '\t', '\r'])
}

fn needs_quoting(cell: &str, delimiter: char) -> bool {
    cell.contains(delimiter) || cell.contains('"') || cell.contains('\n') || cell.contains('\r')
}

type ParsedCsv = (Vec<Vec<String>>, Vec<Vec<bool>>);

fn parse_rfc4180(text: &str, delimiter: char) -> NexusResult<ParsedCsv> {
    if text.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut quoted_rows: Vec<Vec<bool>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut q_row: Vec<bool> = Vec::new();
    let mut field = String::new();
    let mut field_quoted = false;
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }

        if ch == '"' && field.is_empty() {
            in_quotes = true;
            field_quoted = true;
        } else if ch == delimiter {
            row.push(std::mem::take(&mut field));
            q_row.push(field_quoted);
            field_quoted = false;
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            q_row.push(field_quoted);
            field_quoted = false;
            rows.push(std::mem::take(&mut row));
            quoted_rows.push(std::mem::take(&mut q_row));
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field));
            q_row.push(field_quoted);
            field_quoted = false;
            rows.push(std::mem::take(&mut row));
            quoted_rows.push(std::mem::take(&mut q_row));
        } else {
            field.push(ch);
        }
    }

    if in_quotes {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "unclosed quoted field in delimited document",
            false,
        ));
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        q_row.push(field_quoted);
        rows.push(row);
        quoted_rows.push(q_row);
    }

    Ok((rows, quoted_rows))
}
