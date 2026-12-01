//! Scenario card view (`spk graph --view scenario <slug>`) —
//! add-scenario-card.
//!
//! Purpose: pin the ONE parse-level projection joining the four
//! mechanisms around one binding row: the owning file's machine with the
//! binding's citations highlighted (exactly the exercised transitions
//! and cited states), `verifies` as precondition frames
//! (`constraint_guards_are_frames` precedent), phantom citations
//! red-dashed with no edge and no node, the three confidence tiers
//! (unconfirmed hatched < confirmed < attested over oracle records),
//! the contract archetype/test layers or their labeled `no_*` elements,
//! the labeled `no_projection` empty card at exit 0, and byte-identical
//! re-runs.
//!
//! Rationale: the card is parse-level by contract ("requires parsed, not
//! linted") — fixtures here may be lint-dirty (extra `status` columns,
//! empty guard cells) and must still render; the gates live in the
//! linter, the card renders the claim.

use crate::common::UnwrapPanic;
use assert_cmd::Command;

fn spk() -> Command {
    Command::cargo_bin("specodelic").unwrap_p()
}

/// The card fixture: f1's machine plus the binding row claiming given
/// `s1`, exercising `t1` and `t2`, asserting `s3`, verifying `c1`.
fn card_corpus(dir: &tempfile::TempDir) {
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL move from s1 to s3 through s2.\"\n---\n\n## Constraints\n\n| id | kind | expr | traces_to |\n|----|------|------|--------------------|\n| c1 | invariant | `every s2 arrival passed the c1 gate` | [[f1]] |\n\n## Model\n\n### States\n- `s1`\n- `s2`\n- `s3`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|--------------------|\n| t1 | s1 | s2 | [[f1.c1]] |\n| t2 | s2 | s3 |  |\n| t3 | s1 | s3 |  |\n\n## Requirements\n\n### Requirement: Card rendering\n\nThe card SHALL render the claimed machine elements.\n\n#### Scenario: renders the claimed machine elements\n\n- **WHEN** the card projects the binding\n- **THEN** the claimed elements render highlighted\n\n### Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n| renders-card | [[f1.s1]] | [[f1.t1]] [[f1.t2]] | [[f1.s3]] | [[f1.c1]] |\n",
    )
    .unwrap_p();
}

/// The active contract binding `renders-card`: archetype PF, one cargo test.
fn card_contract(dir: &tempfile::TempDir) -> String {
    let contracts = dir.path().join("contracts");
    std::fs::create_dir_all(&contracts).unwrap_p();
    std::fs::write(
        contracts.join("renders-card.toml"),
        "id = \"renders-card\"\ndescription = \"the card fixture contract\"\narchetype = \"PF\"\nstatus = \"active\"\nsuperseded_by = \"\"\n\n[[tests.cargo]]\nflags = \"renders_card_test\"\n",
    )
    .unwrap_p();
    contracts.to_str().unwrap_p().to_string()
}

fn card_mermaid(dir: &tempfile::TempDir, contracts: &str) -> std::process::Output {
    spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "mermaid",
            "--contracts",
            contracts,
        ])
        .output()
        .unwrap_p()
}

