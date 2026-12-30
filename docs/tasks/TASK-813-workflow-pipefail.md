# TASK-813: Fail a workflow step when a command inside a pipeline fails

- **Status**: Complete
- **Started**: 2026-12-30
- **Completed**: 2026-12-30
- **Commit**: `TASK-813: Fail a workflow step when a command inside a pipeline fails`

## Purpose

The `native` job of `ci.yml` runs the extension suite as
`node --test ... | tee log` and reported success while two tests failed, on
every pull request since 2026-10-08.

## Scope

- Included: the shell every workflow runs its scripts with, the smoke test of
  the publish workflow, and the extension test whose expectation went stale
  behind the hidden failure.
- Excluded: what each gate runs. The second hidden failure is a defect of its
  own (TASK-812).

## Decisions

### Decision 1: Every workflow declares `shell: bash` as its default

- **Context**: GitHub runs a step that names no shell as `bash -e {0}` and one
  that names `bash` as `bash --noprofile --norc -eo pipefail {0}` ("Workflow
  syntax for GitHub Actions", `jobs.<job_id>.steps[*].shell`). Without
  `pipefail` a pipeline's status is that of its last command, here `tee`.
  `new-release-branch.yml`, `sync-release-branch.yml` and
  `bump-release-version.yml` already set `defaults.run.shell: bash`; the other
  five workflows did not.
- **Alternatives considered**: `set -o pipefail` or `${PIPESTATUS[0]}` in the
  one step fixes that step and leaves the next pipeline written without it to
  hide its failure.
- **Decision and rationale**: The five workflows get the same `defaults`
  block, and a contract test requires it of every workflow file. The Windows
  leg of `release build` runs in the same default; it already ran a `bash`
  step.

### Decision 2: The publish smoke test reads a file instead of a pipe

- **Context**: `ttc -p ... | grep -q 'kind: "A"'` hid a failing `ttc` for the
  same reason. Under `pipefail` it would have a new failure of its own:
  `grep -q` exits at the first match, and a writer still writing then ends
  with SIGPIPE.
- **Decision and rationale**: `ttc` writes a file and `grep` reads it, so
  each command's status is the step's.

### Decision 3: The extension test expects what TASK-795 decided

- **Context**: "a malformed tt construct does not hide an independent try type
  error" writes `try value` with `value: number`. TASK-795 Decision 2 restates
  a type error on the operand as "`try` needs a `Result`" and keeps the `Err`
  sentence for the failure exit. The test passed at 854664ad and has failed
  since f5e96252, which carries that decision.
- **Decision and rationale**: The new sentence is the accurate one for a
  number, so the expectation changes and the compiler does not.

## Work log

- 2026-12-30: Read the `native` job logs of the pull request runs since
  2026-09-30. Run 51631569245, the last one before this task, reports
  `# pass 241`, `# fail 2` and concludes `success`.
- 2026-12-30: Looked for the same pattern elsewhere: every pipeline in
  `.github/workflows` and `scripts`. `scripts/ci` reads `PIPESTATUS`, and the
  other scripts whose status depends on a pipeline set `pipefail`.
- 2026-12-30: Added the `defaults` blocks and the contract test, changed the
  smoke test and the stale expectation.

## Issues and resolutions

None.

## Regression test (fails before the fix)

- **Path**: `npm/scripts/workflow-publish-paths.test.mjs`, "every workflow
  runs its scripts with pipefail, so a pipeline reports the failure of any
  command in it"
- **Observed failure**: ``ci.yml leaves its scripts to `bash -e` ``
- **Path**: `editors/vscode/server/src/test/engine.test.ts`, "a malformed tt
  construct does not hide an independent try type error"
- **Observed failure**: `The input did not match the regular expression /does
  not fit the enclosing function's return type/`, before its expectation
  changed.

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

A failing extension test fails the `native` job, and so does any command
inside a pipeline of any workflow. Changed `ci.yml`, `soak.yml`, `pages.yml`,
`promote-nightly-latest.yml`, `release-publish.yml`, the contract test, and
the stale expectation in `engine.test.ts`.
