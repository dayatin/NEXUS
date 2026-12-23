//! Deterministic local document expiry, renewal, and action-date radar (`Subphase 6.2.2`).
//!
//! Security & honesty invariants:
//! - Pure Rust, zero network access, zero new dependencies.
//! - Untrusted document text is never executed; returned excerpts are strictly bounded UTF-8.
//! - Never fabricates dates: only emits validated real calendar dates found alongside keywords.

use std::collections::BTreeSet;

/// Maximum lines scanned per document to bound CPU work.
pub const MAX_EXPIRY_SCAN_LINES: usize = 4_000;

/// Maximum findings retained per single document.
pub const MAX_FINDINGS_PER_DOC: usize = 50;

/// Maximum excerpt length in characters.
const MAX_EXCERPT_CHARS: usize = 160;

/// Deterministic finding extracted from indexed document text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpiryFinding {
    /// Category tag (`expiry`, `renewal`, `due_date`, `warranty`, `policy`, `invoice`).
    pub category: &'static str,
    /// Normalized calendar date (`YYYY-MM-DD`).
    pub date_iso: String,
    /// Bounded trimmed line excerpt containing the keyword/date (untrusted data).
    pub excerpt: String,
}

/// Extract validated expiry/renewal/action dates from plain document text.
pub fn extract_expiry_findings(text: &str) -> Vec<ExpiryFinding> {
    let mut findings = Vec::new();
    let mut seen: BTreeSet<(&'static str, String)> = BTreeSet::new();
    let lines: Vec<&str> = text.lines().take(MAX_EXPIRY_SCAN_LINES).collect();

    for (idx, raw_line) in lines.iter().enumerate() {
        if findings.len() >= MAX_FINDINGS_PER_DOC {
            break;
        }
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        let Some(category) = classify_action_keyword(&lower) else {
            continue;
        };

        let mut dates = extract_dates_in_text(line);
        // Also peek at the immediately following line when a label ends with ':' (e.g. "Due Date:\n2027-03-15").
        if dates.is_empty() && idx + 1 < lines.len() {
            dates = extract_dates_in_text(lines[idx + 1].trim());
        }

        for date_iso in dates {
            if findings.len() >= MAX_FINDINGS_PER_DOC {
                break;
            }
            if seen.insert((category, date_iso.clone())) {
                let excerpt = truncate_chars(line, MAX_EXCERPT_CHARS);
                findings.push(ExpiryFinding {
                    category,
                    date_iso,
                    excerpt,
                });
            }
        }
    }

    findings.sort_by(|a, b| a.date_iso.cmp(&b.date_iso).then(a.category.cmp(b.category)));
    findings
}

fn classify_action_keyword(lower: &str) -> Option<&'static str> {
    if lower.contains("expir") {
        Some("expiry")
    } else if lower.contains("renew") {
        Some("renewal")
    } else if lower.contains("due date")
        || lower.contains("payment due")
        || lower.contains("due on")
        || lower.contains("due by")
    {
        Some("due_date")
    } else if lower.contains("warranty") {
        Some("warranty")
    } else if lower.contains("policy") {
        Some("policy")
    } else if lower.contains("invoice") {
        Some("invoice")
    } else {
        None
    }
}

