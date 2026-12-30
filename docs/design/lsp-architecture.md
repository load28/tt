# TT LSP — 엔진 어댑터 아키텍처

TASK-087의 설계 기록이다. **A. 기존 TT LSP → B. tsgo LSP 실제 구현 →
C. 채택/변형/기각 → D. 최종 구조**. 분석 대상은 `microsoft/typescript-go`
HEAD `c6b013f5`(로컬 클론·빌드)와 TASK-086 완료 시점의 main이다.

한 줄 원칙:

> LSP is not the language engine.
> LSP is a protocol adapter to the language engine.

절대 조건: 현재 TT LSP가 제공하는 모든 기능의 observable result 유지.
에디터 테스트 스위트(및 e2e `server.test.ts` 무수정 통과)가 게이트다.

---

## A. 기존 TT LSP — 무엇이 문제였나

`server.ts`(1712줄)는 어댑터가 아니라 그 자체가 language engine이었다:

- **자체 tsgo 클라이언트.** `lsp.ts`(수제 JSON-RPC) + `tsgo.ts`(TsgoProject)가
  `tsgo --lsp`에 직결 — 컴파일러 백엔드(host.mjs/API server)와 **별개의**
  두 번째 TypeScript 세션. Editor → TT LSP → tsgo LSP의 이중 LSP 구조.
- **자체 프로젝트 그래프.** virtualDocs(열린 버퍼의 방출 TS) +
  diskVirtuals(미열람 import, `ttc --emit-map`을 **동기** 실행) +
  pendingVirtual + 정규식 import 추적(재-export 누락).
- **두 번째 매퍼.** `virtual.ts::MappedDoc` — Rust `mapper.rs`와 드리프트
  (끝-포함 vs 끝-배제, glue 폴백 유무).
- **probe 오케스트레이션**(`probe.ts` + server.ts의 install/serialize),
  **좌표 변환 헬퍼**(toServiceOffset/fromServiceSpan), **표준 라이브러리
  실체화**(ensureStdModule)까지 전부 LSP 프로세스 소유.
- 복구 없음: tsgo 세션이 죽으면 그 세션의 7개 기능이 영구 침묵
  (`alive`는 죽은 코드), 재시작 경로 부재.

## B. tsgo LSP 실제 구현에서 확인한 것

- **`lsp.Server`는 semantic을 소유하지 않는다.** `session *project.Session`
  하나를 들고, 요청의 동기 프리픽스에서 스냅샷을 고르고 본론은 비동기로
  넘긴다. Server는 동시에 `project.Client`(WatchFiles/RefreshDiagnostics/
  PublishDiagnostics/Progress/Configuration)를 구현해 **역방향 의존**을
  인터페이스로 뒤집는다.
- 3개 루프(read/dispatch/write) + 요청별 goroutine, `$/cancelRequest`는
  read 루프에서 즉시 처리(자기 뒤에 줄 서지 않게), 모든 비동기 본론은
  `recover()`로 감싸 요청 실패가 서버를 죽이지 않는다.
- 문서 lifecycle: didOpen은 즉시 flush, didChange/didSave는 큐잉 —
  "요청은 자신보다 먼저 온 편집을 반드시 본다"를 큐 구조로 보장.
- diagnostics: 문서 진단은 **pull**(`textDocument/diagnostic`), 설정 파일
  진단만 push, 갱신 신호는 `RefreshDiagnostics`(클라이언트 re-pull 유도).
- position encoding은 initialize에서 협상해 세션 상태로.
- **API 서버에는 language-service 표면이 없다** (`internal/api/proto.go`
  282줄 전수 확인): completion(`getCompletionsAtPosition`)·references·
  diagnostics는 있으나 hover/quickinfo·rename·signature help·definition은
  LSP(`internal/lsp`)에만 있다.

## C. 채택 / 변형 / 기각 (§53 체크리스트)