/// The fixture scenario's two exercised transitions and cited states are
/// EXACTLY the highlighted elements, and the one verifies constraint
/// renders exactly one precondition frame (delta acceptance row 1).
#[test]
fn scenario_card_highlights_exactly_the_claimed_elements() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    let contracts = card_contract(&dir);
    let out = card_mermaid(&dir, &contracts);
    assert!(out.status.success(), "in-scope corpus exits 0");
    let text = String::from_utf8(out.stdout).unwrap_p();
    // The binding node: tier badge, hatched while draft.
    assert!(
        text.contains("f1.renders-card [unconfirmed]") && text.contains(":::unconfirmed"),
        "draft binding renders the unconfirmed badge and hatch:\n{text}"
    );
    // Claimed states: given s1 + asserts s3 — exactly two bold nodes.
    let claimed_nodes: Vec<&str> = text.lines().filter(|l| l.contains(":::claimed")).collect();
    assert_eq!(
        claimed_nodes.len(),
        2,
        "exactly the cited states highlight (s1, s3 — not s2):\n{text}"
    );
    assert!(
        text.contains("f1_s1[\"f1.s1\"]:::claimed"),
        "given state:\n{text}"
    );
    // s3's label carries the fan-in suffix (two distinct sources) and the
    // claimed class.
    assert!(
        text.contains("f1_s3[\"f1.s3 (fan-in 2)\"]:::claimed"),
        "asserts state:\n{text}"
    );
    // Exercised transitions: exactly the two claimed folded edges bold.
    let bold_edges: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("  linkStyle") && l.contains("stroke-width:3px"))
        .collect();
    assert_eq!(
        bold_edges.len(),
        2,
        "exactly the two exercised transitions render bold:\n{text}"
    );
    assert!(
        text.contains("-->|\"f1.t1 (f1.c1)\"|") && text.contains("-->|\"f1.t2\"|"),
        "the exercised transitions fold like the states view (qualified ids, \
         guard citations as label annotations):\n{text}"
    );
    // The unexercised t3 renders (the machine context is complete) but,
    // with exactly two bold edges above, never bold.
    assert!(
        text.contains("-->|\"f1.t3\"|"),
        "the machine context renders all folded transitions:\n{text}"
    );
    // Exactly one precondition frame for the verifies constraint.
    assert_eq!(
        text.matches("verifies: f1.c1").count(),
        1,
        "exactly one frame for the cited constraint:\n{text}"
    );
    // Dotted claim edges for the machine-facing citations.
    assert!(
        text.contains("-->|\"given\"| f1_s1") && text.contains("-->|\"asserts\"| f1_s3"),
        "citations draw dotted claim edges:\n{text}"
    );
    // The contract and verdict layers render in the drawing too — the
    // present layers as labeled elements, the absent verdict layer as its
    // labeled no_* element (the all-format convention).
    assert!(
        text.contains("[\"archetype: PF — contract renders-card.toml\"]"),
        "archetype layer in the drawing:\n{text}"
    );
    assert!(
        text.contains("[\"test: cargo: renders_card_test — contract renders-card.toml\"]"),
        "test-binding layer in the drawing:\n{text}"
    );
    assert!(
        text.contains("no_conform_records[\"no_conform_records:"),
        "absent verdict layer labeled in the drawing:\n{text}"
    );
    // The contract layers render.
    assert!(text.contains("classDef claimed stroke-width:3px"));
    assert!(text.contains("classDef unconfirmed stroke:gray30,stroke-dasharray:6 3"));
}

/// The dot render carries the same projection: bold claimed elements,
/// one frame node, dotted claim edges.
#[test]
fn scenario_card_dot_pins_the_frame_and_highlights() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    let contracts = card_contract(&dir);
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "dot",
            "--contracts",
            &contracts,
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(text.starts_with("digraph scenario {"), "dot form:\n{text}");
    assert_eq!(
        text.matches("style=\"rounded,bold\"").count(),
        2,
        "exactly the cited states bold:\n{text}"
    );
    assert_eq!(
        text.matches("style=bold];").count(),
        2,
        "exactly the exercised transitions bold:\n{text}"
    );
    assert_eq!(
        text.matches("[shape=note, color=gray30, label=\"verifies: f1.c1\"];")
            .count(),
        1,
        "exactly one precondition frame (constraint_guards_are_frames precedent):\n{text}"
    );
    assert!(
        text.contains("\"f1.renders-card\" -> \"f1.s1\" [label=\"given\", style=dotted];"),
        "dotted claim edge:\n{text}"
    );
    assert!(
        text.contains("\"f1.renders-card\" [shape=note, style=dashed, color=gray30, label=\"f1.renders-card [unconfirmed]\"];"),
        "hatched draft binding node:\n{text}"
    );
    // The contract and verdict layers ride the drawing too.
    assert!(
        text.contains(
            "[shape=note, color=gray30, label=\"archetype: PF — contract renders-card.toml\"];"
        ),
        "archetype element:\n{text}"
    );
    assert!(
        text.contains("[shape=note, color=gray30, label=\"test: cargo: renders_card_test — contract renders-card.toml\"];"),
        "test-binding element:\n{text}"
    );
    assert!(
        text.contains("\"no_conform_records\" [shape=box, color=red, style=dashed, label=\"no_conform_records:"),
        "absent verdict layer labeled:\n{text}"
    );
}

