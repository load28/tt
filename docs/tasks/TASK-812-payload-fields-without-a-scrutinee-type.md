# TASK-812: Keep a payload's declared fields when the scrutinee has no type

- **Status**: Complete
- **Started**: 2026-12-30
- **Completed**: 2026-12-30
- **Commit**: `TASK-812: Keep a payload's declared fields when the scrutinee has no type`

## Purpose

In `match (user) { Admin(name, |) => name }` with `user` not declared yet, or
typed `any`, the editor offers no payload field, although `Admin` is declared
as `Admin(name: string, level: number)`. The extension test "pattern
completion handles delimiter triggers and incomplete prefixes" has failed for
this since 492d0fd8 (TASK-796, pull request 142).

## Scope

- Included: payload field completion in an arm, a nested pattern, and an
  `if let` when TypeScript lists no property.
- Excluded: the fields TypeScript does list, tag completion,
  go-to-definition, and which nested tags are asked of the checker.

## Decisions

### Decision 1: An empty property list is an answer only when the checker disowns the tag

- **Context**: TASK-796 Decision 5 offers exactly the fields TypeScript lists
  at the field probe, so a hand-written union that shares a tag with a
  visible variant gets its own fields. TypeScript's completion of an object
  binding pattern lists the properties of the pattern's type. That list is
  empty for two different types: `never`, when the scrutinee's union has no
  case with the tag, and `any` (the type of an undeclared name). The engine
  read both as "this payload has no field".
- **Alternatives considered**:
  - Falling back to the declared fields on every empty list brings back what
    TASK-796 removed: `match (hand) { Admin(|) }` over a union without an
    `Admin` would offer the fields of the unrelated variant.
  - Asking the checker for the scrutinee's type through a new query kind adds
    a protocol question for a fact the engine can already ask.
- **Decision and rationale**: The question is whether the checker knows the
  scrutinee's cases and the tag's declaration is not theirs, which
  go-to-definition already asks (`arm_tag_unowned`). An empty list stands
  when the checker's tags disown the tag; otherwise the declared fields stay.
  A nested pattern's tag is asked at the payload it tests
  (`nested_candidates`), so `Full(user: Admin(|))` follows the same rule. The
  extra question is asked only when the list is empty.

## Work log

- 2026-12-30: Reproduced on ca93cc40 with the extension suite against
  `target/debug/ttc`.
- 2026-12-30: Read the `native` job logs of the pull request runs since
  2026-09-30: the test passes at f5e96252 and fails from 492d0fd8 on, in jobs
  that concluded `success` (TASK-813).
- 2026-12-30: `src/engine/completions.rs` carries the tag's span to the field
  question; `src/engine/language/project/completion.rs` asks
  `payload_tag_unowned` on an empty list. Updated
  `docs/design/lsp-architecture.md` and the head of TASK-796.

## Issues and resolutions

None.

## Regression test (fails before the fix)

- **Path**: `tests/cases/editor/payloadFieldsOfAnUntypedScrutinee.tt`
- **Observed failure**: `every_editor_case_matches_its_baseline`: the
  baseline's `level (field) "level: number"` and
  `editor completion: 1 item(s)` were missing at `/*undeclared*/`, and the
  fields were missing at `/*prefix*/`, `/*any*/`, `/*nested*/`,
  `/*statement*/` and `/*bound*/` too. `/*foreign*/`, `/*foreignNested*/`
  and `/*covered*/` answered the same before and after.
- **Path**: `editors/vscode/server/src/test/server.test.ts`, "pattern
  completion handles delimiter triggers and incomplete prefixes"
- **Observed failure**: `const r = match (user) { Admin(name,#) => name };: []`

## Verification

- [x] `cargo fmt --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`
- [x] Baseline changes reviewed and committed with the change
- [x] `./scripts/ci --skip npm`: `agents`, `rust`, `website`, `native` and
  `extension` passed; the extension suite reports 243 passed, 0 failed, 0
  skipped
- [x] `npm` stage by hand: the npm tooling, `integrations/unplugin` and
  `tools/deliberation-bot` suites passed
- [ ] `packages/create-tt` end-to-end test: left to the hosted `check` job,
  because it installs a generated project's unlocked dependencies

## Result

An undeclared or `any` scrutinee keeps the payload fields of the tag's
declaration, and a tag the scrutinee's union does not have still offers none.
Changed `src/engine/completions.rs`,
`src/engine/language/project/completion.rs`,
`docs/design/lsp-architecture.md`, and the head of TASK-796; added the editor
case and its baseline.
