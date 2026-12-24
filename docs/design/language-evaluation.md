# Evaluation of the architecture and of tt in real development

- **Status**: A dated evaluation, not a design contract. It describes one
  commit; later changes are not reflected here.
- **Evaluated**: 2026-12-25 (Asia/Seoul), commit
  `c2a48373a8d435e8435ae3555d24deaf5f25e7d8`. Every path and line number below
  refers to that commit.
- **Environment**: a Linux x64 container with 4 cores, Node.js 22.24.0, Rust
  1.98.0, `typescript@7.1.2`, Vite 8.4.6, Vitest 5.1.2, and a `ttc` built with
  `cargo build --release --locked`. The npm packages
  (`@openload28/tt-lang`, `@openload28/unplugin-tt`) were the
  `20261222.629` Nightly, with `TTC_BINARY` pointing at that build.
- **Evidence**: source code, commands that were run, and the documentation of
  other projects. What this repository's own documents say about tt was not
  used as evidence.
- **Task**: [TASK-811](../tasks/TASK-811-language-evaluation.md)

Each finding is marked **[Confirmed]** (observed in the code or in output),
**[Inferred]** (reasoned from confirmed facts), or **[Not checked]**.

## Conclusion

The syntax and the emitted code are well made. But the central promise, that
the compiler catches the case you forgot, breaks in the recommended setup, and
`try` gives a silently wrong result when `await` is missing. It is too early
to rely on tt for production work. It is good enough for a personal project or
for trying it in a few files.

## 1. Fix first

To reproduce, make a project with this `tsconfig.json`, install
`typescript@7.1.2` and `@openload28/tt-lang@next`, set `TTC_BINARY` to the
`ttc` under test, and put that `ttc` on `PATH`. "The recommended check" is what
`create-tt` writes as the `check` script.

```json
{
  "compilerOptions": {
    "target": "ES2022", "module": "Preserve", "moduleResolution": "Bundler",
    "strict": true, "noEmit": true, "skipLibCheck": true, "types": [],
    "allowImportingTsExtensions": true
  },
  "include": ["src"],
  "contentMappers": [{ "package": "@openload28/tt-lang", "extensions": [".tt", ".ttx"] }]
}
```

```sh
npx tsc -p tsconfig.json --runExternalCode   # the recommended check
ttc --check-types src                        # ttc's own typed check
```

### 1.1 The recommended check misses forgotten cases [Confirmed]

```tt
// src/literal.tt
type Dir = "north" | "south" | "east";
export const a = (d: Dir): number => match (d) { "north" => 1, "south" => 2 };
```

| Check | `"east"` is missing |
|---|---|
| `tsc --runExternalCode` | accepted, exit code 0 |
| `ttc --check-types`, and `typedCheck` of `ttc --server`, which the editor uses | error |
| The same logic as a TypeScript `switch`, checked by `tsc` | error TS2366 |

Five shapes are missed. The other four:

```tt
// src/ts-union.tt: a union TypeScript code declares ("Clear" is missing)
type Ev = { kind: "Add"; n: number } | { kind: "Del"; id: string } | { kind: "Clear" };
export const b = (e: Ev): number => match (e) { Add(n) => n, Del => 0 };
```

```tt
// src/inner.tt
export variant Inner { X(n: number), Y, Z }
```

```tt
// src/outer.tt
import type { Inner } from "./inner.tt";
export variant Outer { Wrap(inner: Inner), Nothing }
```

```tt
// src/nested.tt: a nested variant declared two files away (Wrap(Z) is missing)
import type { Outer } from "./outer.tt";
export const c = (o: Outer): number =>
  match (o) { Wrap(inner: X(n)) => n, Wrap(inner: Y()) => 0, Nothing => 0 };
```

```ts
// src/barrel.ts
export * from "./inner.tt";
```

```tt
// src/via-barrel.tt: a variant that arrives through a re-export (Z is missing)
import type { Inner } from "./barrel.ts";
export const e = (i: Inner): number => match (i) { X(n) => n, Y => 0 };
```

