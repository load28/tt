# TASK-814: Let every exhaustive sweep of `Soak` finish

- **Status**: Complete
- **Started**: 2026-12-30
- **Completed**: 2026-12-30
- **Commit**: `TASK-814: Let every exhaustive sweep of Soak finish`

## Purpose

The nightly `exhaustive` job has not passed once since 2026-10-02. Since
2026-10-15 it ends 9 to 17 minutes into its second sweep with "The runner has
received a shutdown signal" and exit code 143, and the three sweeps after it
have never run.

## Scope

- Included: which samples `TT_INCREMENTAL=all` runs, the shape of the
  `exhaustive` job, and the expectations a sweep that never ran had left stale
  (TASK-815).
- Excluded: the memory TypeScript's parser takes on the listed unit; the other
  jobs of `Soak`.

## Decisions

### Decision 1: A sweep leaves out the units either outcome is accepted for

- **Context**: `verifyPreflightsUnbalancedDelimitersBeforeSwc.tt` is 134 bytes
  of nested, unclosed `K<[({[(`. TypeScript 7.1.2's `tsc -p` takes 10.5 s and
  4.0 GB on it. One sample of `tests/incremental.rs` drives two TypeScript
  processes through its edits, and each of the unit's three samples passed 13
  GB alone (the check process at 9.0 GB, the service at 4.1 GB). The samples
  are neighbours in the corpus, so the four workers take them together, on a
  runner with 16 GB. TASK-804 had measured the unit (Issue 3) and listed it
  `unstable`, which accepts any outcome, but the sweep still ran it.
- **Alternatives considered**:
  - A larger runner, or fewer workers: one sample alone does not leave the
    operating system the memory it needs, and every other sample would pay.
  - A memory limit per process: the process dies, the difference is accepted
    as `unstable`, and the run has learned nothing.
  - Removing the case: it pins ttc's own delimiter check, which is cheap.
- **Decision and rationale**: No outcome of an `unstable` unit can fail the
  run, so running it decides nothing. A sweep leaves those units out, says how
  many samples that is, and still fails on a line that names no unit of the
  corpus. `TT_INCREMENTAL_ONLY` runs them on request. `stable` units run as
  before.

### Decision 2: Each sweep is a job of its own

- **Context**: The five sweeps were steps of one job, so the first that failed
  hid the others, and all five shared one 120-minute limit. The editor matrix
  sweep had a failure nobody could see (TASK-815).
- **Alternatives considered**: `if: ${{ !cancelled() }}` on every step runs
  the later sweeps after a failed one, but not after the runner is lost, and
  keeps the shared limit.
- **Decision and rationale**: A matrix with `fail-fast: false` gives each
  sweep its own runner, limit, and verdict ("Workflow syntax for GitHub
  Actions", `jobs.<job_id>.strategy.fail-fast`). The sweeps and their
  settings are unchanged. The repository is public, so standard runners are
  not billed.

## Work log

- 2026-12-30: Read the `exhaustive` jobs since 2026-09-30. Through 2026-10-08
  the first sweep hit the 120-minute limit; through 2026-10-14 it failed on
  the crashes TASK-800 fixed; from 2026-10-15 the second sweep lost its
  runner every night.
- 2026-12-30: Ran the unit's three samples one at a time on a machine of the
  runner's size (4 CPUs, 15 GB) under a watcher that stops the process tree
  at 13 GB: each reached it, after 28, 64 and 33 seconds.
- 2026-12-30: Ran `TT_INCREMENTAL=all` without the unit on the same machine:
  past the point where the runner is lost, the tree stayed under 1 GB.
- 2026-12-30: Ran the five jobs on GitHub from this branch with a temporary
  `push` trigger.

## Issues and resolutions

### Issue 1: The editor matrix sweep failed once it ran

- **Symptom**: 63 of 1,986 generated editor cases reported `modified
  baseline`.
- **Cause**: TypeScript 7.1.2 ships `lib.es5.d.ts` one line shorter above
  `StringConstructor`; the sweep had not run since that upgrade.
- **Resolution**: TASK-815.

## Regression test (fails before the fix)

- **Path**: `tests/incremental.rs`,
  `a_sweep_leaves_out_the_units_either_outcome_is_accepted_for`
- **Observed failure**: `assertion left == right failed`: `left: {}`, `right:` the
  six `unstable` units, with the selection as it was before
- **Path**: `npm/scripts/workflow-publish-paths.test.mjs`, "each exhaustive
  sweep runs in a job of its own, so one that fails leaves the others
  running"
- **Observed failure**: `The input did not match the regular expression /^
  fail-fast: false$/m`

## Verification

- [x] `cargo fmt --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`: 1,640 passed, 0 failed
- [x] Baseline changes reviewed and committed with the change
- [x] The five sweeps on GitHub's `ubuntu-latest`, run 52743030811 of this
  branch: every deletion and prefix 21 min, every edit sequence 51 min
  (12,231 samples, 18 left out), every TypeScript test case 3 min, every
  matrix and diagnostics case 26 min, all passed; every editor matrix case 18
  min, failed on the baselines TASK-815 regenerates
- [x] `./scripts/ci --skip npm`: every stage passed but `extension`, which
  failed for the two tests TASK-812 and TASK-813 fix; with those merged it
  passes

## Result

Every sweep runs to its end and reports its own result. Changed
`tests/incremental.rs`, `tests/incremental-differences.txt` (its header),
`.github/workflows/soak.yml`, the workflow contract test, `CONTRIBUTING.md`,
and the head of TASK-804.
