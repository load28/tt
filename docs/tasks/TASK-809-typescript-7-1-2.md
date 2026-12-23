# TASK-809: Move to TypeScript 7.1.2

- **Status**: Complete
- **Started**: 2026-12-23
- **Completed**: 2026-12-23
- **Commit**: `TASK-809: Move to TypeScript 7.1.2`

## Purpose

tt is pinned to the nightly `7.1.0-dev.20260826.1`. TypeScript 7.1.2 is the
first stable release of the 7.1 line, and its API, its language server, and
its grammar differ from the nightly's. Move the compiler, the tests, the
published instructions, and the packaged VS Code extension to it.

## Scope

- Included: `src/typescript/host.mjs` and every other caller of the
  TypeScript API; the minimum version ttc accepts; the language service's
  workspace folders; tt module completion; two statement-boundary faults and
  the two new type-level forms in the lexer; the vendored parser; the
  TypeScript test corpus and its oracle; the ownership patch and the VSIX
  builder; pins, install instructions, and baselines.
- Excluded: new content-mapper features of 7.1.2 (`dynamicConfig`,
  `outputExtensions`), `typeof this.#a` in the self-check (TASK-641, listed
  in `tests/passthrough-triaged.txt`), and publishing.

## Decisions

### Decision 1: The host answers through `serverFS`

- **Context**: 7.1.2 requires every file system callback to answer, with
  `useOS` where the disk decides and `undefined` where the file is absent;
  the nightly read `undefined` as the disk and `null` as absent. It also
  asks for `stat`, `writeFile`, and `removeFile`. `updateSnapshot`,
  `getProject`, and `project.emitter` are gone.
- **Alternatives considered**: A `stat` that defers to the disk would report
  the served `.tt.ts` modules as absent while `fileExists` reports them as
  present. Supporting both API shapes would keep an untested path for a
  prerelease nobody is told to install.
- **Decision and rationale**: The layered file system returns the sentinels
  `typescript/fs` exports. `stat` is `serverFS.fakeStat`, which derives the
  answer from the same layered `directoryExists` and `fileExists`, so one
  view serves every question. Snapshots come from `api.createSnapshot` and
  `snapshot.update` with `ensurePrograms: true`: without it a snapshot holds
  no program until something asks, and 19 of the native tests fail.

### Decision 2: ttc requires 7.1.2 or later

- **Context**: The minimum was the 7.1 line by major and minor number, which
  admits the nightlies, the beta, and the release candidate.
- **Decision and rationale**: Those builds carry the API of Decision 1 in
  earlier, incompatible forms. The check compares by Semantic Versioning 2.0.0
  §11, so a prerelease of 7.1.2 is older than 7.1.2 and `7.2.0-dev` is newer.

### Decision 3: The language service opens a folder only for its own mapper

- **Context**: The 7.1.2 language server loads a configured mapper package
  only from inside an `initialize` workspace folder, and reports TS18124 for
  one outside. A mapper it does load claims its extensions even where
  external code may not run.
- **Alternatives considered**: Always opening the project root broke two
  arrangements that worked on the nightly: tt installed above the project,
  and a project whose configured mapper is another package's.
- **Decision and rationale**: When tt's mapper serves the sources, the
  service opens the project root and, if it is elsewhere, the directory whose
  `node_modules` holds the mapper. When the service serves lowered modules it
  opens no folder, so no foreign mapper is loaded.

### Decision 4: tt's module entry replaces TypeScript's for the same file

- **Context**: 7.1.2 lists the served `shapes.tt.ts` as `shapes.tt` with the
  detail `shapes.tt.ts`, or as `shapes.tt.js` under `nodenext`. Matching by
  label kept the first and missed the second.
- **Decision and rationale**: `list_tt_modules` asks the session's own module
  resolution whether an entry's specifier names a tt module, and lists that
  module once, by the name tt imports it.

### Decision 5: The oracle checks each unit as its own program

- **Context**: The full pass-through sweep put about 4,000 units in one
  `tsc -p` program. On 7.1.2 one batch needed more than 14 GB. A reduction of
  the batch (3,893 files to 2) ended at `sharedInterfaceBaseTypes.ts`, a new
  case with 40 levels of diamond inheritance, and an unrelated case that
  declares interfaces of the same names. As global scripts of one program
  their declarations merge, and the call signature of one multiplies through
  the 2^40 paths of the other.
- **Alternatives considered**: `moduleDetection: force` would stop the merge
  but parse every script as a module. Smaller batches would only make a
  collision less likely.
- **Decision and rationale**: The checking pass gives every unit its own
  `tsconfig` and runs them in one `tsc --build`. That is how TypeScript runs
  the case, so one unit can no longer change another's verdict. The batch that
  ran out of memory takes 9 seconds and 0.9 GB.

### Decision 6: The parser reads the two forms 7.1.2 adds

