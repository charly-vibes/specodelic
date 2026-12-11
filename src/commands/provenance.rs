// Command handler: `spk provenance` (add-requirement-provenance slice 1).
use crate::emit_report;
use genesis::guide::{Output, OutputFormat, Verbosity};
use specodelic::provenance::{self, Outcome};

/// Run the provenance checks over a parsed Intent section: the parser's
/// shape findings ride in, then refs (slice 2, D3), verbatim quotes and
/// intent-stated (slice 3) append. Pure — the cmd shell only wraps the
/// result in the envelope (split from `cmd_provenance` so the decision
/// pipeline stays separate from I/O).
fn checked_findings(change_dir: &str, intent: provenance::Intent) -> Vec<provenance::Finding> {
    let mut findings = intent.findings;
    let file = format!("{change_dir}/proposal.md");
    findings.extend(provenance::check_refs(
        &intent.rows,
        std::path::Path::new(change_dir),
        &file,
    ));
    findings.extend(provenance::check_quotes(&intent.rows, &intent.paragraphs, &file));
    findings.extend(provenance::check_intent_stated(
        &provenance::change_specs(std::path::Path::new(change_dir)),
        &intent.rows,
        &file,
    ));
    findings
}

/// The `spk provenance <change-dir>` verb: parse-or-refuse the change's
/// `## Intent` provenance table and emit the `provenance.table_shape`
/// findings.
///
/// Exit contract (delta "Provenance exit contract"): 0 when there are no
/// findings — including the no-`## Intent`-section out-of-scope case; 1
/// when any `provenance.*` finding exists (the success-kind envelope
/// carries the payload, mirroring `cmd_lint`'s findings exit); 2 when the
/// change directory or its proposal.md is missing, or the table cannot be
/// parsed — a labeled error, a remediation hint, and zero partial
/// findings.
pub(crate) fn cmd_provenance(
    change_dir: &str,
    format: OutputFormat,
    verbosity: Verbosity,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> i32 {
    match provenance::parse_change(change_dir) {
        Err(refusal) => {
            let out: Output<serde_json::Value> =
                Output::failure(refusal.message).with_next_step(refusal.hint);
            emit_report(out, None, format, verbosity, stdout, stderr);
            2
        }
        Ok(Outcome::NoIntent) => {
            // No `## Intent` section is out of scope, not a failure
            // (delta: "Change without an Intent section is out of scope").
            // The `advisories` key stays stable for the later slices.
            let payload = serde_json::json!({
                "findings": [],
                "advisories": [],
                "message": "no intent found",
            });
            let out: Output<serde_json::Value> = Output::success(payload).with_next_step(
                "add a `## Intent` section to proposal.md to ground the change's rows",
            );
            emit_report(out, None, format, verbosity, stdout, stderr);
            0
        }
        Ok(Outcome::Parsed(intent)) => {
            // Slices 2-3 (add-requirement-provenance): refs, quotes and
            // intent-stated ride the same payload and exit path as
            // table_shape — findings joined, exit 1 when any exist.
            let findings = checked_findings(change_dir, intent);
            let payload = serde_json::json!({
                "findings": &findings,
                "advisories": [],
            });
            let mut out: Output<serde_json::Value> = Output::success(payload);
            if !findings.is_empty() {
                out = out
                    .with_next_step("fix the provenance findings above, then re-run: spk provenance");
            }
            emit_report(out, None, format, verbosity, stdout, stderr);
            usize::from(!findings.is_empty()) as i32
        }
    }
}
