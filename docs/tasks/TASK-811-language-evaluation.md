# TASK-811: Record an evaluation of the architecture and of real development use

- **Status**: Complete
- **Started**: 2026-12-25
- **Completed**: 2026-12-25
- **Commit**: `TASK-811: Record an evaluation of the architecture and of real development use`

## Purpose

An evaluation of tt was made from its source code and from running it, not
from what its documents say. Keep the result in the repository, with
reproductions, so that later tasks can start from it.

## Scope

- Included: `docs/design/language-evaluation.md`, this record, and the index.
- Excluded: any fix. The compiler, the packages, the tests, and the existing
  documents do not change. The defects the evaluation lists have no tasks yet.

## Decisions

### Decision 1: One file in `docs/design/`

- **Context**: The evaluation covers the architecture, the language, speed, and
  tools, and it is not a task's work log.
- **Alternatives considered**: `docs/tasks/evidence/` holds data that belongs
  to one task. A new folder for one document adds a place to look.
- **Decision and rationale**: `docs/design/` already holds audits and analyses
  (`refactoring-final-audit.md`, `rust-parity-analysis.md`). The first lines
  give the date, the commit, and the environment, and say that it is not a
  design contract, so that it is not read as current guidance later.

### Decision 2: Put the reproductions in the text

- **Context**: The evaluation used a program of about 550 lines and copies of
  it, which are not in the repository.
- **Alternatives considered**: Committing the program adds files that nothing
  tests or maintains.
- **Decision and rationale**: Each defect has a minimal file in the document,
  and the speed and editor findings have a generator script. The times measured
  with the larger program stay, labeled as such.

## Work log

- 2026-12-25: Wrote the document at commit `c2a48373` and checked each cited
  path and line there.
- 2026-12-25: Extracted every code block that names a file from the document
  into an empty project and ran both checks on them. The outputs matched the
  text.
- 2026-12-25: Recomputed the numbers that come from counting: source lines,
  function lengths, the module cycle, and the comparison with ts-pattern.

## Issues and resolutions

### Issue 1: Two statements of the draft were wrong

- **Symptom**: The draft said that tt was about 12% shorter than ts-pattern,
  and gave `codegen` and `verify` as modules that use each other.
- **Cause**: The tt side of the count included an interface that the other side
  did not have. The use of `verify` in `codegen` was in a documentation
  comment.
- **Resolution**: The count without that interface is 22%. The document names
  two pairs whose uses are in code. The cycle of 15 modules was computed
  without comments and tests and did not change.

### Issue 2: The first explanation of the hover timeout was incomplete

- **Symptom**: The draft put the timeout down to the start of the TypeScript
  server. A generated project of 550 small files also timed out, although its
  whole check takes 5 to 6 seconds.
- **Cause**: The content mapper process was busy for 6 of 7 seconds. It parses
  the complete `projections.json` for every file it is asked about
  (`read_projection`).
- **Resolution**: The document gives this cause and the times for 50, 150, 300,
  400, and 550 files.

## Regression test (fails before the fix)

Not applicable: this task adds a document and changes no behavior.

## Verification

- [x] `node scripts/check-task-index`
- [x] `./scripts/ci`: agents, rust (fmt, clippy, `cargo test`), npm, website,
  and native pass.
- [ ] `./scripts/ci extension`: 241 of 243 tests pass. The two failures are on
  `main` already (TASK-809, TASK-810).

## Result

Added `docs/design/language-evaluation.md`, this record, and the index row.