- **Context**: Eighteen units of the 7.1.2 cases are valid TypeScript that the
  self-check rejected: `declare module "*.css" with { type: "css" } {}` and a
  namespace named by a type operator (`keyof.Option`). `import source` needs
  no change; the parser already reads its valid forms.
- **Alternatives considered**: Listing them would record a break of the first
  contract. Skipping the attributes without a node would hide their types from
  every visitor.
- **Decision and rationale**: The vendored parser follows
  `parseAmbientExternalModuleDeclaration` and `parseTypeOperatorOrHigher`,
  with a `TsModuleDecl::attributes` field that every visitor visits. tt's own
  statement machine reads the same forms.

### Decision 7: Seven rejected units are not valid TypeScript

- **Context**: The self-check also rejects `import source * as a` and its
  relatives (TS18111, TS18112), `import.a()` (TS18061), a private name in a
  destructuring pattern (TS18064), and JSDoc types (TS17019).
- **Decision and rationale**: TypeScript parses these and its checker rejects
  them, which is what `tests/passthrough-accepted.txt` lists for `import defer`
  already. The compiler reports the error earlier; it accepts nothing less.

### Decision 8: The ownership patch and the packaged extension stay

- **Context**: TASK-258 meant to retire the packaged extension once a stable
  7.1 served content mappers. The 7.1.2 extension also has a public
  `registerLspMiddleware`.
- **Alternatives considered**: Middleware transforms the responses of requests
  the native client still sends, and disposing it "removes the callback from
  future responses". It cannot clear native diagnostics published before tt
  takes a document over, pull them again when tt releases it, or pull on focus,
  and the ownership and diagnostics suites test all three.
- **Decision and rationale**: The patch is ported to the 7.1.2 source
  (`715a8bf8`). The builder follows upstream's new layout: the extension
  resolves its server from `node_modules/typescript` and the platform package
  beside it, not from its own `lib/`, so a VSIX in the old layout could not
  start. It uses the `vsce` of upstream's lock file and checks that the
  executable is in the archive.

### Decision 9: A release pin takes its extension version from its commit date

- **Context**: The extension version was the nightly's date. 7.1.2 has none.
- **Decision and rationale**: `0.YYYYMMDD.0` from the UTC date of the source
  commit is reproducible from the pin and stays above the VSIX built from any
  earlier nightly (`0.20260826.1` before, `0.20261217.0` now).

### Decision 10: The pin stays an exact version

- **Context**: TASK-256 planned to move the published instructions to
  `typescript@7` when 7.1 was released.
- **Decision and rationale**: A range resolves to whatever was published last,
  and an install that already holds 7.0 satisfies it although ttc refuses 7.0.
  The instructions name 7.1.2, the version the repository tests.

### Decision 11: A whole program is checked in program order

- **Context**: Asked for a whole program's semantic diagnostics without
  naming files, the API queues every file on its one diagnostics checker
  concurrently, so the order changes from run to run. Some of TypeScript's
  answers depend on that order (Issue 3). `ttc --check-types` and the
  server's typed check both asked that way.
- **Alternatives considered**: Listing the two affected cases cannot work,
  because the answer changes between runs.
- **Decision and rationale**: The host passes `getSourceFileNames()`, which
  the API answers one file at a time in that order. The result is what
  `tsc --singleThreaded` prints. The diagnostics checker is a single one
  either way, so no parallel work is lost.

## Work log

- 2026-12-23: Compared the two source commits, `5739027c` and `715a8bf8`, for
  the API, the language server, the parser, and the extension.
- 2026-12-23: Ported the host, the service, and the tests' API callers;
  built the previous `main` with the nightly beside this branch to tell a
  changed expectation from a regression.
- 2026-12-23: Read all 31 changed baselines. 23 editor baselines change only
  the number of global completions (+15, or +42 with the full library). The
  others are TypeScript's own: private names are semantic tokens now (0 to 19
  in one file), `length` as an assignment target shows `Array<T>`, long
  hovers are shortened, an import attribute has its literal type, and an
  uninstalled mapper is TS18075. The hover and token changes were reproduced
  on plain TypeScript with both versions of `tsc --lsp`.
- 2026-12-23: Regenerated `website/src/highlighted-sections.json` with
  `bun run highlight`.

## Issues and resolutions

### Issue 1: A template literal type lost its statement boundary

- **Symptom**: `` `${infer N extends number}` `` in a type was read as an
  expression, and an `infer` constraint on the next line ended the statement.
- **Cause**: An interpolation always started in expression mode, and only a
  constraint on the same line continued an `infer` type parameter.
- **Resolution**: The machine records whether an interpolation starts in a
  type, and `infer`'s `extends` continues across a line terminator, as
  TypeScript's `tryParseConstraintOfInferType` does.

### Issue 2: The pull request does not build the packaged extension

- **Symptom**: `release-ts-preview` runs only on `main`, so the pull request
  does not exercise `build-ts-preview-vsix.mjs`.
