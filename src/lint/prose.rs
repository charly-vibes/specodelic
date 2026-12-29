//! The prose-reliance advisory (specodelic-uwwh) — a promise referenced
//! from prose with no structured link is invisible to merge.
//!
//! Purpose: warn when a defined id is relied on from another file's
//! prose (a README line, a spec's narrative) without a structured
//! `[[link]]` in that file. merge's parallel-change detection only sees
//! structured links, so a prose-only reliance merges clean even when a
//! parallel branch reverses the promise it depends on — the reliance is
//! invisible to the tool. Responsibilities: collect the corpus's defined
//! ids from the spec surfaces, read each prose surface (the narrative
//! lines of spec files, the masked text of non-spec markdown), and emit
//! one advisory per (file, id) pair whose prose mentions the id exactly
//! while the file carries no structured link to it. Rationale for the
//! conservative heuristic and the false-positive tradeoff: prose
//! mentions are common, so the scan is exact-token (the maximal id-ish
//! token around a match must equal the id — `x.a.b` never matches
//! `a.b`), structured surfaces (frontmatter, tables, States bullets,
//! headings, fenced code) are never scanned, and the finding is a
//! WARNING on the warnings channel (exit 0), never an Issue. The
//! tradeoff is accepted and documented: a rare mention that neither
//! links nor intends reliance still warns — the remediation (add the
//! explicit link, or reword) is cheap, while the failure mode the rule
//! prevents (a silently unreviewed merge) is not.

use super::Issue;
use crate::spec::Spec;

/// One prose surface: a display path plus raw text. A spec surface
/// carries its parsed [`Spec`] so the promise index, the structured-link
/// coverage check, and the structured-line mask can all see it; a
/// non-spec surface (a README, a narrative doc) is prose end to end.
#[derive(Clone)]
pub struct ProseSurface<'a> {
    pub path: String,
    pub spec: Option<&'a Spec>,
    /// The raw markdown. Borrowed when the caller already holds the
    /// text (tests, in-memory trees); owned when the surface was read
    /// from disk during this run.
    pub text: std::borrow::Cow<'a, str>,
}

/// The maximal id-ish token around a match — every run of
/// `[A-Za-z0-9_.]`, with trailing dots trimmed (sentence punctuation) —
/// must EQUAL `id` exactly. `x.a.b` never matches `a.b`; `a.b.c` never
/// matches `a.b`; `a.b.` (sentence end) matches `a.b`. Returns the byte
/// offset of the first exact mention.
fn exact_mention(text: &str, id: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let idish = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'.';
    let mut from = 0;
    while let Some(rel) = text[from..].find(id) {
        let start = from + rel;
        let end = start + id.len();
        let mut tok_start = start;
        while tok_start > 0 && idish(bytes[tok_start - 1]) {
            tok_start -= 1;
        }
        let mut tok_end = end;
        while tok_end < bytes.len() && idish(bytes[tok_end]) {
            tok_end += 1;
        }
        while tok_end > tok_start && bytes[tok_end - 1] == b'.' {
            tok_end -= 1;
        }
        if tok_start == start && &text[tok_start..tok_end] == id {
            return Some(start);
        }
        from = end;
    }
    None
}

/// Does this spec carry a structured `[[link]]` that reaches `id`? A
/// link to the id itself, to its family root, or into its family covers
/// the reliance (conservative: any structured link naming the id or
/// sharing its family silences the advisory).
fn has_structured_link(spec: &Spec, id: &str) -> bool {
    spec.links.iter().any(|l| {
        l.target == id
            || id.starts_with(&format!("{}.", l.target))
            || l.target.starts_with(&format!("{id}."))
    })
}