/// The TSV pins the join: binding row with the tier annotation, the
/// machine's folded rows, the citation rows, the contract rows, and the
/// labeled verdict-layer element.
#[test]
fn scenario_card_tsv_pins_the_join_rows() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    let contracts = card_contract(&dir);
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "edges",
            "--contracts",
            &contracts,
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "f1.renders-card\tscenario_binding\tscenario.binding\tf1\tIntent\ttier: unconfirmed",
        "the binding row leads, tier in the annotation column:\n{text}"
    );
    assert!(
        lines.contains(&"f1.t1\tTransition\ttransitions.folded\tf1.s2\tState\tguards: f1.c1")
            && lines.contains(&"f1.t2\tTransition\ttransitions.folded\tf1.s3\tState\t"),
        "machine folded rows ride along (states view convention, qualified ids):\n{text}"
    );
    assert!(
        lines.contains(&"f1.renders-card\tscenario_binding\tscenario.given\tf1.s1\tState\t")
            && lines
                .contains(&"f1.renders-card\tscenario_binding\tscenario.on\tf1.t1\tTransition\t")
            && lines
                .contains(&"f1.renders-card\tscenario_binding\tscenario.on\tf1.t2\tTransition\t")
            && lines
                .contains(&"f1.renders-card\tscenario_binding\tscenario.asserts\tf1.s3\tState\t")
            && lines.contains(
                &"f1.renders-card\tscenario_binding\tscenario.verifies\tf1.c1\tConstraint\t"
            ),
        "the four citation rows in pinned cell order:\n{text}"
    );
    assert!(
        lines.contains(&"\t\tscenario.archetype\t\t\tPF — contract renders-card.toml"),
        "archetype row:\n{text}"
    );
    assert!(
        lines.contains(
            &"\t\tscenario.test_binding\t\t\tcargo: renders_card_test — contract renders-card.toml"
        ),
        "test binding row:\n{text}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("\t\tno_conform_records\t\t\t")),
        "absent verdict layer is its labeled element:\n{text}"
    );
    assert!(
        !text.contains("no_archetype") && !text.contains("no_test_bindings"),
        "present layers never render their absence label:\n{text}"
    );
}

/// A phantom transition id in a binding cell renders red-dashed and
/// draws NO edge and NO node — no phantom elements ever, exit 0 (the
/// fixture may be lint-dirty: the card is parse-level).
#[test]
fn scenario_card_annotates_phantom_refs_without_edges_or_nodes() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("f1.md"),
        "---\nid: f1\nkind: intent\nstatement: \"THE f1 machine SHALL move from s1 to s3 through s2.\"\n---\n\n## Model\n\n### States\n- `s1`\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| t1 | s1 | s2 |  |\n\n## Requirements\n\n### Requirement: Phantom rendering\n\nThe card SHALL annotate phantoms.\n\n#### Scenario: annotates the phantom citation\n\n- **WHEN** the binding cites an undeclared transition\n- **THEN** the card annotates it without drawing it\n\n### Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n| binds-phantom |  | [[f1.ghost]] |  |  |\n",
    )
    .unwrap_p();
    let contracts = dir.path().join("contracts");
    std::fs::create_dir_all(&contracts).unwrap_p();
    std::fs::write(
        contracts.join("binds-phantom.toml"),
        "id = \"binds-phantom\"\narchetype = \"NR\"\n",
    )
    .unwrap_p();
    for format in ["mermaid", "dot", "edges"] {
        let out = spk()
            .args([
                "graph",
                dir.path().to_str().unwrap_p(),
                "--view",
                "scenario",
                "binds-phantom",
                "--format",
                format,
                "--contracts",
                contracts.to_str().unwrap_p(),
            ])
            .output()
            .unwrap_p();
        assert!(
            out.status.success(),
            "dangling citations are not findings ({format})"
        );
        let text = String::from_utf8(out.stdout).unwrap_p();
        if format == "edges" {
            // The six-column contract: the cell name rides the field
            // column, the target the annotation column.
            assert!(
                text.contains("\t\tdangling:scenario_bindings.on\t\t\tunresolved target: f1.ghost"),
                "the phantom renders its annotation row ({format}):\n{text}"
            );
        } else {
            assert!(
                text.contains("scenario_bindings.on: f1.ghost"),
                "the phantom renders red-dashed naming the unresolved target ({format}):\n{text}"
            );
        }
        let phantom_lines: Vec<&str> = text.lines().filter(|l| l.contains("f1.ghost")).collect();
        assert_eq!(
            phantom_lines.len(),
            1,
            "the phantom appears ONLY in its annotation element ({format}):\n{text}"
        );
        assert!(
            !text.contains("\"f1.ghost\" ->") && !text.contains("-> \"f1.ghost\""),
            "no edge is drawn for an unresolved citation ({format}):\n{text}"
        );
    }
}