| tsgo 설계 | 결정 | TT에서의 형태 |
|---|---|---|
| Server ↛ semantic, Session 소유 | **채택** | Node LSP는 `engine.ts`(EngineSession 클라이언트) 하나를 소유. semantic은 전부 `ttc --server` 뒤의 엔진 |
| Project Session / 문서 lifecycle | **채택** | didOpen/didChange/didClose → 엔진의 `openDocument`/`updateDocument`/`closeDocument`. LSP는 문서 상태의 소유자가 아니다 |
| "요청은 앞선 편집을 본다" 보장 | **변형** | 큐 대신 **파이프 순서**: 문서 sync는 동기 write, 서버는 순차 처리 — 같은 보장을 더 작은 기계로 |
| Editor diagnostics | **Adapted (TASK-737)** | Engine uses native per-file diagnostics; editor-facing push behavior is unchanged. |
| request cancellation / 요청별 병렬 | **기각(현재)** | 서버는 순차 + 클라이언트 타임아웃 + 버전 기반 stale-drop(기존 것)으로 동등한 UX. 취소·병렬은 측정된 필요가 생기면 (스냅샷이 이미 불변이라 자리는 있다) |
| recover 격리 | **채택** | 요청 실패는 그 요청의 error 응답; 세션은 산다. tsgo LSP 사망 → 다음 질문이 **재시작**(구 구현에 없던 복구, §38) |
| position encoding 협상 | **변형** | VSCode 기본(UTF-16)을 프로토콜 좌표로 고정, 엔진 내부에서 tt 바이트↔UTF-16 변환을 독점. 협상은 다중 클라이언트가 생기면 |
| watch 등록 위임(project→client) | **기각(현재)** | TT 에디터의 watch 표면은 컴파일러 바이너리 감시 하나뿐 — 지금 기구를 만들 이유 없음. 경로만 기록 |
| progress / telemetry / ATA | **기각** | 필요 입증 전 복제하지 않는다 (§40·41) |
| Server가 client 역할 겸장(역방향 인터페이스) | **채택(개념)** | 엔진 재시작 시 `onSessionStart` 콜백으로 열린 문서를 재동기화 — 서버가 세션에 제공하는 유일한 역방향 서비스 |

기능별 TypeScript 도달 방법 (§33 — API vs LSP vs 자체):

| 기능 | 백엔드 | 근거 |
|---|---|---|
| hover / definition / rename / signature help / completion resolve | **tsgo LSP** (`typescript/service.rs`) | API 서버에 해당 표면 없음 (B절) |
| completion | tsgo LSP | API에 `getCompletionsAtPosition`이 있으나 resolve가 item-echo 방식(LSP형) — 한 백엔드로 통일 |
| Editor TypeScript diagnostics | Native API, per file | Generated spans and lowering provenance are retained; see TASK-737 below. |
| typed tt 진단·소진성·val | tsgo **API server** (기존 Query/Answers) | TASK-073~085의 규범 경로 그대로 |
| tt 구조 기능 (완성의 variant 목록, 문서 심볼, quick fix의 삽입 지점) | **엔진** (`engine/declarations.rs`, `declarations`) | 규칙의 단일 원천은 resolve — 정규식 재구현(구 analysis.ts)은 컴파일러와 다른 답을 했다 (TASK-127·128) |
| tt 이름 hover/definition (variant·케이스·필드) | **엔진** (`engine/names.rs`, `ttSymbol`) | 위와 같은 이유지만 구현이 엔진에 있어야 규칙이 하나다 — 정규식 재구현은 컴파일러와 다른 답을 했다 (TASK-105) |
| 패턴 자리 완성 (태그·필드) | **엔진** (`engine/completions.rs`, `ttCompletions`) | 같은 이유. 자리 판정은 토큰 스트림이라 미완성 버퍼에서도 답한다 (TASK-106) |

**갱신 (TASK-107)**: 위 두 행을 에디터가 실제로 채택했다. `analysis.ts`에서
`symbolAt`·`armContextAt`·`inferEnum`·`armTags`·`matchBodyAt`·`enumSignature`가
사라졌고(=해석 규칙의 두 번째 구현), 남은 것은 이 프로세스가 스스로 읽는 구조뿐이다
— `match` 키워드 위치, 멤버 접근 판정, 문서 심볼, 빠진 암 quick fix.

**갱신 (TASK-128)**: 그 "스스로 읽는 구조"도 의미론 절반이 컴파일러로
넘어갔다. 보이는 variant 목록·케이스/필드·match 사이트(암 삽입 지점 포함)는
서버의 `declarations` 메서드(resolve 기반)가 답하고, `analysis.ts`의
`parseEnums`/`parseMatches`/`visibleEnums`/`BUILTIN_ENUMS`는 삭제됐다.
Node에 남은 것은 **텍스트 형태** 유틸뿐이다 — 마스킹, 커서의 단어, 멤버
접근 판정.
| semantic tokens (highlighting refinement) | **tt itself** (`engine/tokens.rs`, parse-only and stateless) | The parser is the single source for what a line-based TextMate grammar cannot decide (a `match`, `result`, `flow`, or `variant` the parser did or did not claim); keywords are otherwise the grammar's, as TypeScript's are, and the extension's `semanticTokenScopes` styles each reported keyword with the grammar's scope for it (TASK-093, TASK-646). Text-based, because it must answer without a toolchain |