- **Cause**: The release jobs are limited to the branches that release.
- **Resolution**: The script ran to its end on linux-x64 on 2026-12-23,
  with upstream's lock file, its build, and its tests, and packaged
  `0.20261217.0` for all five platforms.
  - Each archive passes `unzip -t`, targets its platform, and holds one
    executable of that platform's format with its execute bit set.
  - The linux-x64 archive was unpacked and its bundle activated against a
    stub of the `vscode` module. It found the executable inside the archive,
    started `tsc --lsp --stdio`, completed the handshake, and returned an API
    with `contentMapperFeatureOwnership`. The other platforms' executables
    cannot run on this machine, and VS Code itself was not started.
  - 111 of the lock file's 379 packages resolve to Microsoft's public mirror
    of npm, which this machine's network blocks. They were fetched from
    registry.npmjs.org, and `npm ci` checked each against the lock file's
    integrity hash. The script itself is unchanged, so `main` needs access to
    that mirror.

### Issue 3: The same program got different type errors from run to run

- **Symptom**: The full typed-parity sweep found two cases whose answers
  changed between runs. `compiler/largeControlFlowGraph.ts` gave TS2563
  alone, or with three TS2430 in the library files;
  `compiler/nestedGenericArrayAssignabilityAfterErrors.ts` gave two or four
  TS2322.
- **Cause**: Decision 11. The nightly's API does the same. `tsc` itself
  answers the second case by the number of checkers: four errors with
  `--checkers 1`, two with the default.
- **Resolution**: Decision 11. The oracle asks in the same order, and its
  comparison with `tsc -p` passes `--singleThreaded`.

### Issue 4: Two new cases differ by TypeScript's own rules

- **Symptom**: `compiler/enumAssignmentCompat6.ts` and
  `conformance/node/allowJs/nodeModulesAllowJsImportHelpersCollisions2.ts`.
- **Cause**: The first message names the module after its file. The second is
  TS18125, new in 7.1.2; `tsc --runExternalCode` reports it for the same
  layout.
- **Resolution**: Both are listed as by-design. `content-mapper.md` records
  TS18125 and what resolves it.

### Issue 5: One fourslash answer varies on plain TypeScript

- **Symptom**: `signatureHelpInFunctionCallOnFunctionDeclarationInMultipleFiles`
  lists its two overloads in either order.
- **Cause**: `tsc --lsp` was asked directly, without tt, about three unsaved
  `.ts` files opened in the same order each time: 36 of 160 runs of 7.1.2
  and 30 of 160 runs of the nightly gave the second order. tt serves its
  modules as unsaved files.
- **Resolution**: Listed as `varies`, a class for answers that plain
  TypeScript does not repeat. Four listed completions now agree with
  TypeScript, and their lines are removed.

## Regression test (fails before the fix)

- **Path**: `tests/native/editor_service.rs::a_module_specifier_lists_a_tt_module_once_under_every_module_resolution`
- **Observed failure**: `left: Some("shapes.tt.ts")`, `right: Some("shapes.tt")`
- **Path**: `tests/native/cases_04.rs::a_mapper_installed_above_the_project_serves_its_modules`
- **Observed failure**: go to definition answers `c.ts` itself, because the
  mapper outside the open folder is not loaded.
- **Path**: `tests/native/cases_04.rs::another_content_mapper_beside_tts_changes_no_answer_where_extension_probing_resolves`
- **Observed failure**: `File '<dir>/src/a.tt' is not a module.` (2306) in
  place of the type error 2322.
- **Path**: `src/lexer/facts/tests.rs::the_machine_reads_known_shapes_as_swc_does`
- **Observed failure**: `statement machine only: 32..33 "N"` for the template
  literal type, and `statement machine only: 23..43 "with { type: 'css' }"`
  for the module attributes.
- **Path**: `tests/passthrough.rs::typescript_7_1_module_attributes_namespace_types_and_source_imports`
- **Observed failure**: `generated TypeScript failed to parse: Expected ';', got 'with'`
- **Path**: `tests/native.rs::whole_program_diagnostics_do_not_depend_on_which_file_is_checked_first`
- **Observed failure**: `left: ["ts2430", "ts2430", "ts2430", "ts2563"]`,
  `right: ["ts2563"]`

## Verification

- [x] `cargo fmt --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`
- [x] Baseline changes reviewed and committed with the change

## Result

tt runs on TypeScript 7.1.2. Against that version's own cases, all measured
on 2026-12-23:

- Pass-through: 13,213 cases, and the 53 that differ are listed.
- Typed parity: 9,931 of the 13,213 cases compared; the 10 that differ are
  listed as by-design.
- Editor parity: 5,884 questions in 1,846 fourslash tests; the 45 that
  differ are listed.

The packaged extension builds for all five platforms, and the linux-x64 one
starts its server (Issue 2). Two extension server tests fail as they do on
`main` before this change: "a malformed tt construct does not hide an
independent try type error" and "pattern completion handles delimiter
triggers and incomplete prefixes".
