# CT expression design — initial algebra, Heyting verification, coalgebraic state tension

- **Date:** 2026-12-11
- **Status:** research note — design input; not adopted
- **Provenance:** catitas corpus convs `f18d9138` (Charly Vibes Specodelic Expression Design, qwen 2026-10-06), `cb13475c` (Specodelic Category Theory Design, qwen 2026-10-02); synthesis report in `ak/ryan` `archive/catitas/data/synthesized/category-theory-data-modeling.md`

## 1. MEL as an initial Σ-algebra

The Minimum Expression Language (MEL) is justified by the initial-algebra universal property, not by taste:

- signature Σ = `{Literal, Variable, BinaryOp, UnaryOp, FunctionCall, Opaque}`
- the AST of MEL is the **initial Σ-algebra**; "sealed" constructors = closed, exhaustive
- the universal property gives expression safety for free: any interpreter defined by a Σ-algebra is a unique homomorphism out of the initial algebra — no valid expression escapes interpretation, no constructor goes unhandled
- standardized/verified AST nodes (`And`, `GreaterThan`, `VariableRef`) form a strictly typed category of morphisms

## 2. Verifiers as functors into a Heyting-valued category

Verification is not Boolean:

- **Ver** category: objects are truth states over a **Heyting algebra** — `Valid / Invalid / Unknown` with lattice structure (Unknown is a real value, not failure-to-boolean)
- each checker (SMT solver, linter, DB checker) is a **functor** MEL → Ver
- payoff: checker composition stays meaningful under the algebra's operation (e.g. conjunction of checks in a Heyting algebra distinguishes "proven invalid" from "not yet proven"), which plain booleans collapse

## 3. Detected inconsistency: Moore-coalgebra model vs algebraic guards

The docs map "State with output" to a Moore machine while `guard` points to a static *invariant* constraint. A true Moore machine is a **coalgebra** for `F(X) = O × X^I` (output × (input → state)) — its transition observation is input-driven. Mixing state predicates (algebraic preconditions) with transition triggers blurs the coalgebraic structure.

**Proposed resolution:** formalize transitions as morphisms in the **Kleisli category of `Maybe`** (or `Rel`): `State × Event → Maybe State` — guards become the `Maybe` structure (total function, partial outcome), keeping the coalgebra honest while static invariants remain algebraic preconditions checked separately.

## 4. Naturality for safe rename

Safe rename is modeled as a **natural transformation** `η : I ⇒ I'` between identifier interpretations; reference integrity = the naturality squares commute. Any rename proposal that breaks a square is rejected mechanically.

## Suggested next steps

1. pick the state-machine formalization (Kleisli-`Maybe` transitions + separate algebraic invariants) and encode it in the expression/state spec;
2. make the Heyting `Ver` lattice explicit in checker interfaces (so `Unknown` propagates instead of coerces);
3. property test: every MEL expression evaluates to a unique `Ver` value under every checker functor (initiality as test oracle).