핵심: 이 표는 전부 **엔진 내부**의 세부다. Node LSP는 어느 백엔드가
답했는지 모른다 — 이중 LSP는 public architecture에서 제거됐고(§34),
`tsgo --lsp` 클라이언트는 `src/typescript/service.rs`(Rust) 안에만 있다.

## D. 최종 구조

```
Editor ─ LSP ─ editors/vscode/server (어댑터)
                 ├─ server.ts    프로토콜·능력·디바운스·표시(마크다운/스니펫)
                 ├─ engine.ts    EngineSession 클라이언트 (문서 sync + semantic 요청)
                 ├─ analysis.ts  텍스트 형태 유틸 (마스킹·커서 문맥; 아래 참조)
                 └─ ttc.ts       --check/typedCheck (엔진 경유 + one-shot 폴백)
                       │ JSON lines
                       ▼
              ttc --server (src/server.rs)
                 openDocument/updateDocument/closeDocument
                 hover/definition/references/completion/completionResolve
                 rename/signatureHelp/tsDiagnostics/semanticTokens
                 (+check/emitMap/typedCheck)
                       │
                       ▼
              ttc::engine  ── Project(문서·projection·세션) / Snapshot
                 language.rs   semantic API — 질문도 답도 .tt 좌표
                 (probe·매핑·serve·std 실체화 전부 여기)
                       │                      │
                       ▼                      ▼
              typescript/service.rs    typescript/native.rs + host.mjs
                 tsgo --lsp (LS 표면)     tsgo --api (typed 검사·방출)
```

소유권 이동의 결과:

- **매퍼는 하나다.** `mapper.rs`가 유일한 좌표 변환자가 됐고, 에디터의
  끝-포함 의미론은 `to_output_inclusive`/`to_source_inclusive`로 승격됐다
  (language-service 위치는 포함, 진단 span은 배제 — 두 규칙 다 규범으로
  문서화).
- **probe는 엔진 기능이다.** `$tt_probe` 삽입→emit→위치 매핑→임시 서빙→
  질의→복원이 `engine/language.rs` 안에서 한 요청으로 끝난다. 메인 문서
  상태는 오염되지 않는다(다음 serve가 텍스트 비교로 복원).
- **미열람 `.tt` import는 Project의 기본 동작이다.** 대상 파일 + 이행적
  `.tt` import를 엔진이 projection 캐시에서 서빙한다. import 추적은
  정규식이 아니라 실제 스캐너(`tt_imports`)다 — 재-export도 따라간다
  (의도된 개선, 아래).
- **rename 원자성은 엔진 규칙이다.** 글루로 역매핑 안 되는 edit 하나라도
  있으면 rename 전체가 null — half-rename은 구조적으로 불가능.

### analysis.ts에 남는 것 (TASK-128 이후)

**텍스트 형태**만 남는다: 마스킹(`maskNonCode`), 커서의 단어(`wordAt`),
멤버 접근 판정(`memberAccessAt`) — 커서 문맥의 UI 보조이지 tt 의미론이
아니다. tt 의미론(선언 표·match 사이트·패턴 완성)은 전부 컴파일러의
답(`declarations`/`ttSymbol`/`ttCompletions`)이고, 그 요청들은 text 기반
parse-only라 미완성 버퍼에서도, TS 툴체인 없이도 답한다 — 구 계층이
Node에 남아 있던 이유(무오류 파서의 미완성 버퍼 내성)는 엔진 표면이
같은 내성을 갖추면서 해소됐다.

