//! The requirement-provenance parser — slice 1 of
//! `openspec/changes/add-requirement-provenance`.
//!
//! Purpose: parse the `## Intent` section of a change's `proposal.md` —
//! its prose paragraphs and the optional `### Provenance` table — so the
//! `spk provenance` verb can grade how each added row is grounded.
//! Responsibilities: extract the Intent section and its table rows with
//! their physical line numbers, shape-check the table
//! (`provenance.table_shape` findings), and refuse (a labeled error, never
//! partial findings) when the change directory, its proposal.md, or a
//! table row is unparseable. Rationale: parse-or-refuse keeps later
//! provenance rules (`row_unknown`, `quote_not_verbatim`, ...) building on
//! rows that are known to be structurally sound; the parser deliberately
//! preserves cell whitespace verbatim for the later verbatim-quote check.

/// One parsed Provenance table row.
#[derive(Debug, Clone)]
pub struct ProvenanceRow {
    /// The `[[id]]` link target from the `row` cell (raw cell text when
    /// the cell is not one link — shape findings carry it either way).
    pub row_id: String,
    /// The `basis` cell, verbatim (whitespace preserved for later checks).
    pub basis: String,
    /// The `ref` cell, verbatim.
    pub reference: String,
    /// 1-based physical line number of the row in `proposal.md`.
    pub line: usize,
}

/// One `provenance.*` finding.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Finding {
    pub rule_id: &'static str,
    pub file: String,
    pub line: usize,
    /// The offending row's id.
    pub row: String,
    /// The offending cell kind (`row`, `basis`, or the extra column name).
    pub cell: String,
    pub message: String,
}

/// The parsed `## Intent` section.
#[derive(Debug)]
pub struct Intent {
    /// The section's prose paragraphs, lines verbatim (whitespace runs are
    /// preserved — the later verbatim-quote check normalizes, not this).
    pub paragraphs: Vec<String>,
    /// The `### Provenance` table's data rows, when the table exists.
    pub rows: Vec<ProvenanceRow>,
    /// `provenance.table_shape` findings over the parsed table.
    pub findings: Vec<Finding>,
}

/// A refusal: the change cannot be checked at all — labeled error,
/// remediation hint, and no partial findings.
pub struct Refusal {
    pub message: String,
    pub hint: String,
}

/// The `### Provenance` heading this slice accepts.
const TABLE_HEADING: &str = "### Provenance";

/// The exact header columns the delta mandates.
const HEADER_COLUMNS: [&str; 3] = ["row", "basis", "ref"];

/// The closed basis value set.
const BASES: [&str; 2] = ["stated", "derived"];

/// Split a markdown pipe-table line into its trimmed cells. The leading
/// and trailing pipes delimit; interior pipes separate.
fn split_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// The trimmed cell is exactly one `[[id]]` link → its id.
fn one_link(cell: &str) -> Option<String> {
    let rest = cell.strip_prefix("[[")?;
    let id = rest.strip_suffix("]]")?;
    if id.is_empty() || id.contains("[[") || id.contains("]]") {
        return None;
    }
    Some(id.to_string())
}

/// The row id a cell names: the link target when the cell is one link,
/// the raw cell otherwise.
fn row_id_of(cell: &str) -> String {
    one_link(cell).unwrap_or_else(|| cell.to_string())
}

/// The `|---|` separator row between header and data rows.
fn is_separator(line: &str) -> bool {
    !line.is_empty()
        && split_cells(line)
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-'))
}

/// The parse result for one change directory.
pub enum Outcome {
    /// `proposal.md` has no `## Intent` section — out of scope, exit 0.
    NoIntent,
    /// The Intent section parsed; findings may still exist.
    Parsed(Intent),
}

/// Read and parse `<change_dir>/proposal.md`'s `## Intent` section.
///
/// Refuses (parse-or-refuse) when the directory or the proposal is
/// missing, or when a table data row has fewer cells than the header —
/// unparseable beyond column checks. Everything else becomes findings.
pub fn parse_change(change_dir: &str) -> Result<Outcome, Refusal> {
    let dir = std::path::Path::new(change_dir);
    if !dir.is_dir() {
        return Err(Refusal {
            message: format!("change directory not found: {change_dir}"),
            hint: "pass the openspec change directory that contains proposal.md (e.g. openspec/changes/<name>)".to_string(),
        });
    }
    let proposal = dir.join("proposal.md");
    let text = match std::fs::read_to_string(&proposal) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(Refusal {
                message: format!(
                    "proposal.md not found in change directory: {}",
                    proposal.display()
                ),
                hint: "every change needs a proposal.md — create one with a `## Intent` section before checking provenance".to_string(),
            });
        }
        Err(e) => {
            return Err(Refusal {
                message: format!("cannot read {}: {e}", proposal.display()),
                hint: "check the file's permissions and encoding (UTF-8 markdown expected)"
                    .to_string(),
            });
        }
    };
    // The no-`## Intent` case is its own outcome (exit 0, "no intent
    // found") — checked here so the absent heading never parses as an
    // empty section.
    if !text.lines().any(|line| line.trim() == "## Intent") {
        return Ok(Outcome::NoIntent);
    }
    parse_proposal(&text, &proposal.display().to_string()).map(Outcome::Parsed)
}

