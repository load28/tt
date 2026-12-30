# TASK-815: Regenerate the editor matrix baselines TypeScript 7.1.2 moved

- **Status**: Complete
- **Started**: 2026-12-30
- **Completed**: 2026-12-30
- **Commit**: `TASK-815: Regenerate the editor matrix baselines TypeScript 7.1.2 moved`

## Purpose

`TT_MATRIX_CASES=all cargo test --release --test editor_cases` fails on 63 of
the 1,986 generated editor cases. The sweep had not run since TASK-809 moved
to TypeScript 7.1.2, because an earlier sweep of its job always lost the
runner (TASK-814).

## Scope

- Included: the 63 baselines.
- Excluded: the cases, the engine, and what a baseline records of an external
  declaration.

## Decisions

### Decision 1: The baselines change, the engine does not

- **Context**: Each of the 63 baselines pins the definition of a `String` call
  in a pipeline or `flow` step, answered by the TypeScript twin, at
  `lib.es5.d.ts 534:5-534:27`. The sweep answers `533:5-533:27`.
- **Decision and rationale**: In the pinned package line 533 of
  `lib.es5.d.ts` is `(value?: any): string;`, the call signature of
  `StringConstructor`, and line 534 is `readonly prototype: String;`. The new
  answer is the right one for the file TypeScript 7.1.2 ships, so the
  baselines are regenerated, as TASK-802 and TASK-807 did for theirs.

## Work log

- 2026-12-30: Read the failure in the hosted run of TASK-814's branch: 63
  cases, one changed line each.
- 2026-12-30: Regenerated with `UPDATE_EXPECT=1 TT_MATRIX_CASES=all` and read
  the diff: 63 files, the same one-line change in each.

## Issues and resolutions

None.

## Regression test (fails before the fix)

Not applicable: no code changes. `every_editor_case_matches_its_baseline`
with `TT_MATRIX_CASES=all` reported `modified baseline` for the 63 cases
before the baselines were regenerated, and passes after.

## Verification

- [x] `cargo fmt --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`: 1,640 passed, 0 failed
- [x] Baseline changes reviewed and committed with the change
- [x] `TT_MATRIX_CASES=all cargo test --release --test editor_cases`

## Result

63 files under `tests/baselines/reference/editor/matrix/`.
