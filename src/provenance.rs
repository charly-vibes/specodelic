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

use crate::lint::reference_resolves;
use crate::spec::{Spec, parse_str};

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

/// A layer's grounding counts (add-requirement-provenance "Assumed rows
/// are listed", D2): how many of the layer's rows the Provenance table
/// lists `stated` / `derived`, and how many are assumed — the unlisted
/// rest. A listed row whose basis is neither (that cell is
/// `table_shape`'s beat) lands in none of the three counts.
#[derive(Debug, Clone, serde::Serialize)]
pub struct GroundingCounts {
    pub stated: usize,
    pub derived: usize,
    pub assumed: usize,
}

/// One `provenance.*` advisory (add-requirement-provenance "Assumed rows
/// are listed" / "Cold-read advisory", slice 4): it rides the payload's
/// `advisories` array beside `findings` and, per the delta's "Provenance
/// exit contract", never affects the exit. Field style mirrors
/// [`Finding`]; `line` is 0 where the advisory points at a whole file's
/// prose rather than a table row. Two rules use this shape:
/// `provenance.assumed` reports the default grounding (D2: assumed is
/// the default and is never written into the table — an assumption is
/// reported, not graded), and `provenance.unresolved_reference` is the
/// mechanical half of the cold read (D5: the token list is closed and
/// matched literally — whether a hit truly dangles is the reader's
/// judgement, hence advisory-only).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Advisory {
    pub rule_id: &'static str,
    /// Where the advisory points: the layer file path for
    /// `provenance.assumed`; the prose source for
    /// `provenance.unresolved_reference` (the change's proposal.md for
    /// the Intent paragraphs, the layer file for its statement).
    pub file: String,
    pub line: usize,
    pub message: String,
    /// `provenance.assumed` only: the layer's unlisted row ids.
    pub rows: Vec<String>,
    /// `provenance.assumed` only: the layer's grounding counts.
    pub counts: Option<GroundingCounts>,
    /// `provenance.unresolved_reference` only: the matched tokens, in
    /// the closed list's spellings.
    pub tokens: Vec<String>,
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

/// The cold-read advisory's closed deixis list (add-requirement-provenance
/// "Cold-read advisory", D5): tokens that lean on context the text may
/// not carry. Matched whole-word and case-insensitively
/// (`deixis_matches`); `option <n>` is the word `option` followed by a
/// number word. The list is closed on purpose — matching is only the
/// mechanical half of the cold read, so a hit warns on the advisory
/// channel and never fails the exit.
const DEIXIS_PHRASES: [&str; 7] = [
    "this",
    "these",
    "those",
    "the above",
    "as above",
    "aforementioned",
    "same as",
];

/// Split a markdown pipe-table line into its trimmed cells. The leading
/// and trailing pipes delimit; interior pipes separate.
fn split_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// The trimmed cell is exactly one `[[id]]` link → its trimmed id
/// (targets are trimmed like the shared extractor, so `[[ id ]]` is the
/// same link `spk lint` accepts).
fn one_link(cell: &str) -> Option<String> {
    let rest = cell.strip_prefix("[[")?;
    let id = rest.strip_suffix("]]")?.trim();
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

/// Collect every `*.md` under `root` the way lint's batch parser does —
/// recursive, sorted, skipping hidden/build dirs — and parse those that
/// carry spec frontmatter. A stray non-spec markdown (notes, a README)
/// is skipped silently, never a panic; parse errors on frontmatter files
/// are skipped too, matching parse_batch's notes-not-fatal handling.
fn load_specs(root: &std::path::Path) -> Vec<Spec> {
    fn walk(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                let skip = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_none_or(|n| n.starts_with('.') || n == "target" || n == "node_modules");
                if !skip {
                    walk(&p, files);
                }
            } else if p.extension().is_some_and(|e| e == "md") {
                files.push(p);
            }
        }
    }
    let mut files = vec![];
    walk(root, &mut files);
    files
        .into_iter()
        .filter_map(|f| std::fs::read_to_string(&f).ok().map(|text| (f, text)))
        .filter(|(_, text)| text.trim_start().starts_with("---"))
        .filter_map(|(f, text)| {
            parse_str(&text).ok().map(|mut s| {
                s.path = Some(f);
                s
            })
        })
        .collect()
}

/// The change's own parsed layer files (`load_specs` over its `specs/`
/// directory, paths kept) — the row set `check_refs` resolves against
/// and the files `check_intent_stated` grades.
pub fn change_specs(change_dir: &std::path::Path) -> Vec<Spec> {
    load_specs(&change_dir.join("specs"))
}