/// Parse the `## Intent` section out of proposal text. No `## Intent`
/// heading yields an empty section (the no-intent out-of-scope case).
fn parse_proposal(text: &str, file: &str) -> Result<Intent, Refusal> {
    let Some(start) = text.lines().position(|line| line.trim() == "## Intent") else {
        return Ok(Intent {
            paragraphs: vec![],
            rows: vec![],
            findings: vec![],
        });
    };
    // Section body: everything until the next level-2 heading (`### ` does
    // not end it — the Provenance table lives inside the section).
    let body: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .skip(start + 1)
        .take_while(|(_, line)| !line.trim_start().starts_with("## "))
        .collect();

    // The table block, when the section declares one: the pipe lines that
    // follow the `### Provenance` heading.
    let table: Vec<(usize, &str)> = body
        .iter()
        .skip_while(|(_, line)| line.trim() != TABLE_HEADING)
        .skip(1)
        .skip_while(|(_, line)| line.trim().is_empty())
        .map(|(n, line)| (*n, *line))
        .take_while(|(_, line)| line.trim_start().starts_with('|'))
        .collect();

    // Prose paragraphs: the section's non-blank lines before the table
    // heading, lines verbatim (whitespace preserved for the verbatim-quote
    // check in a later slice).
    let table_heading_line = body
        .iter()
        .find(|(_, line)| line.trim() == TABLE_HEADING)
        .map(|(n, _)| *n);
    let paragraphs: Vec<String> = body
        .iter()
        .take_while(|(n, _)| table_heading_line.is_none_or(|t| *n < t))
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(_, line)| (*line).to_string())
        .collect();

    let mut data = table.into_iter();
    let header_cells = data
        .next()
        .map(|(_, line)| split_cells(line))
        .unwrap_or_default();
    // Skip the `|---|` separator row between header and data rows; a
    // table without one starts its data rows right after the header.
    let mut data: Vec<(usize, &str)> = data.collect();
    if data.first().is_some_and(|(_, line)| is_separator(line)) {
        data.remove(0);
    }
    let (rows, findings) = check_rows(data, &header_cells, file)?;
    Ok(Intent {
        paragraphs,
        rows,
        findings,
    })
}

/// Shape-check the table's data rows: refusal for a truncated row (an
/// empty cell — fewer effective cells than the header, unparseable beyond
/// column checks), one `provenance.table_shape` finding per deviation
/// otherwise. Returns `(rows, findings)`; `rows` carries every parseable
/// row verbatim for the later slices' checks.
fn check_rows(
    data: Vec<(usize, &str)>,
    header_cells: &[String],
    file: &str,
) -> Result<(Vec<ProvenanceRow>, Vec<Finding>), Refusal> {
    // A header declaring columns beyond `row basis ref` (or short of them)
    // is itself a shape finding, named by its first extra column — the
    // delta: "an extra or missing column".
    let extra_column: Option<String> = if header_cells.len() > HEADER_COLUMNS.len() {
        Some(header_cells[HEADER_COLUMNS.len()].clone())
    } else if header_cells.len() < HEADER_COLUMNS.len() {
        Some(format!(
            "missing column {}",
            HEADER_COLUMNS[header_cells.len().min(HEADER_COLUMNS.len() - 1)]
        ))
    } else {
        None
    };
    let mut rows = vec![];
    let mut findings = vec![];
    let mut seen: std::collections::BTreeSet<String> = Default::default();
    for (n, line) in data {
        let line_no = n + 1;
        let mut cells = split_cells(line);
        // Unparseable beyond column checks: a row that cannot be mapped
        // onto the declared columns at all — a truncated row (fewer cells
        // than the table actually declares, or an empty cell) refuses.
        // Rows short ONLY by a header's over-declared columns are the
        // extra-column mutant: a finding above, never a refusal.
        let required = header_cells.len().min(HEADER_COLUMNS.len());
        if cells.len() < required || cells[..required].iter().any(|c| c.is_empty()) {
            return Err(Refusal {
                message: format!(
                    "provenance table row at {file}:{line_no} has fewer cells than the header declares ({} column(s))",
                    header_cells.len()
                ),
                hint: format!(
                    "give the row at line {line_no} exactly one cell per header column ({}), or remove the stray pipe",
                    HEADER_COLUMNS.join(", ")
                ),
            });
        }
        while cells.len() < HEADER_COLUMNS.len() {
            cells.push(String::new());
        }
        let row_cell = &cells[0];
        let basis = &cells[1];
        let reference = &cells[2];
        let row_id = row_id_of(row_cell);
        let shape = |cell: &str, message: String| Finding {
            rule_id: "provenance.table_shape",
            file: file.to_string(),
            line: line_no,
            row: row_id.clone(),
            cell: cell.to_string(),
            message,
        };
        if let Some(extra) = &extra_column {
            findings.push(shape(
                extra,
                format!(
                    "row `{row_id}`: the header declares an extra column `{extra}` — the table allows exactly the columns ({})",
                    HEADER_COLUMNS.join(", ")
                ),
            ));
        }
        if !BASES.contains(&basis.as_str()) {
            findings.push(shape(
                "basis",
                format!("row `{row_id}`: basis `{basis}` is not one of stated, derived"),
            ));
        }
        if one_link(row_cell).is_none() {
            findings.push(shape(
                "row",
                format!("row cell `{row_cell}` is not exactly one [[id]] link"),
            ));
        }
        if !seen.insert(row_id.clone()) {
            findings.push(shape(
                "row",
                format!("row `{row_id}` appears more than once in the Provenance table"),
            ));
        }
        rows.push(ProvenanceRow {
            row_id,
            basis: basis.clone(),
            reference: reference.clone(),
            line: line_no,
        });
    }
    Ok((rows, findings))
}