/// The three confidence tiers render their pinned spellings: draft
/// hatched + unconfirmed badge, confirmed without evidence the middle
/// tier, confirmed with an oracle record the strongest attested tier.
#[test]
fn scenario_card_grades_the_three_tiers() {
    let dir = tempfile::tempdir().unwrap_p();
    std::fs::write(
        dir.path().join("f2.md"),
        "---\nid: f2\nkind: intent\nstatement: \"THE f2 machine SHALL grade binding tiers.\"\n---\n\n## Model\n\n### States\n- `s1`\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| t1 | s1 | s2 |  |\n\n## Requirements\n\n### Requirement: Tier grading\n\nThe card SHALL grade tiers.\n\n#### Scenario: grades tiers\n\n- **WHEN** the card grades the bindings\n- **THEN** tiers render per status and evidence\n\n### Scenario bindings\n\n| id | status | given | on | asserts | verifies |\n|----|--------|-------|----|---------|----------|\n| binds-draft | draft | [[f2.s1]] | [[f2.t1]] |  |  |\n| binds-confirmed | confirmed | [[f2.s1]] | [[f2.t1]] |  |  |\n| binds-attested | confirmed | [[f2.s1]] | [[f2.t1]] |  |  |\n",
    )
    .unwrap_p();
    let contracts = dir.path().join("contracts");
    std::fs::create_dir_all(&contracts).unwrap_p();
    std::fs::write(
        contracts.join("tiers.toml"),
        "id = \"binds-attested\"\narchetype = \"CE\"\n\n[[tests.cargo]]\nflags = \"binds_attested_test\"\n",
    )
    .unwrap_p();
    let oracle = dir.path().join("oracle.jsonl");
    std::fs::write(
        &oracle,
        "{\"id\":\"binds-attested\",\"setup\":{\"state\":\"s1\"},\"trace\":[{\"action\":\"t1\"}]}\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "binds-draft",
            "--format",
            "mermaid",
            "--contracts",
            contracts.to_str().unwrap_p(),
            "--oracle",
            oracle.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("f2.binds-draft [unconfirmed]") && text.contains(":::unconfirmed"),
        "draft: hatched + unconfirmed badge:\n{text}"
    );
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "binds-confirmed",
            "--format",
            "mermaid",
            "--contracts",
            contracts.to_str().unwrap_p(),
            "--oracle",
            oracle.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("f2.binds-confirmed [confirmed]"),
        "confirmed without evidence: its own middle tier:\n{text}"
    );
    assert!(
        !text.contains(":::attested") && !text.contains(":::unconfirmed"),
        "the middle tier is neither hatched nor attested:\n{text}"
    );
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "binds-attested",
            "--format",
            "mermaid",
            "--contracts",
            contracts.to_str().unwrap_p(),
            "--oracle",
            oracle.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("f2.binds-attested [attested: permitted 1]") && text.contains(":::attested"),
        "confirmed + oracle evidence: the strongest tier with its verdict breakdown:\n{text}"
    );
    // The TSV tier annotation spells the same grading.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "binds-attested",
            "--format",
            "edges",
            "--contracts",
            contracts.to_str().unwrap_p(),
            "--oracle",
            oracle.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("f2.binds-attested\tscenario_binding\tscenario.binding\tf2\tIntent\ttier: attested (permitted 1)"),
        "TSV tier annotation:\n{text}"
    );
}