fn extract_dates_in_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let len = bytes.len();

    // 1. ISO-style YYYY-MM-DD or YYYY/MM/DD
    let mut i = 0usize;
    while i + 10 <= len {
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
        let next_ok = i + 10 == len || !bytes[i + 10].is_ascii_digit();
        if prev_ok
            && next_ok
            && bytes[i..i + 4].iter().all(|b| b.is_ascii_digit())
            && matches!(bytes[i + 4], b'-' | b'/')
            && bytes[i + 5..i + 7].iter().all(|b| b.is_ascii_digit())
            && bytes[i + 7] == bytes[i + 4]
            && bytes[i + 8..i + 10].iter().all(|b| b.is_ascii_digit())
            && let (Ok(y), Ok(m), Ok(d)) = (
                text[i..i + 4].parse::<u32>(),
                text[i + 5..i + 7].parse::<u32>(),
                text[i + 8..i + 10].parse::<u32>(),
            )
            && is_valid_ymd(y, m, d)
        {
            out.push(format!("{y:04}-{m:02}-{d:02}"));
            i += 10;
            continue;
        }
        i += 1;
    }

    // 2. Numeric DD/MM/YYYY or MM/DD/YYYY (also '-' separator)
    let mut j = 0usize;
    while j + 10 <= len {
        let prev_ok = j == 0 || !bytes[j - 1].is_ascii_digit();
        let next_ok = j + 10 == len || !bytes[j + 10].is_ascii_digit();
        if prev_ok
            && next_ok
            && bytes[j..j + 2].iter().all(|b| b.is_ascii_digit())
            && matches!(bytes[j + 2], b'/' | b'-')
            && bytes[j + 3..j + 5].iter().all(|b| b.is_ascii_digit())
            && bytes[j + 5] == bytes[j + 2]
            && bytes[j + 6..j + 10].iter().all(|b| b.is_ascii_digit())
            && let (Ok(a), Ok(b), Ok(y)) = (
                text[j..j + 2].parse::<u32>(),
                text[j + 3..j + 5].parse::<u32>(),
                text[j + 6..j + 10].parse::<u32>(),
            )
        {
            let (m, d) = if a > 12 && b <= 12 { (b, a) } else { (a, b) };
            if is_valid_ymd(y, m, d) {
                let iso = format!("{y:04}-{m:02}-{d:02}");
                if !out.contains(&iso) {
                    out.push(iso);
                }
                j += 10;
                continue;
            }
        }
        j += 1;
    }

    // 3. Written month forms: "Jan 15, 2027" or "15 January 2027"
    let tokens: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':' || c == ')')
        .filter(|t| !t.is_empty())
        .collect();
    for w in tokens.windows(3) {
        let t0 = w[0].trim_start_matches('(');
        let t1 = w[1];
        let t2 = w[2].trim_end_matches('.');
        if let (Some(m), Ok(d), Ok(y)) = (parse_month(t0), t1.parse::<u32>(), t2.parse::<u32>())
            && is_valid_ymd(y, m, d)
        {
            let iso = format!("{y:04}-{m:02}-{d:02}");
            if !out.contains(&iso) {
                out.push(iso);
            }
        } else if let (Ok(d), Some(m), Ok(y)) =
            (t0.parse::<u32>(), parse_month(t1), t2.parse::<u32>())
            && is_valid_ymd(y, m, d)
        {
            let iso = format!("{y:04}-{m:02}-{d:02}");
            if !out.contains(&iso) {
                out.push(iso);
            }
        }
    }

    out
}

fn parse_month(token: &str) -> Option<u32> {
    match token.to_ascii_lowercase().as_str() {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

fn is_valid_ymd(year: u32, month: u32, day: u32) -> bool {
    if !(1990..=2100).contains(&year) || !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) {
                29
            } else {
                28
            }
        }
        _ => return false,
    };
    day <= max_day
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_iso_written_and_numeric_dates_for_action_keywords() {
        let doc = "\
Passport expires on 2027-08-14.
Auto-renewal date: Jan 5, 2027
Invoice #441 payment due date: 31/12/2026
Hardware warranty valid until 15 February 2028
Insurance policy active through 2027/06/30
Random note on 2027-01-01 without keyword
Invalid date expires 2027-02-30
";
        let findings = extract_expiry_findings(doc);
        let pairs: Vec<(&str, &str)> = findings
            .iter()
            .map(|f| (f.category, f.date_iso.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("due_date", "2026-12-31"),
                ("renewal", "2027-01-05"),
                ("policy", "2027-06-30"),
                ("expiry", "2027-08-14"),
                ("warranty", "2028-02-15"),
            ]
        );
    }

    #[test]
    fn handles_next_line_date_after_label() {
        let doc = "Invoice due date:\n2027-04-20\n";
        let findings = extract_expiry_findings(doc);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].category, "due_date");
        assert_eq!(findings[0].date_iso, "2027-04-20");
    }
}
