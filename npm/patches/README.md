# TypeScript editor feature ownership

`typescript-content-mapper-ownership.patch` adds a companion-language ownership
contract to the TypeScript extension at
`microsoft/TypeScript@715a8bf8d11b6ffac48be74167ea8caefa09e7a7`, the source of this
repository's `typescript@7.1.2` pin.

The release builder applies and tests this patch before packaging the existing
platform VSIX assets. A different source commit fails the build until the patch
is reviewed for that version. The compiler executable remains the pinned npm
artifact; this patch changes the VS Code client only.

The API advertises `contentMapperFeatureOwnership: 2`. A registered content
mapper may list fully replaced LSP methods in `languageFeatures`, for example
`["textDocument/completion", "textDocument/hover"]`. Ownership is keyed by method
and extension. Native TypeScript retains document open/change/close synchronization,
module resolution, and all unclaimed features. tt deliberately leaves native
code actions registered: compiler quick fixes do not replace organize imports
or native refactorings. The same policy handles initial
capabilities, already registered capabilities, custom hover providers, and lease
disposal. Releasing the registration restores native features. Other extensions
and ordinary TypeScript files retain their native providers.

TypeScript 7.1.2's own `registerLspMiddleware` does not replace this patch
(TASK-809). It transforms the responses of requests the native client still
sends, and "disposing removes the callback from future responses", so it
neither clears diagnostics published before tt takes a document over nor pulls
them again when tt releases it. It has no control over when diagnostics are
pulled, which the focus pull below needs.

tt claims ownership after its language client starts. Older native extensions
without this capability retain their existing behavior; they can still produce
duplicate UI features. Install the matching newly built pair of extensions to
use this contract. No global installation is modified by the build or tests.

Verification commands, after building the patched upstream extension. The
extension resolves its server from `node_modules/typescript` in its own
directory, so point these at one the release builder staged or unpacked from
its VSIX:

```sh
npm --prefix editors/vscode run compile
VSCODE_TYPESCRIPT_EXTENSION=/absolute/path/to/unpacked-vsix/extension \
  TT_EDITOR_TEST_SUITE=ownership node editors/vscode/scripts/test-editor.mjs
VSCODE_TYPESCRIPT_EXTENSION=/absolute/path/to/unpacked-vsix/extension \
  node editors/vscode/scripts/test-editor.mjs
```

The ownership suite covers a single completion/hover/diagnostic provider for tt
and ttx, wildcard-arm inference, organize-import edits, late delegation, unsaved native consumer
updates, and restoration after disposal. Direct desktop typing evidence is
recorded in [TASK-373](../../docs/tasks/TASK-373-editor-review-regressions.md).

The native client also enables diagnostic pulls when a document becomes active.
The language client's inter-file background scheduler excludes the active document;
without the corresponding focus pull, reverting and closing a dependency can
leave its newly active consumer with diagnostics from the unsaved dependency.
This uses the client's native scheduling contract, without clearing diagnostics
or introducing polling. The native-only lifecycle regression runs with:

```sh
VSCODE_TYPESCRIPT_EXTENSION=/absolute/path/to/unpacked-vsix/extension \
  TT_EDITOR_TEST_SUITE=diagnostics node editors/vscode/scripts/test-editor.mjs
```