**Update (TASK-558)**: member-access detection left `analysis.ts` too, and
with it the masking it needed. It read only an identifier receiver and the
character before the cursor, so `s.trim().ma` got tt's keyword snippets in
place of String's `match`. The engine now reads the cursor's member context
from the lexer's tokens (`engine::member_access_at`): the name being typed
after a `.` or `?.`, and the receiver when it is a path of names (the form
a variant's constructors are offered through). `ttCompletions` answers it
as `member`, and the adapter relays it into the completion request. What
remains in `analysis.ts` is the word at the cursor.

**Update (TASK-578)**: at a general position the adapter no longer adds
every visible variant and every keyword snippet in front of TypeScript's
list. `ttCompletions` answers `keywords`: the tt keywords whose construct
can begin at the position (`engine::tt_keywords_at`), read from the
lexer's facts for the word being typed there — a statement's where a
statement begins, a declaration's also after `export`, an expression's
where an operand may begin; none for a property name, a JSX attribute, an
import specifier, a type or a class member. Each carries TypeScript's
keyword rank (`15`, `SortText.GlobalsOrKeywords`), so the snippets sort
among TypeScript's keywords, after the names in scope. A variant's name at
a general position is TypeScript's entry: the emission declares it, so the
service lists it wherever it is in scope and valid, and a built-in that is
not imported is not in scope.

**Update (TASK-606)**: semantic tokens are TypeScript's classification of
the source under tt's own. `semanticTokens` is tt-owned, so the native
TypeScript provider does not run for a `.tt` file, and the parse-only
answer alone left every function, parameter, type and `readonly` or
`defaultLibrary` name uncolored. The engine's `documentSemanticTokens`
asks the service for `textDocument/semanticTokens/full` over the served
projection, decodes it against the legend the service returned from
`initialize` (LSP 3.17 `SemanticTokensLegend`), and keeps a token only
when every byte of it was copied from the source; glue (a scrutinee
temporary, a variant's generated declarations) has no token. The parser's
tokens for tt constructs replace any service token they overlap, and keep
the service's modifiers where both name the same range and type (a pattern
binding is `variable.declaration.readonly.local`, as `const { x } = o` is).
The adapter's legend is the LSP 3.17 standard types and modifiers plus
TypeScript's `local`; an untitled buffer or a session without a toolchain
still gets the parse-only tokens.

**Update (TASK-607)**: an arm's pattern is completed from what the
scrutinee's type admits, as TypeScript completes a `case` of the switch the
match lowers to. The parse-only answer knows tt's declarations only: a
literal match offered every visible variant's tags and no literal, and a
hand-written `kind` union offered nothing but `_`. A literal arm now says
the match is over literals (literal and tag arms never mix), so no variant
tag is offered there. At an arm slot the engine (`patternCompletions`)
lowers the buffer without the word being typed (with a wildcard arm in the
slot when the match has no arm yet, so that it lowers), finds the output
the scrutinee was copied to by the emit mapping, and asks the service to
complete the right operand of `(scrutinee).kind === ` (a tag match, the
variant ABI's discriminant) or `(scrutinee) === ` (a literal match; both
when no arm says which). TypeScript answers a comparison's right operand
with the literals of the left operand's type, narrowing included
(`services/completions.ts`, `getContextualType` for an equality operator,
and the `literals` of the completion data). An entry is kept only when its
label parses with tt's arm pattern grammar as one literal (for a tag match,
a string literal whose value is a tag); TypeScript's keywords are not
literal entries. A candidate an unguarded arm already covers stays in the
list and sorts after the rest, as a covered tag always has; `_` is always
offered.

**Update (TASK-796)**: TypeScript completes `true` and `false` after
`(scrutinee) === ` only as keywords, whatever the scrutinee's type, so a
boolean member never came back as a literal entry. The engine now asks the
checker the question the typed check asks of every literal match
(`LiteralQuery`: which literals the scrutinee can still be), in the same
repaired projection, and adds the boolean members it names to the literal
candidates. Payload fields follow TypeScript's answer whenever it gives
one: a declaration the tag resembles is not the scrutinee's type when the
scrutinee is a hand-written union sharing the tag, so only the fields
TypeScript lists are offered, and go-to-definition on such a tag is not
answered with the variant's case when the checker's tags for the scrutinee
name no declaration owning it.

**Update (TASK-812)**: TypeScript lists no property both for a scrutinee
whose type has no case with the tag and for one it has no type for (an
undeclared name, `any`). An empty list is therefore an answer only when the
checker's tags for the scrutinee disown the tag, the rule go-to-definition
follows above; otherwise the fields of the declaration the tag resolves to
stay offered, as an arm's tags do when the checker names none.