/// The reference checks over the parsed rows (add-requirement-provenance
/// D3, tasks 2.4–2.6), layered on the table_shape pass. Reuses the linter's
/// reference resolver for deployed-corpus resolution (`lint::graph::
/// reference_resolves`) so `spk provenance` and `spk lint` can never
/// disagree about what a `[[link]]` resolves to.
///
/// - `provenance.row_unknown`: the row cell names an id no layer file
///   under the change's own `specs/` directory defines.
/// - `provenance.self_derived`: a `derived` ref names a row the change
///   itself defines (change-defined wins over the deployed corpus — a
///   redefined deployed row is still self-derivation).
/// - `provenance.ref_unresolved`: a `derived` ref resolves neither as a
///   change row, nor a deployed row, nor an existing `openspec/decisions/`
///   path.
///
/// `stated` rows' refs are not checked here (verbatim quotes are slice 3).
pub fn check_refs(
    rows: &[ProvenanceRow],
    change_dir: &std::path::Path,
    file: &str,
) -> Vec<Finding> {
    // Both sides go through the one resolver: the change's own layer
    // files (including a `redefined.md` that shadows a deployed id) and
    // the deployed corpus.
    let change_specs = change_specs(change_dir);
    let corpus_specs = load_specs(std::path::Path::new("openspec/specs"));
    let finding = |row: &ProvenanceRow, cell: &str, message: String| Finding {
        rule_id: match cell {
            "row" => "provenance.row_unknown",
            _ => "provenance.ref_unresolved",
        },
        file: file.to_string(),
        line: row.line,
        row: row.row_id.clone(),
        cell: cell.to_string(),
        message,
    };
    let mut findings = vec![];
    // Change-defined: the shared resolver first, plus the Model-section
    // spelling the resolver deliberately does not treat as a link target
    // (`file_id.model.<id>` — a state/transition id under the Model
    // section, provenance rows may cite the machine itself).
    let change_defines = |id: &str| {
        reference_resolves(&change_specs, file, id)
            || id.split_once(".model.").is_some_and(|(file_id, tail)| {
                change_specs.iter().any(|s| {
                    s.id() == file_id
                        && (s.states.iter().any(|r| r.id == tail)
                            || s.transitions.iter().any(|t| t.id == tail))
                })
            })
    };
    for row in rows {
        // Row-membership: `row_id` is the link target when the cell was
        // one link, the raw cell otherwise — both name an id the change's
        // layer files must define (a non-link cell is additionally
        // `table_shape`'s beat).
        if !change_defines(&row.row_id) {
            findings.push(finding(
                row,
                "row",
                format!(
                    "row `{}`: no layer file under the change's specs/ directory defines it",
                    row.row_id
                ),
            ));
        }
        if row.basis != "derived" {
            continue;
        }
        if let Some(target) = one_link(&row.reference) {
            // Self-derivation wins over deployed resolution: any
            // change-defined target (deployed-redefined rows and Model
            // rows alike) shadows the corpus — a derived row cites the
            // corpus, not its own change.
            if change_defines(&target) {
                findings.push(Finding {
                    rule_id: "provenance.self_derived",
                    file: file.to_string(),
                    line: row.line,
                    row: row.row_id.clone(),
                    cell: "ref".to_string(),
                    message: format!(
                        "row `{row_id}`: derived ref `[[{target}]]` names a row the change itself defines — a derived row cites the corpus, not its own change",
                        row_id = row.row_id
                    ),
                });
            } else if !reference_resolves(&corpus_specs, file, &target) {
                findings.push(finding(
                    row,
                    "ref",
                    format!(
                        "row `{row_id}`: ref `[[{target}]]` resolves to no deployed row and no change row",
                        row_id = row.row_id
                    ),
                ));
            }
        } else {
            // A plain-path ref resolves only as a repository-relative
            // path to an existing file under openspec/decisions/.
            let path = std::path::Path::new(&row.reference);
            let under_decisions = !path.is_absolute()
                && path.starts_with("openspec/decisions/")
                && path.is_file();
            if !under_decisions {
                findings.push(finding(
                    row,
                    "ref",
                    format!(
                        "row `{}`: ref `{}` is neither a [[link]] nor an existing openspec/decisions/ path",
                        row.row_id, row.reference
                    ),
                ));
            }
        }
    }
    findings
}