```ts
// src/make.ts
import { Inner } from "./inner.tt";
export const makeInner = (): Inner => Inner.Z;
```

```tt
// src/inferred.tt: a variant known only from an inferred type (Z is missing)
import { makeInner } from "./make.ts";
export const f = (): number => match (makeInner()) { X(n) => n, Y => 0 };
```

The recommended check does catch a missing case of a variant that the file
declares or imports directly. A project that the published `create-tt` made
passed both its `check` and its `build` script with the first shape in it. The
emitted code then throws when the missing case arrives at run time.

Cause: `src/content_mapper.rs` never asks the type-based exhaustiveness
questions (`literal_matches`, `tag_matches`). Only the engine records them
(`src/engine/projection.rs:200-201`).

### 1.2 `try` without `await` is silently wrong [Confirmed]

```tt
// src/no-await.tt
import * as Result from "@tt/std/result";
import type { TResult } from "@tt/std";
const save = async (n: number): Promise<TResult<number, RangeError>> => Result.Ok(n);

export async function run(log: string[]): Promise<TResult<number, RangeError>> {
  try save(1);                 // `await` is missing
  log.push("after save");
  return Result.Ok(99);
}
```

Both checks accept this file. `run(log)` resolves to
`{ kind: "Ok", value: 1 }` and `log` stays empty: the rest of the function does
not run, and the caller sees the success value of `save`. This is the most
dangerous finding, because skipped work looks like success.

The emitted test explains it. A `Promise` has no `value` property, so it is
returned at once:

```ts
const $tt_t0 = save(1);
if (!("value" in $tt_t0)) {
  return $tt_t0;
}
```

It happens in an `async` function whose return type accepts the result type of
the operand, or has no annotation. When the types differ, TypeScript reports
the `return`. The same mistake with a hand-written `if (row.kind === "Err")`
is error TS2339.

### 1.3 Correct code that is rejected [Confirmed]

`ttc --check-types` says this match is missing `Wrap`, although every case is
there. The recommended check accepts it, so here the two checks disagree in the
other direction. Adding an otherwise unused `import type { Inner } from
"./inner.tt"` removes the error.

```tt
// src/nested-complete.tt
import type { Outer } from "./outer.tt";
export const d = (o: Outer): number =>
  match (o) { Wrap(inner: X(n)) => n, Wrap(inner: Y()) => 0, Wrap(inner: Z()) => 1, Nothing => 0 };
```

`ttc`, and so a build, rejects this valid TSX in a `.ttx` file with "a JSX
namespace name cannot be followed by member access". The recommended check
accepts it. The token rule in `src/lexer.rs:646` reads `< d : b.c` as a JSX
name. It was found in a file of the trpc repository.

```tsx
// src/comparison.ttx
export const f = (a: boolean, x: number, b: { c: number }, d: number) => a ? x < d : b.c > d;
```

With `noUnusedLocals`, `ttc --check-types` reports `'$tt_v0' is declared but
its value is never read` for a `match` used as a statement. The recommended
check does not.

```tt
// src/statement.tt
export function log(d: "a" | "b"): void {
  match (d) { "a" => console.log(1), "b" => console.log(2) };
}
```

## 2. Architecture

### What works [Confirmed]

- **The pass-through contract holds in practice.** 5,182 `.ts` and `.tsx`
  files of zod, hono, excalidraw, trpc, and TanStack Query were copied to `.tt`
  and `.ttx` and compiled with `ttc -p --rewrite-imports off --no-banner`.
  5,181 came out byte for byte equal. The other one is the JSX misreading in
  1.3.
- **The emitted code is readable.** It is `if`, `switch`, and `const`, with no
  callback or immediately invoked function around a `match`. Eight small
  programs that mix evaluation order, generators, private fields, loops, and
  short-circuiting all printed the expected result.