**Update (TASK-608)**: a payload field list is completed through the
completion probe, whose destructuring TypeScript completes with the
selected case's properties; the discriminant `kind` and the fields already
bound are left out. A completion entry TypeScript derives from a switch
(`source: "SwitchCases/"`, its exhaustive-case snippet) is kept only when
the innermost case block around the position belongs to a `switch` the
emission copied from the source: the switch a match lowers to is not the
user's to extend.

**Update (TASK-609)**: a relative module specifier also completes the
`.tt` and `.ttx` modules of the directory it names, under their file names
(`./shapes.tt`, the form tt's imports write). The service lists a
directory from the file system, where the `.tt.ts` documents the engine
serves do not exist. A completion entry now carries the source range it
replaces when the service names one (`textEdit`, mapped like an
auto-import edit), which a path entry needs when the fragment after the
last `/` is not a word.

**Update (TASK-610)**: a tt name whose declaration `ttSymbol` cannot open
(a built-in `Option`/`Result` tag or field) is the engine's definition
question. A field is answered through the destructuring it lowers to; a
built-in case through the standard library export that constructs it
(`typeof import("@tt/std/result").Ok`, asked in a question served for the
request only).

**Update (TASK-611)**: the server answers `textDocument/prepareRename`
(LSP 3.17 `renameProvider.prepareProvider`) by running the rename itself:
the range of its edit at the position, or a refusal. A refusal TypeScript
gives a reason for is an error with that reason; a tt name the adapter does
not rename is an error naming it; any other refusal is null. The service
client returns a server's error answer apart from a failed conversation
(`Service::answer`), so TypeScript's refusal is not an engine failure.

**Update (TASK-629)**: a completion entry is identified by its label and
the service's `source` (TypeScript's `CompletionEntry.source`, tsgo's
`data.source`), as TypeScript identifies an entry to resolve. The engine
answers the source with each item, and the adapter keeps it in the item's
`data` for `completionItem/resolve`, so two exports of one name from
different modules each import from their own module.

**Update (TASK-630)**: when the user's call names its callee with a name
the emission wrote (a callee stored ahead of a lowered argument, `const
$tt_v1 = (two); ... $tt_v1(...)`), signature help is asked in a question
served for the request, with the source call's callee name in the stored
name's place, so TypeScript labels the signature by the symbol the source
names (`services/signatureHelp.ts` labels by the callee expression's
symbol).

**Update (TASK-631)**: the adapter advertises TypeScript's completion
trigger characters (tsgo's `.`, `"`, `'`, backtick, `/`, `@`, `<`, `#`,
space, and `*`) beside tt's pattern
triggers (`( | { ,`), and signature help's `( , <`. A request a TypeScript
trigger character sent is forwarded with its LSP 3.17 `CompletionContext`
(`triggerKind: TriggerCharacter`, `triggerCharacter`) through the engine
(`Project::triggered_completion`) to the service, which decides whether the
character begins a completion there (`services/completions.ts`,
`isValidTrigger`): nothing after a space outside an `import`, a JSDoc tag
after `@`, a module path after `/`. Signature help forwards its
`SignatureHelpContext` the same way (`Project::triggered_signature_help`).
tt's own trigger characters keep their pattern-only behaviour. An entry
carries the service's `detail` (a path entry's file name), and a `.tt`
module entry its file name.

**Update (TASK-632)**: a position whose preceding token is `=>` is never
a pattern position: a body begins there, as TypeScript classifies a
completion position by its preceding token (`getCompletionData`'s
`contextToken`). An arm whose body is not written yet (TASK-605) is
completed with expressions from the first keystroke.