/// The prose mask of a markdown text: every line that is not frontmatter,
/// a structured table row, a States bullet, a heading, or fenced code,
/// kept in place (one output line per input line, so byte offsets map to
/// original line numbers). Structured surfaces are the structured-link
/// check's beat — the prose scan reads narrative only.
fn prose_mask(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 1);
    let mut in_frontmatter = false;
    let mut in_states = false;
    let mut in_fence = false;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        let prose = if i == 0 && t == "---" {
            in_frontmatter = true;
            false
        } else if in_frontmatter {
            if t == "---" {
                in_frontmatter = false;
            }
            false
        } else if t.starts_with("```") {
            in_fence = !in_fence;
            false
        } else if in_fence || t.starts_with('|') {
            // Inside a fence, or a table row: never prose, no state
            // tracking either way.
            false
        } else if t.starts_with('#') {
            // Headings are structure, never prose (the parser's own
            // reading); `### States` switches the bullet context on.
            if let Some(h) = t.strip_prefix("### ") {
                in_states = h.trim() == "States";
            } else {
                in_states = false;
            }
            false
        } else {
            !(in_states && (t == "-" || t.starts_with("- ")))
        };
        if prose {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// The prose-only reliance advisories (specodelic-uwwh): one WARNING per
/// (file, id) pair — the promise and the prose location are both named.
/// A file that defines the id never warns against itself; a file with a
/// structured link to the id never warns (structured links never warn).
pub fn prose_reliance_findings(surfaces: &[ProseSurface<'_>]) -> Vec<Issue> {
    // The promises: every id the corpus defines, with its defining file.
    // Owned — the scan is one lint run, never a manufactured 'static.
    let mut promises: Vec<(String, String)> = Vec::new();
    for surface in surfaces {
        if let Some(spec) = surface.spec {
            for (id, _) in spec.definition_texts() {
                promises.push((id, surface.path.clone()));
            }
        }
    }

    let mut findings = Vec::new();
    for surface in surfaces {
        let prose = prose_mask(surface.text.as_ref());
        for (id, def_file) in &promises {
            if *def_file == surface.path {
                continue; // a file never warns against its own ids
            }
            if let Some(spec) = surface.spec
                && has_structured_link(spec, id)
            {
                continue; // structured links never warn
            }
            if let Some(at) = exact_mention(&prose, id) {
                let line = prose[..at].matches('\n').count() + 1;
                findings.push(Issue::new(
                    "prose_only_reliance",
                    surface.path.clone(),
                    format!(
                        "prose in {path}:{line} mentions {id} (defined in {def_file}) but \
                         the file carries no structured [[{id}]] link — a prose-only \
                         reliance is invisible to spk merge's parallel-change detection; \
                         add an explicit link (advisory)",
                        path = surface.path
                    ),
                ));
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use crate::test_panic::UnwrapPanic;

    use super::*;

    /// The pinned exact-mention predicate: a longer id-ish token never
    /// matches a shorter id; sentence-final dots do.
    #[test]
    fn exact_mention_is_token_exact() {
        assert_eq!(exact_mention("see a.b today", "a.b"), Some(4));
        assert_eq!(exact_mention("see a.b.", "a.b"), Some(4));
        assert_eq!(exact_mention("(a.b) done", "a.b"), Some(1));
        assert_eq!(exact_mention("[[a.b]] link", "a.b"), Some(2));
        assert_eq!(exact_mention("x.a.b is another id", "a.b"), None);
        assert_eq!(exact_mention("a.b.c is a child row", "a.b"), None);
        assert_eq!(exact_mention("a.b2 is a different id", "a.b"), None);
        assert_eq!(exact_mention("nothing here", "a.b"), None);
    }

    fn spec_text(id: &str, traces_cell: &str) -> String {
        format!(
            "---\nid: {id}\nkind: intent\nstatement: \"THE {id} SHALL hold\"\n---\n\n\
             ## Constraints\n\n\
             | id | kind | expr | traces_to |\n\
             |----|------|------|-----------|\n\
             | c1 | invariant | `holds` | [[{id}]]{traces_cell} |\n\
             \n## Model\n\n\
             ### States\n\n- s1\n- s2\n\n\
             ### Transitions\n\n\
             | id | from | to | guard |\n\
             |----|------|----|-------|\n\
             | t | s1 | s2 | [[{id}.c1]] |\n\
             \n## Properties\n\n\
             | id | kind | derives_from | generator | predicate |\n\
             |----|------|--------------|-----------|------------|\n\
             | p | unit | [[{id}.c1]] | `g()` | `x` |\n"
        )
    }

    fn parse_spec(path: &str, text: &str) -> Spec {
        let mut spec = crate::spec::parse_str(text).unwrap_p();
        spec.path = Some(std::path::PathBuf::from(path));
        spec
    }

    fn spec_surface<'a>(path: &str, spec: &'a Spec, text: &'a str) -> ProseSurface<'a> {
        ProseSurface {
            path: path.to_string(),
            spec: Some(spec),
            text: std::borrow::Cow::Borrowed(text),
        }
    }

    /// A prose mention of a promise id in another file with no structured
    /// link warns, naming both sides (the promise and the prose line).
    #[test]
    fn prose_mention_without_structured_link_warns() {
        let f = spec_text("order.cancel", "");
        let g_text = spec_text("g", "").replace(
            "## Properties",
            "The refund flow relies on order.cancel for its promise.\n\n## Properties",
        );
        let f_spec = parse_spec("specs/f.md", &f);
        let g_spec = parse_spec("specs/g.md", &g_text);
        let f_surf = spec_surface("specs/f.md", &f_spec, &f);
        let g_surf = spec_surface("specs/g.md", &g_spec, &g_text);
        let findings = prose_reliance_findings(&[f_surf, g_surf]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].rule_id, "linter.prose_only_reliance");
        assert_eq!(findings[0].file, "specs/g.md");
        assert!(
            findings[0].message.contains("order.cancel")
                && findings[0].message.contains("specs/f.md")
                && findings[0].message.contains("specs/g.md:"),
            "both sides are named: {}",
            findings[0].message
        );
    }

    /// A structured link to the promise silences the advisory — the
    /// reliance is visible to merge.
    #[test]
    fn structured_link_never_warns() {
        let f = spec_text("order.cancel", "");
        let g_text = spec_text("g", " and [[order.cancel]]").replace(
            "## Properties",
            "Narrative mentions order.cancel too.\n\n## Properties",
        );
        let f_spec = parse_spec("specs/f.md", &f);
        let g_spec = parse_spec("specs/g.md", &g_text);
        let f_surf = spec_surface("specs/f.md", &f_spec, &f);
        let g_surf = spec_surface("specs/g.md", &g_spec, &g_text);
        let findings = prose_reliance_findings(&[f_surf, g_surf]);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// A defining file never warns against its own ids.
    #[test]
    fn own_prose_never_warns() {
        let f_text = spec_text("order.cancel", "").replace(
            "## Properties",
            "Prose restates the order.cancel promise.\n\n## Properties",
        );
        let f_spec = parse_spec("specs/f.md", &f_text);
        let f_surf = spec_surface("specs/f.md", &f_spec, &f_text);
        let findings = prose_reliance_findings(&[f_surf]);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// A non-spec surface (a README) mentioning the promise warns; its
    /// fenced code blocks and tables do not.
    #[test]
    fn readme_prose_warns_but_code_blocks_do_not() {
        let f = spec_text("order.cancel", "");
        let f_spec = parse_spec("specs/f.md", &f);
        let f_surf = spec_surface("specs/f.md", &f_spec, &f);
        let readme = "# Demo\n\nThe demo depends on order.cancel for refunds.\n\n\
                      ```\nlet x = order.cancel; // code, not prose\n```\n\n\
                      | column |\n|--------|\n| order.cancel in a table |\n";
        let findings = prose_reliance_findings(&[
            f_surf,
            ProseSurface {
                path: "README.md".into(),
                spec: None,
                text: std::borrow::Cow::Borrowed(readme),
            },
        ]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].message.contains("README.md:3"),
            "the prose line is named: {}",
            findings[0].message
        );
    }

    /// The prose mask keeps narrative lines and drops structured ones —
    /// a table-cell or frontmatter mention is never a prose mention.
    #[test]
    fn prose_mask_drops_structured_lines() {
        let text = "---\nid: f\nstatement: mentions a.b\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|-----------|\n| c1 | invariant | `x` | [[a.b]] |\n\nNarrative line mentions a.b.\n";
        let masked = prose_mask(text);
        let surviving: Vec<&str> = masked.lines().filter(|l| l.contains("a.b")).collect();
        assert_eq!(
            surviving,
            vec!["Narrative line mentions a.b."],
            "only narrative survives the mask: {masked}"
        );
    }

    /// A narrative bullet OUTSIDE the States section is prose — a README
    /// bullet naming the promise warns; a States bullet never does.
    #[test]
    fn states_bullets_are_masked_but_narrative_bullets_are_not() {
        let text = "## Model\n\n### States\n\n- mentions a.b\n\n### Other\n\n- narrative bullet mentions a.b\n";
        let masked = prose_mask(text);
        let surviving: Vec<&str> = masked.lines().filter(|l| l.contains("a.b")).collect();
        assert_eq!(
            surviving,
            vec!["- narrative bullet mentions a.b"],
            "{masked}"
        );
    }
}