- **Source maps are exact.** A stack trace under Vitest named `boom.tt:4:9`,
  the `throw` in the source.
- **The safety net is thick.** The crate forbids `unsafe`, parses its own
  output again, is fuzzed, and is compared with TypeScript's own tests.

### Problem 1: the checker starts a second checker [Confirmed]

```text
tsc → node (launcher) → ttc → node (host.mjs) → tsc (a second one, whole project)
```

Lowering a `match` expression to statements needs a type on `let $tt_v0`, and
the second `tsc` exists to supply it (`standalone`,
`src/typescript/contextual.rs:200`). Each such request also reads every `.tt`
file of the project again (`collect_sources`, line 296). Checking 275 `.tt`
files opened `.tt` and `.ttx` files about 42,000 times.

The requests `tsc` sent for a 550-file project were recorded and replayed. They
took 8.4 seconds, and 1.1 seconds with no `node` on `PATH`, where the second
checker cannot start. Most of the cost is therefore here.

There is a side effect. When TypeScript cannot be found, the output changes
with no warning: the same file gave `let $tt_v0;` in one place and
`let $tt_v0: ("big" | "small") | (null);` in another, both with exit code 0.

**Proposal [Inferred]**: separate the code that is checked from the code that
runs. The checked form never runs, so it need not be lowered to statements:

```ts
// check-only.ts
type S = { kind: "A"; n: number } | { kind: "B" } | { kind: "C" };
declare const s: S;
declare function $tt_missing(value: never): never;
export const f: (x: number) => string =
  s.kind === "A" ? (x) => String(x + s.n)
  : s.kind === "B" ? (x) => String(x)
  : $tt_missing(s);   // error TS2345 while "C" is not handled
```

`tsc` confirms that this form keeps the contextual type of the callbacks and
reports the missing case. It would address 1.1 and the speed together. Whether
block bodies, `try`, and nested patterns fit this form was not checked.

### Problem 2: TypeScript's grammar is implemented twice [Confirmed]

SWC parses the file, and `src/lexer.rs` with `src/lexer/` (about 4,600 lines
without tests, comments, and blank lines) decides statement and expression
boundaries again by hand. Three SWC packages are vendored and patched: about
190,000 lines, most of them generated visitors, of which the patches are a
small part. The Go `tsc` then reads the text a third time.

Each grammar change has to be matched in these places. The commit that moved
from a 7.1 nightly to 7.1.2 (`888f2b3a`) changed 60 files and added 1,519 lines
without counting `tests/baselines` and `tests/cases`. The JSX misreading in 1.3
comes from this second implementation.

### Problem 3: the stages have names, but the dependencies form one group [Confirmed]

Taking each top-level module of `src/` as one unit and following `crate::`
paths outside tests and comments, 15 modules depend on each other in a cycle:
`analysis`, `codegen`, `core_ir`, `engine`, `evaluation_ir`,
`generated_names`, `hir`, `ice`, `probe`, `program_syntax`, `resolve`, `sema`,
`typescript`, `val`, `verify`. Two examples:

- `typescript` uses `engine` (`src/typescript/contextual.rs:296`), and
  `engine` uses `typescript` (`src/engine/projection.rs:17`).
- `ice`, the internal error report, uses `evaluation_ir` and `program_syntax`
  (`src/ice.rs:35-36`), and both use `ice`.

Without the two imports of `ice` the group shrinks to 8 modules (`codegen`,
`engine`, `evaluation_ir`, `program_syntax`, `sema`, `typescript`, `val`,
`verify`), so the front half (`hir`, `resolve`, `analysis`, `core_ir`) is close
to one-directional. The code is one crate, so the compiler does not enforce any
direction.

The source has about 68,000 lines without tests, comments, and blank lines. 22
functions are longer than 200 lines. The largest are `lowering_plan` with 1,151
lines (`src/evaluation_ir/evaluation.rs:129`) and `build` with 1,064
(`src/codegen/core/planning.rs:842`). That is heavy for seven constructs and
one modifier. Turning expressions into statements while keeping every
JavaScript evaluation order is what made it large [Inferred].