**Update (TASK-633)**: the emission records each object pattern it writes
for a whole field list (`DestructuredList`: `{ x, y }` stands for the
source's `(x, y)`), and a service diagnostic whose span is exactly such a
pattern maps to the list as an exact origin. TypeScript's 6198 "All
destructured elements are unused" then fades `(x, y)` with its
`Unnecessary` tag. A destructuring of part of a list (a nested pattern) or
of several lists (an or-pattern) records nothing, and a suggestion there is
still dropped (TASK-515).

**Update (TASK-667)**: the service names a served tt module by its
lowered name, so an auto-import from `shapes.tt` was written
`./shapes.tt.ts` (TypeScript's `.ts` ending) or `./shapes.tt.js` (its
`.js` ending). The engine writes every specifier TypeScript produces for
a served tt module in tt's form, `./shapes.tt` (`tt_module_specifier`):
an entry's `labelDetails.description` and the string literals of its
resolved `additionalTextEdits`. The entry's `source` stays TypeScript's,
since it identifies the entry to resolve (TASK-629). The typed check
reports TS2307 for a specifier that reaches a tt module only through its
served name (`./shapes.tt.js`), as `tsc` does on the output.

**Update (TASK-669)**: an arm whose pattern is still being written (no `=>`
yet) stays unparsed (TASK-605 Decision 2), so its projection has no
destructuring at the payload list, and the completion probe there answers
with the globals of whatever expression the recovery leaves. The payload
list's field names are then answered by tt's declarations alone; the
probe is asked only where a parsed construct holds the payload. A string
literal that starts an arm's pattern (`match (x) { "|" }`, `"north" => 1,
"|"`) is a literal pattern being written: the engine answers the literals
the scrutinee's type admits (TASK-607's question), each replacing the
whole literal written so far (`TtCompletion::range`), as TypeScript
answers a `case "|"` with the switch expression's literals. The adapter
routes a `"` or `'` trigger at such a position to this answer.

### 의도된 개선 (§50 — 문서화된 behavior 변경)

1. **TS 세션 복구**: tsgo LSP가 죽으면 다음 요청이 재시작한다 (구현 전:
   영구 침묵). 문서는 재시작 시 재동기화(`onSessionStart`).
2. **import 추적이 재-export를 본다**: `export ... from "./x.tt"`로만
   연결된 모듈도 서빙된다 (구 정규식은 누락). 타입이 없던 곳에 타입이
   생기는 방향의 확장.
3. **raw-text 서빙 폴백 제거**: 구 구현은 `ttc --emit-map` 실패(컴파일러
   부재) 시 raw 텍스트를 서빙했다. 엔진 경로에서 projection은 엔진
   자신이므로 그 실패 모드가 존재하지 않는다 — 항상 방출 TS를 서빙한다.
4. **컴파일러 교체가 세션에 반영된다**: `tt.compilerPath` 변경 시 새
   엔진 세션이 뜨고 문서가 재동기화된다 (구현 전: TsgoProject는 프로세스
   수명 동안 고정). 이 불변식은 두 가지에 의존한다 (TASK-255):
   `initialized`에서 설정을 당겨 와 문서 동기화가 쓰는 해석값을 확정하고,
   엔진 기동 실패 카운트를 **그 컴파일러에 대한** 판정으로 센다 — 전역
   카운트였을 때는 설정이 도착하기 전 잘못된 경로로 두 번 실패하면 이후
   올바른 경로에도 엔진이 깨어나지 않았다.

### Diagnostics while the TypeScript does not parse (TASK-527)

A buffer mid-edit is routinely not TypeScript. A `.ts` file then shows
TypeScript's syntax errors *and* its type errors; a `.tt` file must too.

- **What the service reads.** When the verified projection is withheld
  only because the file's TypeScript does not parse (or its lowering plan
  cannot be built over it), `compile_projection_report` still returns the
  file lowered without an owner model, over the recovered source
  (`ProjectionReport::withheld`). It is *faithful*: every byte is TypeScript
  the user wrote, glue of a claimed construct, or a recovery placeholder,
  so TypeScript's answer about it is its answer about the user's code. Two
  properties make that hold by construction. Glue is delimiter-balanced and
  stands in its construct's own syntactic slot, so a user's syntax error
  can move within the construct but can neither be hidden nor created by
  it. Helpers no source text owns (`$tt_show`, `$tt_raise`, `$tt_expr`) are
  written with the prelude, before any source text, so a bracket left open
  at the end of the file cannot take them in. Recovery placeholders are
  TypeScript's error type (`undefined as any`), so no consequence of a
  stand-in is reported.
- **When it is not read.** Where tt text would stay as the user wrote it —
  a diagnostic that leaves its construct unlowered
  (`DiagnosticCode::leaves_tt_text`), or a tt candidate the parser rolled
  back into passthrough — there is no withheld emission, the service falls
  back to the raw emit map, and its diagnostics are reported only if that
  text parses, as before.