/// Each layer renders or renders its labeled `no_*` element: a slug the
/// contracts bind with no archetype cell and no tests gets
/// `no_archetype` + `no_test_bindings` rows while its test rows would
/// still render per-layer; contracts that do not bind the slug at all
/// leave both layers labeled-absent; an inactive contract annotates
/// without contributing.
#[test]
fn scenario_card_renders_absent_layers_as_labeled_elements() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    // No contract binds the slug at all.
    let contracts = dir.path().join("contracts");
    std::fs::create_dir_all(&contracts).unwrap_p();
    std::fs::write(
        contracts.join("other.toml"),
        "id = \"other-slug\"\narchetype = \"SA\"\n\n[[tests.cargo]]\nflags = \"other_test\"\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "edges",
            "--contracts",
            contracts.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("\t\tno_archetype\t\t\t") && text.contains("\t\tno_test_bindings\t\t\t"),
        "unbound contract layers render their labeled elements:\n{text}"
    );
    // A matching contract with tests but no archetype cell: the layers
    // are independent — no_archetype rides while the test rows render.
    let dir2 = tempfile::tempdir().unwrap_p();
    card_corpus(&dir2);
    let contracts2 = dir2.path().join("contracts");
    std::fs::create_dir_all(&contracts2).unwrap_p();
    std::fs::write(
        contracts2.join("tests-only.toml"),
        "id = \"renders-card\"\n\n[[tests.pytest]]\ncommand = \"pytest -k renders_card\"\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir2.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "edges",
            "--contracts",
            contracts2.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("\t\tno_archetype\t\t\t"),
        "absent archetype cell keeps its labeled element:\n{text}"
    );
    assert!(
        text.contains("\t\tscenario.test_binding\t\t\tpytest: pytest -k renders_card — contract tests-only.toml"),
        "test bindings render independently:\n{text}"
    );
    // An inactive (superseded) contract annotates without contributing.
    let dir3 = tempfile::tempdir().unwrap_p();
    card_corpus(&dir3);
    let contracts3 = dir3.path().join("contracts");
    std::fs::create_dir_all(&contracts3).unwrap_p();
    std::fs::write(
        contracts3.join("retired.toml"),
        "id = \"renders-card\"\narchetype = \"BP\"\nstatus = \"retired\"\n\n[[tests.cargo]]\nflags = \"retired_test\"\n",
    )
    .unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir3.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "edges",
            "--contracts",
            contracts3.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap_p();
    assert!(
        text.contains("\t\tscenario.contract_inactive\t\t\tretired.toml (status: retired)"),
        "an inactive contract annotates, never silently omitted:\n{text}"
    );
    assert!(
        !text.contains("scenario.archetype") && !text.contains("scenario.test_binding"),
        "an inactive contract contributes no archetype and no tests:\n{text}"
    );
}

/// A slug with no binding row at all renders the labeled `no_projection`
/// element and exits 0 — in every format, and regardless of the
/// contracts dir (the join key fires before any other input loads).
#[test]
fn scenario_card_unbound_slug_is_labeled_and_exits_zero() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    for format in ["mermaid", "dot", "edges"] {
        let out = spk()
            .args([
                "graph",
                dir.path().to_str().unwrap_p(),
                "--view",
                "scenario",
                "no-such-binding",
                "--format",
                format,
            ])
            .output()
            .unwrap_p();
        assert!(out.status.success(), "unbound slug exits 0 ({format})");
        let text = String::from_utf8(out.stdout).unwrap_p();
        assert!(
            text.contains("no_projection"),
            "labeled element, never a silent empty render ({format}):\n{text}"
        );
    }
    // Even with a nonexistent contracts dir: no binding row means the
    // card is empty before the contract join is ever attempted.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "no-such-binding",
            "--format",
            "mermaid",
            "--contracts",
            "/nonexistent/contracts",
        ])
        .output()
        .unwrap_p();
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap_p()
            .contains("no_projection"),
    );
}

/// Two runs over an unchanged corpus are byte-identical, in both the
/// mermaid and the edges render (determinism: sorted everything).
#[test]
fn scenario_card_is_byte_identical_on_rerun() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    let contracts = card_contract(&dir);
    for format in ["mermaid", "edges", "dot"] {
        let mut runs: Vec<Vec<u8>> = Vec::new();
        for _ in 0..2 {
            let out = spk()
                .args([
                    "graph",
                    dir.path().to_str().unwrap_p(),
                    "--view",
                    "scenario",
                    "renders-card",
                    "--format",
                    format,
                    "--contracts",
                    &contracts,
                ])
                .output()
                .unwrap_p();
            assert!(out.status.success());
            runs.push(out.stdout);
        }
        assert_eq!(runs[0], runs[1], "re-render is byte-identical ({format})");
    }
}