## 3. Value as a language

An order server (Hono, zod) and a React screen (TanStack Query) were written in
about 550 lines. Type checking, four tests, a Vite build, and hot reload
worked. The first attempt used two pattern forms that tt does not support, and
the errors did not say so (see below).

- **Better**: code that branches on two values at once, such as a state
  transition, and error propagation with `try` are easy to read. There is
  almost no run-time dependency.
- **Shorter than a library**: the types and the transition function of that
  order state machine took 1,468 characters in tt and 1,887 with ts-pattern and
  neverthrow, with runs of white space counted as one. That is 22% less.
- **Weaker than it looks** [Confirmed]:
  - An or-pattern inside a payload, `Pricing(error: A(x) | B(x))`, and
    destructuring inside a payload, `Some(value: { version })`, are not
    supported. The only message is ``invalid match arm: expected `<pattern> =>
    <body>` ``.
  - The `else` block of a let-else cannot read the other case. In
    `const Ok(value: v) = outcome else { ... }`, `outcome.error` is error
    TS2339 in the block, because the test runs on a temporary copy and
    `outcome` is not narrowed.
  - `val` does not stop a change through an alias, `Object.assign`, an inner
    object taken out by destructuring, or a method argument:

```tt
// src/val-gaps.tt: no error is reported in this file
interface S { count: number; inner: { n: number } }
export function a(val s: S) {
  const t = s;
  t.count = 1;
  const { inner } = s;
  inner.n = 2;
  Object.assign(s, { count: 3 });
}
export class C {
  reset(val s: S) { this.helper(s); }
  helper(s: S) { s.count = 0; }
}
```

**Risk of a conflict with the standard**: in tt `x |> f` calls `f`. The TC39
proposal is at Stage 2 and chose a placeholder, `x |> f(%)`. It says that the
function-call form was presented twice and did not advance. `1 |> String(%)`
is a syntax error in tt today. If the proposal reaches TypeScript in this form,
it collides with the contract that every TypeScript file is a tt file
[Inferred].

## 4. Speed and tools

### Time [Confirmed]

The first four rows use copies of the program from section 3. Nearly every file
uses tt syntax, which is an unfavorable case. The TypeScript side is what
`ttc -o` emitted for the same sources.

| Work | tt | The same code as TypeScript |
|---|---|---|
| Recommended check, 550 `.tt` files, 27,500 lines | 10.5 to 11.1 s | 1.2 s |
| Recommended check, 1,100 `.tt` files, 55,000 lines | about 22 s | 1.7 s |
| Vite build, 455 modules | about 20 s | 0.2 s |
| Recommended check, that TypeScript plus 22 `.tt` files | about 3 s | 1.2 s |
| Recommended check, the 550 small files generated below | 5.2 to 6.1 s | 0.6 s |

`ttc --check` takes 0.25 seconds for the 550 files of the first row. The part
that needs no types is fast; the part that asks for types is slow.

This script makes the project of the last row:

```sh
# generate.sh: bash generate.sh 550
mkdir -p src
for i in $(seq 1 "$1"); do cat > "src/m$i.tt" <<TT
export variant Shape$i { Circle(radius: number), Rect(width: number, height: number), Point }
export const area$i = (s: Shape$i): number =>
  match (s) { Circle(radius) => Math.PI * radius ** 2, Rect(width, height) => width * height, Point => 0 };
export const label$i = (s: Shape$i) => {
  const text = match (s) { Circle(radius) => \`r=\${radius}\`, Rect => "rect", Point => null };
  return text ?? "point";
};
TT
done
```

### Editor [Confirmed]

VS Code itself was not opened. The requests its extension sends were sent to
`ttc --server`.

