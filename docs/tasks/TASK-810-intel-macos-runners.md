# TASK-810: Build the macOS release binaries on Intel runners

- **Status**: Complete
- **Started**: 2026-12-24
- **Completed**: 2026-12-24
- **Commit**: `TASK-810: Build the macOS release binaries on Intel runners`

## Purpose

`release build (darwin-x64)` and `release build (darwin-arm64)` both run on
`macos-latest`, an arm64 runner. GitHub cancelled at least one of them for
lack of arm64 capacity in every main CI run since TASK-809 merged, so no
Nightly carries TypeScript 7.1.2 yet.

## Scope

- Included: the runner label of the two `darwin` entries in `ci.yml`'s
  `release-build` matrix, and a contract test that pins it.
- Excluded: the build targets and steps, the other platforms, the publish
  workflow, and a check that runs the arm64 binary (no workflow has one).

## Decisions

### Decision 1: Move both macOS entries, not only `darwin-x64`

- **Context**: The runs on `888f2b3a` lost, in order, `darwin-arm64`
  (51252606589), `darwin-x64` (51297652237), `darwin-x64` (51558142784
  attempt 1), and both (51558142784 attempt 2). Each cancelled job carries
  "The job was not acquired by Runner of type hosted even after multiple
  attempts" and "Due to capacity constraints, jobs targeting macOS arm64
  runners may experience longer queue times."
- **Alternatives considered**: Moving only `darwin-x64` leaves
  `darwin-arm64` waiting for the same runners. Retrying a cancelled job
  waits for the same runners as well.
- **Decision and rationale**: Both entries move. The job only runs
  `cargo build`; it never executes the binary, and `darwin-x64` was already
  a cross build on an arm64 host. The rustc book's `*-apple-darwin` page
  says cross-compilation of these targets is supported and needs only the
  macOS SDK, which the runner image has.

### Decision 2: `macos-26-intel`, not `macos-15-intel`

- **Context**: GitHub's runner reference lists both as standard Intel
  runners, free and unlimited for public repositories.
- **Alternatives considered**: `macos-15-intel` is retired on 2027-11-29
  and is in deprecation from 2027-08-02 (actions/runner-images#15456). It
  also carries an older default Xcode. The `-large` labels are paid larger
  runners.
- **Decision and rationale**: `macos-26-intel` is generally available
  (actions/runner-images#13739) and has no announced retirement date. It is
  the Intel counterpart of today's `macos-latest`: both images are macOS
  26.7.3 with Xcode 26.6 and SDK 26.5, so the SDK does not change.
- **Remaining limit**: actions/runner-images#13045 said in September 2025
  that Actions would stop supporting x86_64 macOS after August 2027. The
  later macOS 26 Intel image has no date of its own, so the label needs
  another look when GitHub announces one.

## Work log

- 2026-12-24: Read the job annotations of the four runs above, the runner
  reference in `github/docs`, the image READMEs, and the announcements in
  `actions/runner-images`.
- 2026-12-24: Confirmed that `release-publish.yml` reacts only to the
  workflow named `CI`. Pushed a temporary workflow with another name, no
  secrets, and read-only permissions to `claude/intel-macos-build-check`;
  it ran the same build steps for both targets on `macos-26-intel`
  (run 51594818904). The workflow was never on this task's branch.
- 2026-12-24: Compared the two binaries with the ones published in
  `1.0.0-dev.20261222.629`.
- 2026-12-24: Added the contract test, watched it fail, and changed the two
  labels.

## Issues and resolutions

### Issue 1: A local editor case failed until `npm ci`

- **Symptom**: `every_editor_case_matches_its_baseline` reported
  `recoveryTryOperandBeforeStatement.baseline` as out of date: the
  TypeScript twin resolved `@tt/std`, which the baseline says it cannot.
- **Cause**: The clone had `node_modules/@tt/std` left from an earlier local
  run. The twin's project sits below the repository, so TypeScript found the
  package there. A fresh install has no such directory.
- **Resolution**: `npm ci` rebuilt `node_modules`, and the case passed with
  no change to the baseline or the code.

## Regression test (fails before the fix)

- **Path**: `npm/scripts/workflow-publish-paths.test.mjs`, "both macOS
  release binaries build on the standard Intel runner"
- **Observed failure**: `Expected values to be strictly deep-equal`, with
  `'macos-latest'` where `'macos-26-intel'` is expected, for both entries.

## Verification

Run 51594818904 on `macos-26-intel`; both jobs got a runner within ten
seconds and finished in about ten minutes, without a cargo cache.

| | darwin-x64 | darwin-arm64 |
|---|---|---|
| Architecture | x86_64 | arm64 |
| Minimum macOS, published | 10.12 | 11.0 |
| Minimum macOS, this build | 10.12 | 11.0 |
| SDK, published and this build | 26.5 | 26.5 |
| Linked libraries | same two system libraries | same two system libraries |
| Code signature | none, as published | ad hoc from the linker, as published; `codesign --verify` passes |

- [x] The x64 binary runs there: `--version` and the publish workflow's
  smoke test pass.
- [ ] The arm64 binary was not run: an Intel host cannot execute it.
- [x] `node --test npm/scripts/workflow-publish-paths.test.mjs`
- [x] `node scripts/check-task-index`
- [x] `./scripts/ci`: agents, rust (fmt, clippy, `cargo test`), npm,
  website, and native pass.
- [ ] `./scripts/ci extension`: 241 of 243 tests pass. The two failures,
  "a malformed tt construct does not hide an independent try type error"
  and "pattern completion handles delimiter triggers and incomplete
  prefixes", are on `main` already (TASK-809).

## Result

Changed two labels in `.github/workflows/ci.yml`, one contract test in
`npm/scripts/workflow-publish-paths.test.mjs`, and the task index. The
release build itself first runs with these labels on `main`, because pull
request CI skips it (TASK-808).