/// Normalize whitespace for the verbatim-quote comparison
/// (add-requirement-provenance "Stated rows quote the intent"): every
/// whitespace run collapsed to one space, then trimmed. A quote split
/// across physical lines still matches (scenario "Quote across a line
/// break passes").
fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The verbatim-quote check (add-requirement-provenance "Stated rows
/// quote the intent"): a `stated` row's `ref` cell, whitespace-
/// normalized, must appear verbatim inside the normalized Intent prose.
/// A paraphrase — same meaning, different words — is
/// `provenance.quote_not_verbatim` naming that row. `derived` rows quote
/// nothing (their refs cite the corpus); the check skips them.
pub fn check_quotes(rows: &[ProvenanceRow], paragraphs: &[String], file: &str) -> Vec<Finding> {
    // The quoted text is the whole Intent prose: paragraph lines joined,
    // then normalized once with the same function as the ref cell.
    let intent = normalize(&paragraphs.join(" "));
    rows.iter()
        .filter(|row| row.basis == "stated")
        .filter(|row| !intent.contains(&normalize(&row.reference)))
        .map(|row| Finding {
            rule_id: "provenance.quote_not_verbatim",
            file: file.to_string(),
            line: row.line,
            row: row.row_id.clone(),
            cell: "ref".to_string(),
            message: format!(
                "row `{}`: stated ref is not a verbatim quote of the Intent text (after whitespace normalization)",
                row.row_id
            ),
        })
        .collect()
}

/// The stated-intent check (add-requirement-provenance "Intent rows are
/// stated", D4: the intent row is the layer's root — if the root is an
/// assumption the whole capability is): every layer file under the
/// change's `specs/` directory must have its frontmatter intent id
/// listed in the Provenance table with basis `stated`. Missing from the
/// table, or listed with any other basis, is exactly one
/// `provenance.intent_not_stated` finding naming both the layer file and
/// the intent id.
pub fn check_intent_stated(
    change_specs: &[Spec],
    rows: &[ProvenanceRow],
    file: &str,
) -> Vec<Finding> {
    change_specs
        .iter()
        .filter_map(|spec| {
            let path = spec.path.as_ref()?;
            let intent_id = spec.intent.id.clone();
            let listed = rows.iter().find(|row| row.row_id == intent_id);
            if listed.is_some_and(|row| row.basis == "stated") {
                return None;
            }
            let describe = |basis: Option<&str>| match basis {
                Some(b) => format!(
                    "row `{intent_id}`: the intent row of layer file `{}` is listed with basis `{b}`, not stated",
                    path.display()
                ),
                None => format!(
                    "row `{intent_id}`: the intent row of layer file `{}` is not listed in the Provenance table",
                    path.display()
                ),
            };
            Some(Finding {
                rule_id: "provenance.intent_not_stated",
                file: file.to_string(),
                line: listed.map(|row| row.line).unwrap_or(0),
                row: intent_id.clone(),
                cell: "row".to_string(),
                message: describe(listed.map(|row| row.basis.as_str())),
            })
        })
        .collect()
}

/// The row ids one layer file defines, in the id scheme the row checks
/// resolve against (the spellings `check_refs` matches `row_unknown`
/// against): the intent row's frontmatter id, constraints and properties
/// as `<file-id>.<id>`, model states as `<file-id>.model.<id>`, and
/// transitions as `<file-id>.<id>` — document order, intent first.
fn layer_row_ids(spec: &Spec) -> Vec<String> {
    let file_id = &spec.intent.id;
    let member = |id: &str| format!("{file_id}.{id}");
    std::iter::once(file_id.clone())
        .chain(spec.constraints.iter().map(|row| member(&row.id)))
        .chain(
            spec.states
                .iter()
                .map(|row| format!("{file_id}.model.{}", row.id)),
        )
        .chain(spec.transitions.iter().map(|row| member(&row.id)))
        .chain(spec.properties.iter().map(|row| member(&row.id)))
        .collect()
}

/// The assumed-rows advisory (add-requirement-provenance "Assumed rows
/// are listed", D2): every layer row with no Provenance row is assumed —
/// the default, never written into the table. Per layer file one
/// `provenance.assumed` advisory names the layer path, lists the assumed
/// ids (`layer_row_ids` scheme) and reports the layer's
/// stated/derived/assumed counts; a fully grounded layer emits none.
pub fn check_assumed_rows(change_specs: &[Spec], rows: &[ProvenanceRow]) -> Vec<Advisory> {
    change_specs
        .iter()
        .filter_map(|spec| {
            let path = spec.path.as_ref()?;
            let ids = layer_row_ids(spec);
            let listed = |id: &str| rows.iter().find(|row| row.row_id == id);
            let count = |basis: &str| {
                ids.iter()
                    .filter(|id| listed(id.as_str()).is_some_and(|row| row.basis == basis))
                    .count()
            };
            let stated = count("stated");
            let derived = count("derived");
            let assumed: Vec<String> = ids
                .iter()
                .filter(|id| listed(id.as_str()).is_none())
                .cloned()
                .collect();
            if assumed.is_empty() {
                return None;
            }
            let assumed_count = assumed.len();
            let layer_path = path.display();
            Some(Advisory {
                rule_id: "provenance.assumed",
                file: layer_path.to_string(),
                line: 0,
                message: format!(
                    "layer `{layer_path}`: {assumed_count} of {} rows are assumed (stated {stated}, derived {derived}, assumed {assumed_count}): {}",
                    ids.len(),
                    assumed.join(", "),
                ),
                rows: assumed,
                counts: Some(GroundingCounts {
                    stated,
                    derived,
                    assumed: assumed_count,
                }),
                tokens: vec![],
            })
        })
        .collect()
}

/// The words of `text`: maximal alphanumeric runs. Whole words are the
/// deixis match's basis — punctuation and whitespace only separate.
fn words_of(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect()
}

/// Whole-word, case-insensitive containment: the phrase's words appear
/// in `text_words` as one consecutive run (`contains_words(&words, "the
/// above")` matches "see THE ABOVE section", not "above the section").
fn contains_words(text_words: &[&str], phrase_words: &[&str]) -> bool {
    text_words.windows(phrase_words.len()).any(|window| {
        window
            .iter()
            .zip(phrase_words.iter())
            .all(|(t, p)| t.eq_ignore_ascii_case(p))
    })
}

/// The `option <n>` arm of the closed list (scenario "do option 2 as
/// above"): the word `option` followed by a number word.
fn has_option_n(text_words: &[&str]) -> bool {
    text_words.windows(2).any(|pair| {
        pair[0].eq_ignore_ascii_case("option") && pair[1].chars().all(|c| c.is_ascii_digit())
    })
}

/// The deixis tokens `text` matches, closed-list order with `option <n>`
/// last. The advisory quotes the list's own spelling — the match is
/// case-insensitive, the report canonical (D5).
fn deixis_matches(text: &str) -> Vec<String> {
    let words = words_of(text);
    DEIXIS_PHRASES
        .iter()
        .copied()
        .filter(|&phrase| contains_words(&words, &words_of(phrase)))
        .chain(has_option_n(&words).then_some("option <n>"))
        .map(str::to_string)
        .collect()
}

/// The cold-read advisory (add-requirement-provenance "Cold-read
/// advisory", D5): scan the Intent paragraph text and every change
/// layer's frontmatter intent `statement` for the closed deixis list
/// (`deixis_matches`), whole words, case-insensitively. One advisory per
/// matching prose source names the location (the proposal.md path for
/// the Intent paragraphs, the layer file path for its statement) and the
/// matched tokens; a source with no match is silent.
pub fn check_cold_read(paragraphs: &[String], change_specs: &[Spec], file: &str) -> Vec<Advisory> {
    let intent_tokens = deixis_matches(&paragraphs.join(" "));
    let from_intent = (!intent_tokens.is_empty()).then(|| Advisory {
        rule_id: "provenance.unresolved_reference",
        file: file.to_string(),
        line: 0,
        message: format!(
            "`{file}`: the Intent paragraphs lean on missing context: {} (advisory only)",
            intent_tokens.join(", ")
        ),
        rows: vec![],
        counts: None,
        tokens: intent_tokens,
    });
    let from_layers = change_specs.iter().filter_map(|spec| {
        let path = spec.path.as_ref()?;
        let tokens = deixis_matches(&spec.intent.statement);
        (!tokens.is_empty()).then(|| Advisory {
            rule_id: "provenance.unresolved_reference",
            file: path.display().to_string(),
            line: 0,
            message: format!(
                "layer `{}`: the intent statement leans on missing context: {} (advisory only)",
                path.display(),
                tokens.join(", ")
            ),
            rows: vec![],
            counts: None,
            tokens,
        })
    });
    from_intent.into_iter().chain(from_layers).collect()
}