- With the 11 `.tt` files of the program: type diagnostics about 0.36 s after
  an edit, hover about 0.08 s, completion about 0.01 s. That is comfortable.
- With 275 copies: the first hover took about 10 s, later ones 0.05 to 0.35 s.
- With 550 copies: all 5 hover requests and all 3 completion requests failed
  at the 8-second limit. It never recovers, because a request that times out
  discards the TypeScript server and the next one starts over
  (`src/typescript/service.rs:39` and `:538`).

The generated project fails in the same way. The first answer took 0.6 s with
50 files, 1.3 s with 150, 3.2 s with 300, and 5.9 s with 400, and with 550
every request timed out:

```sh
# hover.sh: run it in the generated project
file="$PWD/src/m1.tt"
for id in 1 2 3; do
  printf '{"id":%d,"method":"hover","params":{"path":"%s","position":{"line":1,"character":15}}}\n' "$id" "$file"
done | ttc --server
```

```text
{"error":"TypeScript language service request `textDocument/hover` timed out after 8s","id":1}
```

Cause: for each file TypeScript asks about, the content mapper reads and parses
one `projections.json` that holds the records of every file (`read_projection`,
`src/typescript/content_projection.rs`). The work grows with the square of the
number of files. During the failing request that process had used 6 of the 7
seconds of CPU time. A faster computer moves the limit to a larger project
[Inferred].

### Error messages [Confirmed]

- Good: the source line, an underline, and a fix come together. The typo
  `Circl` suggests `Circle`.
- Bad: while a project has any tt error, the recommended check shows no type
  errors. When the comma between two arms is missing, it says `Parameter
  'Empty' implicitly has an 'any' type`, which does not lead to the cause.
  `ttc --check-types` says `Expected ','`.

```tt
// src/missing-comma.tt
variant Shape { Circle(radius: number), Empty }
export const a = (s: Shape): number => match (s) {
  Circle(radius) => radius
  Empty => 0,
};
```

### Other tools [Confirmed]

Prettier and ESLint cannot read `.tt`, and the repository has no formatter or
linter integration of its own. For a team this is a large gap.

Installation was excellent. `create-tt` finished in 2.2 seconds including the
install, and its first check and build passed without a change.

## 5. Where tt stands

| | Forgotten case | Existing tools | Compared with tt |
|---|---|---|---|
| TypeScript alone | `switch` with a return type or `never` | all | More verbose, but safer today than the recommended check |
| [ts-pattern](https://github.com/gvergnaud/ts-pattern) | `.exhaustive()` is an error in plain `tsc` [Confirmed] | all | Longer syntax, about 2 kB by its README |
| [neverthrow](https://github.com/supermacro/neverthrow) | not its subject | all | `safeTry` is close to `try`; its README recommends an ESLint plugin that reports an unused result |
| [Civet](https://github.com/DanielXMoore/Civet) | its README does not mention it | its own extension, whose language server its README calls alpha | Not run; compared by README only [Not checked] |

What is particular to tt is that it leaves TypeScript as it is and adds only
Rust-like syntax. To hold that place its checking must not be weaker than a
library's, and today the recommended setup misses what ts-pattern catches.

## 6. Suggested order

1. Report forgotten cases on the `tsc` path too. Until then, add
   `ttc --check-types` to the `check` script `create-tt` writes.
2. Make `try` an error when its operand is not a Result, above all when it is a
   `Promise`.
3. Separate the checked code from the emitted code and remove the second `tsc`.
   Look up one projection record at a time.
4. Provide Prettier support first, and break the module cycle by splitting the
   crate.

## Not checked

- VS Code on screen, macOS, and Windows
- Bundlers other than Vite, and Next.js
- What this repository's own tests cover. The suite was run for TASK-811 on the
  same source: every stage passed except `extension`, where 2 of 243 tests fail
- What Civet reports in practice

## External sources

- [TypeScript 7.1 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-1/)
- [TC39 pipeline operator](https://github.com/tc39/proposal-pipeline-operator)