- **Who reports a syntax error.** A syntax error in the TypeScript the user
  wrote is TypeScript's, as the error-layer contract assigns every error in
  the user's TypeScript to TypeScript. `source-not-typescript` and
  `verify-failed` restate that verdict as the reason the file has no
  output (`DiagnosticCode::restates_typescript_syntax`). They own no
  checker consequence, and when the faithful projection is served the
  engine names them in `tsDiagnostics`' `restates`; the editor then drops
  the compiler layers' copies, so the fact is shown once, in TypeScript's
  words. The CLI and the batch typed path keep reporting them: they have no
  other reporter, and `tsc` itself reports only syntactic diagnostics while
  there are any.
- **The typed pass.** A document held open whose TypeScript does not parse
  is checked through the same faithful projection (TASK-561), so its type
  errors keep the checker's rendering while the syntax error lasts. A
  buffer that cannot be lowered at all is a blocked file of its snapshot,
  and `typedCheck` says so (`blocked`). A blocked pass
  checked none of the buffer's TypeScript, so its answer never replaces the
  service layer. A pass that ran and found problems only in other files
  answers this file with no diagnostics, which does replace it.

### Unfinished tt values (TASK-528)

- **The operand stays the user's.** Without an owner model a value `try`
  has nowhere to put its early exit, but its operand is still the user's
  expression. It is emitted where it stands, mapped, as the argument of
  glue that reads its success payload under the Result ABI a statement
  `try` tests: `(($tt_result) => { if (!("value" in $tt_result)) throw
  $tt_result; return $tt_result.value; })(operand)`. The operand is evaluated
  outside the arrow, so `this`, `await`, and `arguments` in it are the
  enclosing function's, and its value keeps its type.
- **An unterminated operand ends where TypeScript ends it.** The parser
  reads an operand whose call or index is still open to where the
  enclosing syntax resumes — a closer of another bracket, a statement
  keyword directly in a parenthesis or index, or the end of the region —
  as TypeScript reads an unterminated argument list, so the operand holds
  the text being typed and the function's own `}` stays outside it.
- **An unfinished `if let` is recovered as far as TypeScript reads its
  statement (TASK-602).** Its head ends where an `if` condition or an open
  list ends (a then-block, a `;`, a statement boundary, an enclosing
  closer, a statement keyword in a parenthesis), a then-block and its
  `else` continuation belong to it, and nothing after that is recovered.
  When the head has an operand, only `if let <pattern> =` becomes `void`,
  so the operand the user is typing stays served.
- **An arm with no body stays the arm written (TASK-605).** In a match
  whose body reads as arms, an arm whose guard or `=>` is written but not
  its body is claimed with a missing body (`missing-arm-body`) that yields
  TypeScript's error type, so its pattern's bindings and its guard are
  served as they would be in a finished arm. A body reads as arms when a
  `=>` appears at its level, or, with no `=>` yet, when it opens with
  patterns one of which reaches an `if` that no statement list can hold
  (TASK-628): after the pattern on the same line, where ECMA-262 §12.10.1
  inserts no semicolon, or not followed by `(` (§14.6). So the only arm
  `A(n) if n > 0` is claimed, while a method named `match` whose body is
  `A(n)`, a line break, and `if (n > 0) g()` stays TypeScript.
- **Signature help is asked outside generated argument lists
  (TASK-603).** TypeScript answers for the innermost argument list around
  the position, and the LSP answer does not say which. The engine moves the
  position to the `(` of every innermost open argument list the emission
  did not copy from the source, so the answer is for the user's call, or
  nothing when there is none.
- **A cursor with no place in the served text is asked through a probe.**
  Completion and signature help splice `$tt_probe` at the cursor and ask
  at its mapped position when the served projection did not copy the
  cursor's text (the whitespace after a match arm body, for instance). The
  probe is built from the projection the service would serve for the
  spliced text, the faithful projection of TypeScript that does not parse
  included, and its auto-import edits map back through it (TASK-526).