/// A slug bound by more than one row refuses (exit 2, labeled): the card
/// projects exactly one binding row — a silent first-pick would lie
/// about which claim rendered.
#[test]
fn scenario_card_refuses_an_ambiguous_slug() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    std::fs::write(
        dir.path().join("f2.md"),
        "---\nid: f2\nkind: intent\nstatement: \"THE f2 machine SHALL also claim the shared scenario.\"\n---\n\n## Model\n\n### States\n- `s1`\n- `s2`\n\n### Transitions\n\n| id | from | to | guard |\n|----|------|-----|-------|\n| t1 | s1 | s2 |  |\n\n## Requirements\n\n### Requirement: Shared binding\n\nThe card SHALL refuse ambiguity.\n\n#### Scenario: refuses the ambiguous slug\n\n- **WHEN** two files bind one slug\n- **THEN** the card refuses with a remediation hint\n\n### Scenario bindings\n\n| id | given | on | asserts | verifies |\n|----|-------|----|---------|----------|\n| renders-card | [[f2.s1]] | [[f2.t1]] |  |  |\n",
    )
    .unwrap_p();
    let contracts = card_contract(&dir);
    let out = card_mermaid(&dir, &contracts);
    assert_eq!(
        out.status.code(),
        Some(2),
        "an ambiguous slug is an invocation error"
    );
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(
        stderr.contains("ambiguous_slug") && stderr.contains("f1") && stderr.contains("f2"),
        "the refusal names the binding files:\n{stderr}"
    );
}

/// The contract join refuses out-of-scope and malformed input (hh64
/// parity): a nonexistent dir, a dir with zero contracts, and a
/// contract with no id all refuse with labeled hints — never a silent
/// absent layer.
#[test]
fn scenario_card_refuses_broken_contract_inputs() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    // Nonexistent dir.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "mermaid",
            "--contracts",
            "/nonexistent/contracts",
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap_p()
            .contains("contracts_dir"),
        "labeled out-of-scope refusal"
    );
    // Empty dir.
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "mermaid",
            "--contracts",
            empty.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(
        stderr.contains("contracts_dir") && stderr.contains("no contract files under"),
        "zero-contract dir refuses like the hh64 join:\n{stderr}"
    );
    // Malformed contract (no id).
    let contracts = dir.path().join("contracts");
    std::fs::create_dir_all(&contracts).unwrap_p();
    std::fs::write(contracts.join("bad.toml"), "description = \"x\"\n").unwrap_p();
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "renders-card",
            "--format",
            "mermaid",
            "--contracts",
            contracts.to_str().unwrap_p(),
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(
        stderr.contains("contract_invalid") && stderr.contains("carries no id"),
        "malformed contract refuses naming the file:\n{stderr}"
    );
}

/// The scenario-only flags and the slug grammar are scoped to the
/// scenario view: a slug on a non-scenario view refuses, a bare
/// `--view scenario` refuses with the correct usage, the `scenario=<slug>`
/// spelling renders the same card, an unknown view refuses, and
/// `--contracts`/`--oracle` outside the scenario view refuse (exit 2,
/// labeled — never silently ignored).
#[test]
fn scenario_card_args_are_scoped_to_the_scenario_view() {
    let dir = tempfile::tempdir().unwrap_p();
    card_corpus(&dir);
    let contracts = card_contract(&dir);
    // A slug on a non-scenario view.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "wiring",
            "unused-slug",
            "--format",
            "edges",
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(
        stderr.contains("only --view scenario names a slug"),
        "the refusal names the breach:\n{stderr}"
    );
    // --view scenario without the slug.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap_p();
    assert!(
        stderr.contains("--view scenario <slug>"),
        "the refusal carries the correct usage:\n{stderr}"
    );
    // The scenario=<slug> spelling renders the same projection (exit 0
    // even though the default contracts dir does not bind this slug —
    // absent layers render labeled).
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "scenario=renders-card",
            "--format",
            "mermaid",
        ])
        .output()
        .unwrap_p();
    assert!(
        out.status.success(),
        "scenario=<slug> renders:\n{stdout}",
        stdout = String::from_utf8_lossy(&out.stdout)
    );
    // An unknown view.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--view",
            "bogus",
            "--format",
            "edges",
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap_p()
            .contains("unknown view"),
        "unknown views refuse labeled"
    );
    // --contracts outside the scenario view.
    let out = spk()
        .args([
            "graph",
            dir.path().to_str().unwrap_p(),
            "--format",
            "edges",
            "--contracts",
            &contracts,
        ])
        .output()
        .unwrap_p();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap_p()
            .contains("belong to the scenario view"),
        "scenario-only inputs refuse outside the scenario view"
    );
}