- **A construct's place decides what the served syntax moved
  (TASK-687).** TypeScript leaves the variable being declared out of its
  own initializer's completions by walking up the syntax
  (`getClosestSymbolDeclaration`). Lowering runs a construct before the
  declaration it initializes, so the compiler's whole-program syntax
  records, per construct, the declaration whose initializer holds it (a
  value `match` and a `result` block are region functions there, their
  scrutinees evaluated at the construct's place), and `MappedEmit` carries
  it. Where TypeScript's walk from the served position stops in text the
  user wrote, its answer stands; where it reaches compiler-written text,
  the innermost construct around the cursor names the declaration left
  out. **Update (TASK-688)**: the same fact says whether the construct's
  place is in a function-like body (a match arm and a `result` block are,
  as region functions), and where TypeScript's
  `tryGetFunctionLikeBodyCompletionContainer` walk leaves the user's text
  and TypeScript chose the module-level keyword filter
  (`KeywordCompletionFiltersAll`), the keywords only that filter adds are
  removed, which is the answer
  `KeywordCompletionFiltersFunctionLikeBodyKeywords` gives. **Update
  (TASK-699)**: whether TypeScript chose that filter is read from the
  served syntax, not from the answer: the position is not in a comment or
  literal, not an interface or type literal member position, and not a
  type-only location as `isTypeOnlyLocation` defines it
  (`src/engine/language/keyword_filter.rs`).

### 지운 것 (§51)

`tsgo.ts`(TsgoProject) · `lsp.ts`(수제 LSP 클라이언트) · `probe.ts` ·
`virtual.ts`(MappedDoc — 매핑 불변식은 Rust 테스트로 이동) ·
`tstypes.ts` · virtualDocs/diskVirtuals/pendingVirtual와 그 캐시 정책 ·
toServiceOffset/fromServiceOffset/fromServiceSpan · probe 설치/직렬화 ·
`ttc.ts`의 runEmitMap/runEmitMapFileSync/ensureStdModule/stdModulePath.
`server.ts`는 LSP 표면 + tt 구조 계층 + 표시만 남는다.

### lifecycle

- **초기화**: initialize(능력 반환) → initialized. 엔진 세션은 첫 사용
  시 lazy 기동(구 getTsProject와 동일한 타이밍). 기동 시 std 실체화 +
  열린 문서 재동기화.
- **종료**: LSP 클라이언트가 죽으면 서버 프로세스가 죽고, `ttc --server`는
  stdin EOF로, 그 자식 tsgo들은 각 파이프 EOF/kill로 정리된다 — 계층별
  소유자가 자기 자식을 정리하는 사슬. 테스트는 `shutdownEngineServer()`로
  명시 종료.
- **실패 격리**: 요청 실패 = 그 요청의 빈 답 + 로그. 엔진 서버 부재 =
  기능 침묵(기존 "tsgo 없음"과 동일 UX) + tt 구조 기능 유지.


## Authored documents and projected operations (TASK-733, TASK-737)

Normal installed-mapper documents contain authored text at their source URI.
A private, versioned projection exchange supplies the exact contextual emission
for that source revision. The service publishes the entire graph atomically
before document notifications; unchanged source with a changed projection
replaces the TypeScript host to invalidate its content-keyed mapper cache.
Other sessions never share an exchange. Missing protocol acknowledgment is an
explicit error, and user configuration and installed packages remain unchanged.

Cross-file source targets already use authored coordinates, including declaration
maps. Only virtual `.tt.ts` and `.ttx.tsx` targets require inverse mapping.
Temporary generated probes use those virtual identities and restore the authored
document on success and error. Completion scope analysis always reads emitted
TypeScript and its projected cursor, independently of the request coordinates.
A member-completion answer requires the token grammar to identify a complete
receiver before the dot. A raw dot alone is insufficient: an unfinished tt
shorthand such as `value |> .` has no TypeScript receiver until a completion
probe lowers it. This distinction applies to scripts and modules, comments,
optional chains, template interpolations, and JSX text through the shared lexer
facts (TASK-738).
Emitter-owned declaration names and shared bindings supply mappings that raw
copied spans cannot express; shared edits expand to their authored occurrences.

Installed-mapper editor diagnostics use the native API on the same contextual projection graph,
including standard packages and host overlays. Per-file syntactic, semantic,
suggestion and enabled declaration diagnostics retain generated UTF-16 spans,
category, tags and related places. The engine applies its existing lowering
anchors and payload-list mappings before producing source ranges. This replaces
the historical LSP diagnostic route above, whose content-map conversion can
aggregate generated spans and lose provenance. CLI diagnostic collection is
unchanged. Unconfigured and foreign-mapper editor sessions retain their existing
virtual-file LSP arrangement and normalize its replies to the same projected
diagnostic contract.

The editor case `declarationMapAuthoredTarget` compares declaration-map and direct
navigation against a TypeScript twin. Genuine installed-mapper native tests cover
`.ttx`, spaced source roots, isolated unsaved sessions, contextual refresh,
completion scope, shared symbols, diagnostic provenance and protocol rejection.
