# 태스크 인덱스

이 파일은 이 저장소 모든 작업의 **단일 진실 소스**입니다.
모든 작업은 태스크 문서로 관리·기록되어야 합니다 — 규칙은 [`AGENTS.md`](../../AGENTS.md)의
"태스크 관리 규칙" 참조. 새 태스크는 [`TEMPLATE.md`](./TEMPLATE.md)로 만듭니다.

## 태스크 목록

| ID | 제목 | 상태 | 시작일 | 완료일 | 문서 |
|----|------|------|--------|--------|------|
| TASK-001 | 태스크 관리 체계 및 CLAUDE.md 구축 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-001](./TASK-001-task-system-and-claude-docs.md) |
| TASK-002 | transform.rs 모듈 분리 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-002](./TASK-002-transform-module-split.md) |
| TASK-003 | 포매팅 표준화 및 린트 게이트 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-003](./TASK-003-formatting-and-lint-gates.md) |
| TASK-004 | 패키지 메타데이터·라이선스·거버넌스 문서 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-004](./TASK-004-governance-and-metadata.md) |
| TASK-005 | CI 파이프라인 구축 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-005](./TASK-005-ci-pipeline.md) |
| TASK-006 | 태스크 기록 상세화 규칙 도입 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-006](./TASK-006-detailed-task-records.md) |
| TASK-007 | 라이브러리 수준 문서화 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-007](./TASK-007-library-level-docs.md) |
| TASK-008 | README 라이브러리 스타일 재작성 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-008](./TASK-008-library-style-readme.md) |
| TASK-009 | 레퍼런스 문서 사용자 관점 단순화 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-009](./TASK-009-user-facing-reference-simplify.md) |
| TASK-010 | swc 스타일 컴파일러 아키텍처 재구성 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-010](./TASK-010-swc-style-compiler-architecture.md) |
| TASK-011 | Option/Result 표준 라이브러리와 내장 enum 소진성 검사 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-011](./TASK-011-option-result-stdlib.md) |
| TASK-012 | try 문 — Rust 스타일 에러 전파 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-012](./TASK-012-try-error-propagation.md) |
| TASK-013 | 파이프라인 연산자 `\|>` 설계 제안 | 완료 | 2026-08-16 | 2026-08-16 | [TASK-013](./TASK-013-pipeline-operator-proposal.md) |
| TASK-014 | match or-패턴 (`A \| B => ...`) | 완료 | 2026-08-16 | 2026-08-16 | [TASK-014](./TASK-014-match-or-patterns.md) |
| TASK-015 | match 가드 (`패턴 if 조건 => ...`) | 완료 | 2026-08-16 | 2026-08-16 | [TASK-015](./TASK-015-match-guards.md) |
| TASK-016 | let-else 문 (`const Tag(x) = 식 else { ... };`) | 완료 | 2026-08-16 | 2026-08-16 | [TASK-016](./TASK-016-let-else.md) |
| TASK-017 | std 콤비네이터 확장 (zip/flatten/transpose/collect/fromPromise) | 완료 | 2026-08-16 | 2026-08-16 | [TASK-017](./TASK-017-std-combinators.md) |
| TASK-018 | VSCode 언어 서비스 (LSP 확장) | 완료 | 2026-08-16 | 2026-08-16 | [TASK-018](./TASK-018-vscode-language-service.md) |
| TASK-019 | 모듈 그래프 설계 제안 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-019](./TASK-019-module-graph-proposal.md) |
| TASK-020 | import 지정자 재작성 (모듈 그래프 1단계) | 완료 | 2026-08-17 | 2026-08-17 | [TASK-020](./TASK-020-import-specifier-rewrite.md) |
| TASK-021 | swc 스타일 렉서 도입 — 토큰 기반 파서 재구성 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-021](./TASK-021-lexer-token-parser.md) |
| TASK-022 | 선언 수집과 프로젝트 단위 소진성 검사 (모듈 그래프 2단계) | 완료 | 2026-08-17 | 2026-08-17 | [TASK-022](./TASK-022-project-exhaustiveness.md) |
| TASK-023 | 심볼 인터페이스와 언어 서버 크로스 파일 기능 (모듈 그래프 3단계) | 완료 | 2026-08-17 | 2026-08-17 | [TASK-023](./TASK-023-symbol-interface.md) |
| TASK-024 | 언어 서버 TS 위임 — rl 파일 전반의 심볼 이동 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-024](./TASK-024-ts-language-service-delegation.md) |
| TASK-025 | TS 위임 확장 — 자동완성·참조 찾기·이름 변경 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-025](./TASK-025-ts-completion-references-rename.md) |
| TASK-026 | 프로젝트 프론트엔드 역할 변경 설계 제안 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-026](./TASK-026-project-front-end.md) |
| TASK-027 | `--rewrite-imports ts` 모드 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-027](./TASK-027-rewrite-imports-ts-mode.md) |
| TASK-028 | TypeScript 사이드카 선언 설계 제안 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-028](./TASK-028-ts-sidecar-declarations.md) |
| TASK-029 | `rlc --sidecar` — 에디터 사이드카 생성 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-029](./TASK-029-sidecar-mode.md) |
| TASK-030 | 저장 시 사이드카 갱신 (언어 서버) | 완료 | 2026-08-17 | 2026-08-17 | [TASK-030](./TASK-030-sidecar-on-save.md) |
| TASK-031 | 사이드카가 소스 트리를 어지럽히지 않게 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-031](./TASK-031-sidecar-visibility.md) |
| TASK-032 | 사이드카를 별도 트리로 — 소스/출력 완전 분리 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-032](./TASK-032-sidecar-out-dir.md) |
| TASK-033 | vite-plugin-rl — 번들러가 `.rl`을 직접 읽는다 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-033](./TASK-033-vite-plugin.md) |
| TASK-034 | `rlc -w` — 감시 모드 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-034](./TASK-034-watch-mode.md) |
| TASK-035 | `@rl/std` — 표준 라이브러리 지정자와 자동 방출 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-035](./TASK-035-std-bare-specifier.md) |
| TASK-036 | 타입·빌드 파이프라인 통일 계획 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-036](./TASK-036-unified-type-build-plan.md) |
| TASK-037 | CLI 통일 — 기본 build 모드와 `--types` 파이프라인 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-037](./TASK-037-cli-unification.md) |
| TASK-038 | unplugin-rl — 번들러 어댑터 통합 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-038](./TASK-038-unplugin.md) |
| TASK-039 | 예제를 표준 라이브러리 정식 참조 방식으로 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-039](./TASK-039-examples-use-std-specifier.md) |
| TASK-040 | `--types`를 메모리 방출로 — 캐시 트리 제거 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-040](./TASK-040-in-memory-types.md) |
| TASK-041 | 레퍼런스 문서를 읽는 문서로 정리 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-041](./TASK-041-reference-docs-slimming.md) |
| TASK-042 | TS↔Rust 타입 추론 격차 분석과 rl 기능 제안 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-042](./TASK-042-type-inference-gaps-proposal.md) |
| TASK-043 | 파이프라인 연산자 `\|>` 구현 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-043](./TASK-043-pipeline-operator-impl.md) |
| TASK-044 | 튜플 match — 다중 스크루티니와 곱집합 소진성 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-044](./TASK-044-tuple-match.md) |
| TASK-045 | 중첩 패턴 — `Ok(value: Some(v))` | 완료 | 2026-08-17 | 2026-08-17 | [TASK-045](./TASK-045-nested-patterns.md) |
| TASK-046 | `if let` 문 — 조건부 값 추출 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-046](./TASK-046-if-let.md) |
| TASK-047 | 에디터 `.rl` 파일 아이콘 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-047](./TASK-047-file-icon.md) |
| TASK-048 | npm 패키징 — `npm install rl-lang`으로 rlc 설치 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-048](./TASK-048-npm-packaging.md) |
| TASK-049 | 버저닝 가이드 수립 (CLAUDE.md) | 완료 | 2026-08-17 | 2026-08-17 | [TASK-049](./TASK-049-versioning-guide.md) |
| TASK-050 | 방출 매핑 기반 TS 위임 — 컴파일 출력을 가상 문서로 | 완료 | 2026-08-17 | 2026-08-17 | [TASK-050](./TASK-050-emit-map-virtual-ts.md) |
| TASK-051 | TypeScript 7 릴리스로 인한 CI 복구 — `--types` 진단과 게이트 고정 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-051](./TASK-051-typescript-7-ci-fix.md) |
| TASK-052 | AI 코딩 도구용 rl 사용 가이드 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-052](./TASK-052-ai-usage-guide.md) |
| TASK-053 | AI 가이드 압축 — 파일 사이즈 최소화 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-053](./TASK-053-ai-guide-compression.md) |
| TASK-054 | AI 가이드 확장(설치·업데이트·워크플로)과 `rlc help` 주제별 헬프 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-054](./TASK-054-ai-guide-full-and-cli-help.md) |
| TASK-055 | 에디터에서 `Option`/`Result`·파이프라인이 `any`로 추론되는 문제 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-055](./TASK-055-editor-any-inference-fix.md) |
| TASK-056 | 대규모 코드베이스 대비 컴파일러 성능 개선 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-056](./TASK-056-large-codebase-performance.md) |
| TASK-057 | 타입 에러를 `.rl` 원본 위치로 — `--types` 위치 매핑과 에디터 TS 진단 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-057](./TASK-057-type-errors-at-source.md) |
| TASK-058 | 에디터 타입 진단 오탐 — lib.d.ts 없는 프로그램이 지어낸 `TS2488` | 완료 | 2026-08-18 | 2026-08-18 | [TASK-058](./TASK-058-editor-type-environment-guard.md) |
| TASK-059 | VSIX 패키징 검증 — TypeScript `lib*.d.ts` 누락 확정과 절차 문서화 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-059](./TASK-059-vsix-lib-packaging.md) |
| TASK-060 | 에디터 타입 진단이 워크스페이스 `tsconfig.json`을 반영할지 검토 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-060](./TASK-060-editor-tsconfig-adoption.md) |
| TASK-061 | 검증 안 된 lib 폴백 제거와 패키징 CI 게이트 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-061](./TASK-061-lib-fallback-trim-and-ci-guard.md) |
| TASK-062 | 표준 라이브러리 메서드가 자동완성에 안 나오는 문제 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-062](./TASK-062-editor-member-completion.md) |
| TASK-063 | `flow` — 함수 합성 (포인트프리 파이프라인) | 완료 | 2026-08-18 | 2026-08-18 | [TASK-063](./TASK-063-flow-composition.md) |
| TASK-064 | `result` 계산 블록 — Result 바인딩 `<-` | 완료 | 2026-08-18 | 2026-08-18 | [TASK-064](./TASK-064-result-computation-block.md) |
| TASK-065 | `Result` 타입 모델 개선 — `Ok<T>` / `Err<E>` 변종 타입 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-065](./TASK-065-result-variant-types.md) |
| TASK-066 | `Result` 에러 타입 합성 — `andThen`/`andThenP`의 유니언 누적 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-066](./TASK-066-result-error-union-composition.md) |
| TASK-067 | unplugin-rl 타입 선언 — 소비자의 `vite.config.ts` 타입 검사 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-067](./TASK-067-unplugin-type-declarations.md) |
| TASK-068 | AGENTS.md와 리터럴 패턴 설계 문서 편입 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-068](./TASK-068-agents-guide-and-literal-pattern-design.md) |
| TASK-069 | match 리터럴 패턴 — 문자열/숫자/불리언 | 완료 | 2026-08-18 | 2026-08-18 | [TASK-069](./TASK-069-match-literal-patterns.md) |
| TASK-070 | `val` — 변경 금지 바인딩 수식자 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-070](./TASK-070-val-binding-modifier.md) |
| TASK-071 | `val` 변경 메서드 판정을 타입 기반으로 — 이름 기준 오탐 제거 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-071](./TASK-071-val-typed-mutation.md) |
| TASK-072 | 에디터에 타입 기반 `val` 진단 노출 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-072](./TASK-072-val-typed-diagnostics-in-editor.md) |
| TASK-073 | TypeScript 네이티브 백엔드 — 단일 프로젝트 그래프 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-073](./TASK-073-typescript-native-backend.md) |
| TASK-074 | 에디터를 네이티브 백엔드로 — 사이드카 규약 통일 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-074](./TASK-074-editor-native-backend.md) |
| TASK-075 | `types_host.mjs` 제거 — 타입 경로 단일화 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-075](./TASK-075-retire-types-host.md) |
| TASK-076 | 증분 검사 — 서버를 살려 두고 스냅샷만 갱신 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-076](./TASK-076-incremental-native-check.md) |
| TASK-077 | 언어 서비스를 네이티브 백엔드로 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-077](./TASK-077-language-service-native.md) |
| TASK-078 | `result` 바인딩 선언 위치 emit-map | 완료 | 2026-08-19 | 2026-08-19 | [TASK-078](./TASK-078-result-binding-emit-map.md) |
| TASK-079 | tsgo native backend 전환 설계 문서 편입 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-079](./TASK-079-tsgo-backend-design-record.md) |
| TASK-080 | 구문이 도입하는 이름의 emit-map — `try`·패턴 바인딩 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-080](./TASK-080-binding-emit-map.md) |
| TASK-081 | let-else 발산 판정 — 객체 리터럴 반환 오탐 수정 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-081](./TASK-081-let-else-divergence-object-literal.md) |
| TASK-082 | TS7 semantic unification 제안서 검토와 개선 계획 확정 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-082](./TASK-082-ts7-semantic-unification-review.md) |
| TASK-083 | host 질의 batch화와 mutator 정책의 판정 시점 이동 — 동작 불변 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-083](./TASK-083-host-batch-and-mutator-policy.md) |
| TASK-084 | 큰 프로젝트에서의 host 스케일 — 응답 파이프 데드락 수정과 공유 타입 메모이제이션 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-084](./TASK-084-host-large-project-scale.md) |
| TASK-085 | call-capability 검사의 callee를 symbol identity로 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-085](./TASK-085-callee-symbol-pairing.md) |
| TASK-086 | Project/Snapshot 기반 Language Engine 아키텍처 재구성 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-086](./TASK-086-engine-architecture.md) |
| TASK-087 | LSP 재설계 — 엔진 어댑터화와 TsgoProject 제거 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-087](./TASK-087-lsp-engine-adapter.md) |
| TASK-088 | CI native 테스트 guard 개수 갱신 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-088](./TASK-088-ci-native-guard-count.md) |
| TASK-089 | 에디터 TS 진단의 glue 위치 보정 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-089](./TASK-089-editor-diagnostic-glue-fallback.md) |
| TASK-090 | 로컬 개발 setup — `scripts/setup`과 toolchain 자동 연결 | 완료 | 2026-08-19 | 2026-08-19 | [TASK-090](./TASK-090-local-dev-setup.md) |
| TASK-091 | 에디터 typed 진단 지연 단축 — debounce 축소와 예약 위치 이동 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-091](./TASK-091-editor-typed-check-latency.md) |
| TASK-092 | VS Code 하이라이팅 재구축 — TS 문법 전체 확장 생성 파이프라인 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-092](./TASK-092-vscode-grammar-full-extension.md) |
| TASK-093 | 엔진 semantic tokens — 파서 소유 분류를 LSP 표준으로 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-093](./TASK-093-semantic-tokens.md) |
| TASK-094 | 마크다운 코드 펜스 rl 하이라이팅 — injection 문법 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-094](./TASK-094-markdown-fence-highlighting.md) |
| TASK-095 | 펜스 injection을 MDX로 확장 — Svelte 확장과 동등하게 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-095](./TASK-095-mdx-fence-injection.md) |
| TASK-096 | match 구조 개선 — typed pattern analysis (MatchAnalysis) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-096](./TASK-096-match-typed-pattern-analysis.md) |
| TASK-097 | sema 소진성을 MatchAnalysis 위로 — coverage 단일 원천 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-097](./TASK-097-exhaustiveness-on-match-analysis.md) |
| TASK-098 | 폴백 타입의 한계 실측 — nested·tuple·제네릭 인스턴스화 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-098](./TASK-098-fallback-type-instantiation-survey.md) |
| TASK-099 | 기록 위생 — INDEX 상태 정합성과 미등록 후속 등록 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-099](./TASK-099-records-hygiene.md) |
| TASK-100 | TS enum을 scrutinee로 쓴 `match`를 rl 진단으로 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-100](./TASK-100-ts-enum-match-diagnostic.md) |
| TASK-101 | rl 구문의 Rust 수준 분석 격차 검토와 개선 계획 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-101](./TASK-101-rust-parity-review.md) |
| TASK-102 | 패턴 사이트 일반화와 이름 해석 진단 (P1+P2) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-102](./TASK-102-pattern-sites-and-resolution.md) |
| TASK-103 | 소진성을 usefulness 알고리즘으로 (P5) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-103](./TASK-103-usefulness-exhaustiveness.md) |
| TASK-104 | 진단 앵커와 진단 번역 (P4 계층 1·3) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-104](./TASK-104-diagnostic-anchors-and-translation.md) |
| TASK-105 | rl 이름의 semantic 표면을 엔진으로 (P3 1/2) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-105](./TASK-105-rl-name-surface.md) |
| TASK-106 | 패턴 자리 자동완성 (P3 2/2) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-106](./TASK-106-pattern-completions.md) |
| TASK-107 | 에디터가 엔진의 rl 표면을 쓴다 (P3 3/3) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-107](./TASK-107-editor-adopts-engine-surface.md) |
| TASK-108 | typed 소진성도 usefulness 위로 (P4 계층 2, 1/2) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-108](./TASK-108-typed-coverage-on-usefulness.md) |
| TASK-109 | 중첩 열의 알파벳을 체커에게 묻는다 (P4 계층 2, 2/2) | 완료 | 2026-08-20 | 2026-08-20 | [TASK-109](./TASK-109-payload-alphabet-query.md) |
| TASK-110 | witness를 붙여 넣을 수 있는 패턴으로 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-110](./TASK-110-pasteable-witnesses.md) |
| TASK-111 | 튜플 match의 typed 소진성 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-111](./TASK-111-typed-tuple-coverage.md) |
| TASK-112 | 키워드를 빠뜨린 `result` 바인딩 진단 | 완료 | 2026-08-20 | 2026-08-20 | [TASK-112](./TASK-112-result-missing-keyword.md) |
| TASK-113 | 도달 불가 arm을 에디터 힌트로 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-113](./TASK-113-unreachable-arm-hints.md) |
| TASK-114 | GAP-6 기록 정정 — 중첩 내부 소진성 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-114](./TASK-114-parity-gap6-correction.md) |
| TASK-115 | CI 복구 — 새 clippy 린트와 테스트 개수 guard | 완료 | 2026-08-21 | 2026-08-21 | [TASK-115](./TASK-115-ci-green.md) |
| TASK-116 | 진단을 정확한 구문 범위로 — 스팬 있는 에러 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-116](./TASK-116-diagnostic-spans.md) |
| TASK-117 | 한 파일의 rl 에러를 여러 개 보고한다 (문제 기록) | 완료 | — | 2026-08-21 | [TASK-117](./TASK-117-multiple-rl-diagnostics.md) |
| TASK-118 | 타입 에러 문안에서 구조적 타입을 선언 이름으로 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-118](./TASK-118-named-error-types-in-messages.md) |
| TASK-119 | 컴파일러 중심부 전환 설계 (umbrella) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-119](./TASK-119-compiler-core-design.md) |
| TASK-120 | 구조화 다중 진단 — Phase 0 (TASK-117 흡수) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-120](./TASK-120-structured-diagnostics.md) |
| TASK-121 | HIR 기반 — Phase 1 (ID 체계, arena, lowering, source map) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-121](./TASK-121-hir-foundation.md) |
| TASK-122 | 선언 수집과 이름 해석 — Phase 2 (resolve) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-122](./TASK-122-name-resolution.md) |
| TASK-123 | 이름 해석의 단일화 — analysis가 resolver를 소비 (Phase 3 1/2) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-123](./TASK-123-resolver-owns-names.md) |
| TASK-124 | typed facts의 경계 확정 — 백엔드 실패 강등 (Phase 4) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-124](./TASK-124-typed-facts-degradation.md) |
| TASK-125 | flow IR — let-else 발산을 제어 흐름으로 (Phase 5 1/n) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-125](./TASK-125-flow-ir.md) |
| TASK-126 | cross-snapshot semantic cache와 의존성 무효화 (Phase 6 1/n) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-126](./TASK-126-semantic-cache.md) |
| TASK-127 | 서버 declarations 표면 — 에디터 shadow 대체 재료 (D6 1/2) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-127](./TASK-127-declarations-surface.md) |
| TASK-128 | 에디터가 declarations를 소비, shadow 삭제 (D6 2/2) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-128](./TASK-128-editor-consumes-declarations.md) |
| TASK-129 | Table 구축을 resolver 위로 (Phase 3 2/2, D5 종결) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-129](./TASK-129-table-from-resolver.md) |
| TASK-130 | 에디터 semantic API가 semantic cache를 소비 (Phase 6 2/n) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-130](./TASK-130-editor-consumes-semantic-cache.md) |
| TASK-131 | try·let-else 배치를 flow 사실로 (Phase 5 2/n) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-131](./TASK-131-try-placement-on-flow.md) |
| TASK-132 | result 바인딩의 early-return 범위 확정 (Phase 5 3/n) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-132](./TASK-132-result-binding-scope.md) |
| TASK-133 | let-else·`if let`의 or-패턴 (GAP-6 마지막 항목) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-133](./TASK-133-or-patterns-in-let-else-if-let.md) |
| TASK-134 | `if let` 배치도 flow 사실로 (TASK-131 잔여) | 완료 | 2026-08-21 | 2026-08-21 | [TASK-134](./TASK-134-if-let-placement-on-flow.md) |
| TASK-135 | 인라인 문맥의 배치 상속 (Place) + verify 원인-결과 억제 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-135](./TASK-135-inline-context-inheritance.md) |
| TASK-136 | codegen 회복 출력 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-136](./TASK-136-codegen-recovery-output.md) |
| TASK-137 | 에디터 타입 진단 투영 가드 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-137](./TASK-137-editor-diagnostic-projection-guard.md) |
| TASK-138 | Snapshot 부분 실패 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-138](./TASK-138-snapshot-partial-failure.md) |
| TASK-139 | 파서 Claim 커밋 모델 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-139](./TASK-139-parser-claim-model.md) |
| TASK-140 | 진단 병합과 원본 이름 보존 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-140](./TASK-140-diagnostic-merge.md) |
| TASK-141 | codex 브랜치 정밀 진단 이식 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-141](./TASK-141-port-codex-diagnostics.md) |
| TASK-142 | 오류 구문 단위 typed projection 복구 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-142](./TASK-142-local-projection-recovery.md) |
| TASK-143 | 에디터가 typed recovery projection을 공유 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-143](./TASK-143-editor-recovery-projection.md) |
| TASK-144 | 구조화된 타입 진단과 공통 렌더링 | 완료 | 2026-08-21 | 2026-08-21 | [TASK-144](./TASK-144-structured-type-diagnostics.md) |
| TASK-145 | 타입 진단 범위의 구문 anchor 폴백 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-145](./TASK-145-diagnostic-range-fallback.md) |
| TASK-146 | 에디터 잠정 진단의 원인 소유권 정리 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-146](./TASK-146-editor-provisional-diagnostic-ownership.md) |
| TASK-147 | semantic 패턴 진단의 완전한 primary span | 완료 | 2026-08-22 | 2026-08-22 | [TASK-147](./TASK-147-semantic-pattern-primary-spans.md) |
| TASK-148 | README 전면 개편과 언어 스펙 문서 정리 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-148](./TASK-148-readme-rework.md) |
| TASK-149 | 공식 GitHub Pages 홈페이지 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-149](./TASK-149-official-github-pages.md) |
| TASK-150 | 전체 rl 구문의 Lowered IR 아키텍처 전환 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-150](./TASK-150-lowered-ir-architecture.md) |
| TASK-151 | Core IR backend 의미 판단 제거 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-151](./TASK-151-core-ir-backend-boundary.md) |
| TASK-152 | TanStack Start 기반 공식 홈페이지와 rl 하이라이팅 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-152](./TASK-152-tanstack-start-website.md) |
| TASK-153 | 홈페이지 오버뷰 조합 예제 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-153](./TASK-153-overview-composed-example.md) |
| TASK-154 | SWC 전체 프로그램 lowering 아키텍처 설계 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-154](./TASK-154-swc-program-lowering-architecture.md) |
| TASK-155 | SWC ProgramSyntax shadow 계층 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-155](./TASK-155-swc-program-syntax-shadow.md) |
| TASK-156 | SWC 평가 문맥 프로토콜 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-156](./TASK-156-swc-evaluation-context.md) |
| TASK-157 | shadow Evaluation IR과 CFG validator | 완료 | 2026-08-22 | 2026-08-22 | [TASK-157](./TASK-157-shadow-evaluation-ir.md) |
| TASK-158 | source-preserving target과 printer | 완료 | 2026-08-22 | 2026-08-22 | [TASK-158](./TASK-158-source-preserving-target.md) |
| TASK-159 | 값 continuation과 direct-return lowering (Phase 4 1/n) | 완료 | 2026-08-22 | 2026-08-22 | [TASK-159](./TASK-159-value-continuation-direct-return.md) |
| TASK-160 | SWC whole-owner 기반 RL→TS 최적 lowering | 완료 | 2026-08-22 | 2026-08-24 | [TASK-160](./TASK-160-whole-owner-ast-lowering.md) |
| TASK-161 | SWC와 TypeScript 7 책임 경계 주석 | 완료 | 2026-08-22 | 2026-08-22 | [TASK-161](./TASK-161-swc-ts7-responsibility-comments.md) |
| TASK-162 | 사용된 표준 라이브러리 멤버만 방출 | 완료 | 2026-08-22 | 2026-08-23 | [TASK-162](./TASK-162-stdlib-member-pruning.md) |
| TASK-163 | `.rlx` — TSX 위의 rl 문법과 React 도구 체인 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-163](./TASK-163-rlx-tsx-support.md) |
| TASK-164 | 웹사이트 `.rlx` React 가이드 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-164](./TASK-164-website-rlx-guide.md) |
| TASK-165 | `.rlx` 에디터 기능 parity | 완료 | 2026-08-23 | 2026-08-23 | [TASK-165](./TASK-165-rlx-editor-parity.md) |
| TASK-166 | 에디터 파일 아이콘을 웹사이트 로고로 통일 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-166](./TASK-166-editor-file-icon-refresh.md) |
| TASK-167 | 프로젝트 설치 CLI와 통합 가이드 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-167](./TASK-167-project-installer-and-guides.md) |
| TASK-168 | README와 웹사이트 개발 단계 안내 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-168](./TASK-168-development-status-notice.md) |
| TASK-169 | rl을 tt로 전면 개명 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-169](./TASK-169-rename-rl-to-tt.md) |
| TASK-170 | 로컬 저장소와 Git 원격을 tt로 전환 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-170](./TASK-170-local-repository-rename.md) |
| TASK-171 | TT 로고 자산 교정 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-171](./TASK-171-correct-tt-logo-assets.md) |
| TASK-172 | flow CFG 완성 — 모든 TypeScript 문 형태의 정확한 발산 판정 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-172](./TASK-172-complete-flow-cfg.md) |
| TASK-173 | tt 구문의 발산 판정 — flow의 마지막 근사 제거 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-173](./TASK-173-tt-construct-divergence.md) |
| TASK-174 | 웹사이트 문구 정확성 전면 점검 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-174](./TASK-174-website-copy-accuracy.md) |
| TASK-175 | npm·VS Code 개발 버전 자동 배포 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-175](./TASK-175-dev-registry-publishing.md) |
| TASK-176 | VS Code 개발 확장을 GitHub Release로 배포 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-176](./TASK-176-github-vsix-dev-releases.md) |
| TASK-177 | 버전 채널 기반 자동 배포 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-177](./TASK-177-version-routed-releases.md) |
| TASK-178 | Windows npm 플랫폼 패키지 이름 변경 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-178](./TASK-178-rename-windows-npm-package.md) |
| TASK-179 | release 0.3.0-dev.1 | 취소 | 2026-08-23 | 2026-08-23 | [TASK-179](./TASK-179-release-0.3.0-dev.1.md) |
| TASK-180 | malformed projection의 codegen 진입 차단 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-180](./TASK-180-lsp-test-notification-race.md) |
| TASK-181 | release 0.3.0-dev.2 | 취소 | 2026-08-23 | 2026-08-23 | [TASK-181](./TASK-181-release-0.3.0-dev.2.md) |
| TASK-182 | Windows npm 패키지의 고유 이름 적용 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-182-unique-windows-npm-package.md](./TASK-182-unique-windows-npm-package.md) |
| TASK-183 | release 0.3.0-dev.3 | 취소 | 2026-08-23 | 2026-08-23 | [TASK-183-release-0.3.0-dev.3.md](./TASK-183-release-0.3.0-dev.3.md) |
| TASK-184 | npm publish 로컬 경로 명시 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-184-explicit-npm-publish-paths.md](./TASK-184-explicit-npm-publish-paths.md) |
| TASK-185 | release 0.3.0-dev.4 | 취소 | 2026-08-23 | 2026-08-23 | [TASK-185-release-0.3.0-dev.4.md](./TASK-185-release-0.3.0-dev.4.md) |
| TASK-186 | npm 패키지를 `@load28` 스코프로 통일 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-186-unique-user-package-names.md](./TASK-186-unique-user-package-names.md) |
| TASK-187 | release 0.3.0-dev.5 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-187-release-0.3.0-dev.5.md](./TASK-187-release-0.3.0-dev.5.md) |
| TASK-188 | 설치 문서 역할 분리와 typescript-go 소스 연동 안내 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-188-installation-document-boundaries.md](./TASK-188-installation-document-boundaries.md) |
| TASK-189 | GitHub VSIX 확장 설치 안내 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-189-github-vsix-installation-guide.md](./TASK-189-github-vsix-installation-guide.md) |
| TASK-190 | 수동 설치의 typescript-go 선행 조건 명시 | 완료 | 2026-08-23 | 2026-08-23 | [TASK-190-manual-install-tsgo-prerequisite.md](./TASK-190-manual-install-tsgo-prerequisite.md) |
| TASK-191 | 설치 페이지 셸 명령어 하이라이팅 | 완료 | 2026-08-23 | 2026-08-24 | [TASK-191-install-section-shell-highlighting.md](./TASK-191-install-section-shell-highlighting.md) |
| TASK-192 | 소비자 설치를 소스 빌드 tsgo로 단일화 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-192-source-only-tsgo-consumer-setup.md](./TASK-192-source-only-tsgo-consumer-setup.md) |
| TASK-193 | release 0.3.0-dev.6 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-193-release-0.3.0-dev.6.md](./TASK-193-release-0.3.0-dev.6.md) |
| TASK-194 | projection parse 실패의 원인 분류 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-194-projection-parse-source-cause.md](./TASK-194-projection-parse-source-cause.md) |
| TASK-195 | tt 제작 동기 글 (영문·한글) | 완료 | 2026-08-24 | 2026-08-24 | [TASK-195-motivation-essay.md](./TASK-195-motivation-essay.md) |
| TASK-196 | 웹사이트 배경 글 페이지 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-196-website-background-essay.md](./TASK-196-website-background-essay.md) |
| TASK-197 | tt 제작 동기 글 한글판 문장 개정 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-197-korean-essay-rewrite.md](./TASK-197-korean-essay-rewrite.md) |
| TASK-198 | 방출 코드 가독성 — 레이아웃 계층과 그룹핑 규칙 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-198-generated-code-layout.md](./TASK-198-generated-code-layout.md) |
| TASK-199 | block arm의 도달 불가능한 폴스루 제거 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-199-unreachable-arm-fallthrough.md](./TASK-199-unreachable-arm-fallthrough.md) |
| TASK-200 | 일반 compile 출력용 표준 source map | 완료 | 2026-08-24 | 2026-08-24 | [TASK-200-standard-source-map.md](./TASK-200-standard-source-map.md) |
| TASK-201 | 로컬 재설치와 tour 패키지 갱신 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-201-local-reinstall-and-tour-package-refresh.md](./TASK-201-local-reinstall-and-tour-package-refresh.md) |
| TASK-202 | 에디터 진단의 세대 단위 원자적 발행 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-202-editor-diagnostic-generations.md](./TASK-202-editor-diagnostic-generations.md) |
| TASK-203 | TASK-202 로컬 개발 환경 재설치 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-203-reinstall-after-diagnostic-fix.md](./TASK-203-reinstall-after-diagnostic-fix.md) |
| TASK-204 | VS Code 전체 도구 체인 테스트 실패 조사 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-204](./TASK-204-vscode-full-toolchain-test-failures.md) |
| TASK-205 | VS Code 전체 도구 체인 테스트 복구 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-205](./TASK-205-vscode-full-toolchain-test-fixes.md) |
| TASK-206 | setup의 Cargo 전체 정리와 tsgo 자식 환경 주입 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-206](./TASK-206-setup-clean-cargo-builds.md) |
| TASK-207 | TASK-205 로컬 개발 환경 재설치 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-207](./TASK-207-reinstall-after-task-205.md) |
| TASK-208 | 설치 작업을 태스크 관리에서 제외 | 완료 | 2026-08-24 | 2026-08-24 | [TASK-208](./TASK-208-exclude-installation-from-task-tracking.md) |
| TASK-209 | output verify의 문자열 기반 tt 구문 추정 제거 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-209](./TASK-209-structured-unclaimed-tt-candidates.md) |
| TASK-210 | 잔여 아키텍처·codegen 개선 묶음 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-210](./TASK-210-deferred-architecture-and-codegen-cleanup.md) |
| TASK-211 | AI 에이전트의 로컬 개발 환경 탐색 표준화 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-211](./TASK-211-agent-local-setup-discovery.md) |
| TASK-212 | 파이프 헬퍼의 전역 스크립트 충돌 제거 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-212](./TASK-212-pipeline-helper-global-collision.md) |
| TASK-213 | 진단 표현 계층 — 렌더러, 코드 노출, 구조화된 제안 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-213](./TASK-213-diagnostic-presentation.md) |
| TASK-214 | 패닉 안전망 — 컴파일러 버그를 버그로 보고 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-214](./TASK-214-panic-safety-net.md) |
| TASK-215 | 스냅샷 픽스처 — 방출과 진단 전체 고정 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-215](./TASK-215-snapshot-fixtures.md) |
| TASK-216 | exhaustiveness 수정을 컴파일러 저작 편집으로 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-216](./TASK-216-compiler-authored-arm-edits.md) |
| TASK-217 | VS Code 확장 completion 테스트 불안정성 조사 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-217](./TASK-217-completion-test-instability.md) |
| TASK-218 | 남은 규칙의 수정 조언을 Suggestion으로 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-218](./TASK-218-suggestions-for-remaining-rules.md) |
| TASK-219 | 방출 코드 가독성 — 블록 암 들여쓰기와 런타임 import 위치 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-219](./TASK-219-generated-code-readability.md) |
| TASK-220 | 진단 렌더러의 ANSI 색상 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-220](./TASK-220-diagnostic-colour.md) |
| TASK-221 | unwrap/expect 감사 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-221](./TASK-221-panic-surface-audit.md) |
| TASK-222 | 부하 시 integration 스위트의 간헐적 실패 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-222](./TASK-222-integration-suite-flakiness.md) |
| TASK-223 | 실세계 코퍼스 차등 테스트와 퍼징 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-223](./TASK-223-corpus-and-fuzzing.md) |
| TASK-224 | 커버리지 측정과 게이트 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-224](./TASK-224-coverage-gate.md) |
| TASK-225 | 성능 벤치마크와 회귀 게이트 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-225](./TASK-225-performance-benchmarks.md) |
| TASK-226 | 로컬과 CI의 Rust 툴체인 격차 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-226](./TASK-226-local-ci-toolchain-parity.md) |
| TASK-227 | CI를 로컬 실행으로 옮기고 GitHub 실행은 수동으로 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-227](./TASK-227-local-only-ci.md) |
| TASK-228 | 부분 스냅샷에서 정상 파일의 tt 진단이 사라짐 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-228](./TASK-228-partial-snapshot-diagnostics.md) |
| TASK-229 | 바인딩 이름 `match`가 tt match로 오인된다 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-229](./TASK-229-match-claimed-as-a-binding-name.md) |
| TASK-230 | release 0.3.0-dev.7 | 완료 | 2026-08-25 | 2026-08-25 | [TASK-230](./TASK-230-release-0.3.0-dev.7.md) |
| TASK-231 | 수동 릴리스 브랜치 기반 Dev·Production 배포 | 완료 | 2026-08-25 | — | [TASK-231](./TASK-231-manual-release-branches.md) |
| TASK-232 | Dev 스탬프 이후 create-tt 채널 테스트 정합성 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-232](./TASK-232-create-tt-release-channel-test.md) |
| TASK-233 | 작업 브랜치 기반 릴리스 계약 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-233](./TASK-233-work-branch-release-contract.md) |
| TASK-234 | TypeScript 방식의 개발·릴리스 모델 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-234](./TASK-234-typescript-release-model.md) |
| TASK-235 | Beta 없는 RC 중심 릴리스 흐름 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-235](./TASK-235-rc-first-release-model.md) |
| TASK-236 | VS Code와 tsgo CI 통합 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-236](./TASK-236-unify-vscode-tsgo-ci.md) |
| TASK-237 | 릴리스 산출물 버전 핫픽스 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-237](./TASK-237-release-artifact-version-hotfix.md) |
| TASK-238 | 전용 GitHub App 기반 릴리스 push | 완료 | 2026-08-26 | 2026-08-26 | [TASK-238](./TASK-238-release-github-app-identity.md) |
| TASK-239 | 릴리스 게시 Environment 승인 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-239](./TASK-239-release-environment-approval.md) |
| TASK-240 | TypeScript 릴리스 명령과 Beta 단계 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-240](./TASK-240-typescript-release-commands.md) |
| TASK-241 | TypeScript 수준 릴리스 운영 가이드 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-241](./TASK-241-typescript-release-guide.md) |
| TASK-242 | 홈페이지 릴리스 가이드 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-242](./TASK-242-website-release-guide.md) |
| TASK-243 | 홈페이지 릴리스 가이드 전용 화면 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-243](./TASK-243-website-release-page.md) |
| TASK-244 | GitHub Discussion 숙의 봇 | 완료 | 2026-08-26 | 2026-08-26 | [TASK-244](./TASK-244-github-deliberation-bots.md) |
| TASK-245 | `variant` 기반 tt 태그드 유니언 선언 | 완료 | 2026-08-26 | 2026-08-27 | [TASK-245](./TASK-245-variant-declarations.md) |
| TASK-246 | GitHub Discussion·PR 숙의 봇 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-246](./TASK-246-pr-review-deliberation.md) |
| TASK-247 | 공식 홈페이지 Google Analytics | 완료 | 2026-08-27 | 2026-08-27 | [TASK-247](./TASK-247-google-analytics.md) |
| TASK-248 | 공식 홈페이지 `variant` 전환 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-248](./TASK-248-website-variant-content.md) |
| TASK-249 | 비태스크 파일 `variant` 계약 정합성 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-249](./TASK-249-variant-contract-cleanup.md) |
| TASK-250 | 파이프라인 optional postfix step — 구조화 tail과 평가 계약 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-250](./TASK-250-optional-postfix-pipeline.md) |
| TASK-251 | TypeScript 방식의 고유한 Nightly 버전 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-251](./TASK-251-unique-nightly-versions.md) |
| TASK-252 | Stable 0.3 사용자 설치 가이드 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-252](./TASK-252-stable-0.3-user-guide.md) |
| TASK-253 | main 수동 Nightly dispatch | 완료 | 2026-08-27 | 2026-08-27 | [TASK-253](./TASK-253-manual-nightly-dispatch.md) |
| TASK-254 | 릴리스 smoke test의 variant 전환 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-254](./TASK-254-release-smoke-variant.md) |
| TASK-255 | 설치된 패키지만으로 동작하는 에디터 툴체인 해석 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-255](./TASK-255-installed-toolchain-resolution.md) |
| TASK-256 | TypeScript는 프로젝트가 설치한 npm 패키지 하나로 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-256](./TASK-256-typescript-from-npm-only.md) |
| TASK-257 | TypeScript content mapper 통합 — 사이드카 없는 `.tt` import | 완료 | 2026-08-27 | 2026-08-27 | [TASK-257](./TASK-257-typescript-content-mapper.md) |
| TASK-258 | TypeScript 프리뷰 확장 VSIX를 릴리스에 동봉 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-258](./TASK-258-ts-preview-vsix.md) |
| TASK-259 | 프리뷰 확장을 업스트림 ID로 배포 | 완료 | 2026-08-27 | 2026-08-27 | [TASK-259](./TASK-259-upstream-extension-id.md) |
| TASK-260 | 설치 가이드를 나이틀리(next) 기준으로 | 완료 | 2026-08-28 | 2026-08-28 | [TASK-260](./TASK-260-nightly-install-docs.md) |
| TASK-261 | 온보딩 문서에서 내부 변경 이력 제거 | 완료 | 2026-08-28 | 2026-08-28 | [TASK-261](./TASK-261-focus-onboarding-docs.md) |
| TASK-262 | Require English documentation | Complete | 2026-08-28 | 2026-08-28 | [TASK-262](./TASK-262-english-documentation-policy.md) |
| TASK-263 | Pipeline diagnostics name the rejecting step | Complete | 2026-08-28 | 2026-08-28 | [TASK-263](./TASK-263-pipeline-step-diagnostics.md) |
| TASK-264 | Rust-style labeled diagnostics (secondary spans) | Complete | 2026-08-28 | 2026-08-28 | [TASK-264](./TASK-264-rust-style-labeled-diagnostics.md) |
| TASK-265 | PR #85 review fixes — step-anchor gating and typed-path labels | Complete | 2026-08-28 | 2026-08-28 | [TASK-265](./TASK-265-pr85-review-fixes.md) |
| TASK-266 | Diagnose fields of imported variants in every compiler path | Complete | 2026-08-28 | 2026-08-28 | [TASK-266](./TASK-266-imported-variant-field-diagnostics.md) |
| TASK-267 | Preserve typed exhaustiveness when pattern diagnostics are reportable | Complete | 2026-08-28 | 2026-08-28 | [TASK-267](./TASK-267-pattern-resolution-suppression.md) |
| TASK-268 | Diagnose unknown cases independently of wildcard coverage | Complete | 2026-08-28 | 2026-08-28 | [TASK-268](./TASK-268-wildcard-independent-case-resolution.md) |
| TASK-269 | Respect tsconfig source boundaries and surface backend failures | Complete | 2026-08-28 | 2026-08-28 | [TASK-269](./TASK-269-typed-project-boundaries.md) |
| TASK-270 | Render nested pattern errors in source vocabulary | Complete | 2026-08-28 | 2026-08-28 | [TASK-270](./TASK-270-nested-pattern-diagnostics.md) |
| TASK-271 | Diagnose deep expression `try` placement before verification | Complete | 2026-08-28 | 2026-08-28 | [TASK-271](./TASK-271-deep-try-placement.md) |
| TASK-272 | Point malformed `result` tails at the trailing semicolon | Complete | 2026-08-28 | 2026-08-28 | [TASK-272](./TASK-272-result-tail-semicolon.md) |
| TASK-273 | Suppress checker cascades owned by proven tt errors | Complete | 2026-08-28 | 2026-08-28 | [TASK-273](./TASK-273-owned-checker-cascades.md) |
| TASK-274 | Show the top-level `contentMappers` configuration shape | Complete | 2026-08-28 | 2026-08-28 | [TASK-274](./TASK-274-content-mapper-documentation.md) |
| TASK-275 | Prove variant ownership and preserve typed project boundaries | Complete | 2026-08-29 | 2026-08-29 | [TASK-275](./TASK-275-structural-pattern-ownership.md) |
| TASK-276 | Preserve typed membership for blocked configured files | Complete | 2026-08-29 | 2026-08-29 | [TASK-276](./TASK-276-blocked-file-typed-membership.md) |
| TASK-277 | Diagnose ambiguous result tails without unsafe edits | Complete | 2026-08-29 | 2026-08-29 | [TASK-277](./TASK-277-result-missing-value-diagnostic.md) |
| TASK-278 | Align resolver documentation with structural ownership | Complete | 2026-08-29 | 2026-08-29 | [TASK-278](./TASK-278-resolver-contract-documentation.md) |
| TASK-279 | Bound misplaced try recovery at ternary branches | Complete | 2026-08-29 | 2026-08-29 | [TASK-279](./TASK-279-ternary-try-recovery-span.md) |
| TASK-280 | Lower `try` as an expression through the host evaluation protocol | Complete | 2026-08-29 | 2026-08-29 | [TASK-280](./TASK-280-expression-try.md) |
| TASK-281 | Record the ratified `try`/`result` scopes consensus | Complete | 2026-08-29 | 2026-08-29 | [TASK-281](./TASK-281-try-result-scopes-consensus.md) |
| TASK-282 | P0: Preserve the planner's existing failure return | Complete | 2026-08-29 | 2026-08-29 | [TASK-282](./TASK-282-planner-failure-return.md) |
| TASK-283 | P1: Close host projection and source-preservation crashes | Complete | 2026-08-29 | 2026-08-30 | [TASK-283](./TASK-283-host-projection-crashes.md) |
| TASK-284 | P2: Repair expression-boundary Result hosting | Complete | 2026-08-30 | 2026-08-30 | [TASK-284](./TASK-284-expression-boundary-result-hosting.md) |
| TASK-285 | P3: Repair concise-arrow propagation | Complete | 2026-08-30 | 2026-08-30 | [TASK-285](./TASK-285-concise-arrow-propagation.md) |
| TASK-286 | P4: Reject unsound function targets | Complete | 2026-08-30 | 2026-08-30 | [TASK-286](./TASK-286-unsound-function-targets.md) |
| TASK-287 | P5: Close shipped claimer gaps | Complete | 2026-08-30 | `TASK-287: close shipped claimer gaps` | [TASK-287](./TASK-287-shipped-claimer-gaps.md) |
| TASK-288 | P6: Preserve placement reasons | Complete | 2026-08-30 | `TASK-288: preserve placement reasons` | [TASK-288](./TASK-288-preserve-placement-reasons.md) |
| TASK-289 | P-matrix: Prerequisite placement matrix gate | Complete | 2026-08-30 | `TASK-289: add placement matrix gate` | [TASK-289](./TASK-289-placement-matrix-gate.md) |
| TASK-290 | M0: Freeze the one-release crossing migration | Complete | 2026-08-30 | See git history | [TASK-290](./TASK-290-crossing-migration-diagnostic.md) |
| TASK-291 | L0: Repair Result completion in both existing printers | Complete | 2026-08-30 | See git history | [TASK-291](./TASK-291-result-completion-printers.md) |
| TASK-292 | L1: Add scope and completion identity | Complete | 2026-08-30 | See git history | [TASK-292](./TASK-292-result-scope-identity.md) |
| TASK-293 | L2: Cut over syntax and nearest-scope propagation | Complete | 2026-08-30 | See git history | [TASK-293](./TASK-293-nearest-scope-cutover.md) |
| TASK-294 | L3: Add control-flow and use diagnostics | Complete | 2026-08-30 | See git history | [TASK-294](./TASK-294-result-flow-diagnostics.md) |
| TASK-295 | L4: Remove `<-` and the old tail surface | Complete | 2026-08-30 | See git history | [TASK-295](./TASK-295-remove-result-bind.md) |
| TASK-296 | L5: Add typed nested-Result diagnostics | Complete | 2026-08-30 | See git history | [TASK-296](./TASK-296-typed-nested-result.md) |
| TASK-297 | L6: Complete public documentation and release gates | Complete | 2026-08-30 | See git history | [TASK-297](./TASK-297-try-result-docs-and-gates.md) |
| TASK-298 | Remove pre-1.0 Result migration compatibility | Complete | 2026-08-30 | 2026-08-30 | [TASK-298](./TASK-298-remove-result-migration.md) |
| TASK-299 | Close Result scope review gaps | Complete | 2026-08-30 | 2026-08-30 | [TASK-299](./TASK-299-close-result-review-gaps.md) |
| TASK-300 | Refresh Result syntax across user surfaces | Complete | 2026-08-30 | 2026-08-30 | [TASK-300](./TASK-300-refresh-result-user-surfaces.md) |
| TASK-301 | Add structural `is` patterns and remove match expression closures | Complete | 2026-08-30 | 2026-08-30 | [TASK-301](./TASK-301-is-pattern-match.md) |
| TASK-302 | Use a collision-free label for Result exits | Complete | 2026-08-30 | `TASK-302: repair Result completion defects` | [TASK-302](./TASK-302-collision-free-result-exits.md) |
| TASK-303 | Preserve statement-position match inside Result blocks | Complete | 2026-08-30 | `TASK-302: repair Result completion defects` | [TASK-303](./TASK-303-statement-match-preservation.md) |
| TASK-304 | Repair expression-boundary and template-hosted Result | Complete | 2026-08-30 | `TASK-302: repair Result completion defects` | [TASK-304](./TASK-304-result-boundary-and-template.md) |
| TASK-305 | Emit a type-clean Result discriminator | Complete | 2026-08-30 | `TASK-302: repair Result completion defects` | [TASK-305](./TASK-305-type-clean-result-discriminator.md) |
| TASK-306 | Close the Result design and user-surface documentation | Complete | 2026-08-30 | `TASK-302: repair Result completion defects` | [TASK-306](./TASK-306-result-surface-closure.md) |
| TASK-307 | Close Result review follow-ups | Complete | 2026-08-30 | `TASK-307: close Result review follow-ups` | [TASK-307](./TASK-307-result-review-followups.md) |
| TASK-308 | Add a practical CLI/editor diagnostic matrix | Complete | 2026-08-30 | `TASK-308: add practical diagnostic UI matrix` | [TASK-308](./TASK-308-practical-diagnostic-matrix.md) |
| TASK-309 | Adopt compiler UI-test conventions for diagnostics | Complete | 2026-08-30 | `TASK-308: add practical diagnostic UI matrix` | [TASK-309](./TASK-309-diagnostic-ui-test-conventions.md) |
| TASK-310 | Expand generated control flow into readable TypeScript | Complete | 2026-09-01 | `TASK-310: expand generated control flow readability` | [TASK-310](./TASK-310-readable-generated-control-flow.md) |
| TASK-311 | Repair reported value-region composition defects | Complete | 2026-09-01 | `TASK-311: repair value-region composition` | [TASK-311](./TASK-311-value-region-composition.md) |
| TASK-312 | Prove mixed-source structural composition | Complete | 2026-09-01 | 2026-09-02 | [TASK-312](./TASK-312-structural-value-region-nesting.md) |
| TASK-313 | Resolve language services through linked TypeScript packages | Complete | 2026-09-02 | 2026-09-02 | [TASK-313](./TASK-313-linked-typescript-toolchain.md) |
| TASK-314 | Split the TypeScript codegen core into responsibility modules | Complete | 2026-09-02 | 2026-09-02 | [TASK-314](./TASK-314-split-codegen-core.md) |
| TASK-315 | Split every oversized Rust source and test file | Complete | 2026-09-02 | 2026-09-02 | [TASK-315](./TASK-315-split-oversized-rust-files.md) |
| TASK-316 | Unify setup on the TypeScript content mapper | Complete | 2026-09-02 | 2026-09-02 | [TASK-316](./TASK-316-unify-content-mapper-setup.md) |
| TASK-317 | Build-test generated create-tt projects | Complete | 2026-09-02 | 2026-09-02 | [TASK-317](./TASK-317-create-tt-build-gate.md) |
| TASK-318 | Comprehensive product-surface audit and structural repairs | Complete | 2026-09-02 | 2026-09-03 | [TASK-318](./TASK-318-comprehensive-product-audit.md) |
| TASK-319 | Audit valid-program compilation failures | Complete | 2026-09-03 | 2026-09-03 | [TASK-319](./TASK-319-valid-program-compilation-audit.md) |
| TASK-320 | Audit mixed-source runtime and project semantics | Complete | 2026-09-04 | 2026-09-05 | [TASK-320](./TASK-320-mixed-source-runtime-audit.md) |
| TASK-321 | Reject ambiguous build output paths | Complete | 2026-09-05 | 2026-09-05 | [TASK-321](./TASK-321-reject-output-collisions.md) |
| TASK-322 | Diagnose merge conflict markers at the syntax boundary | Complete | 2026-09-05 | 2026-09-05 | [TASK-322](./TASK-322-conflict-marker-syntax-boundary.md) |
| TASK-323 | Preserve contextual typing through composed matches | Complete | 2026-09-05 | 2026-09-05 | [TASK-323](./TASK-323-contextual-match-composition.md) |
| TASK-324 | Preserve contextual typing across scoped match continuations | Complete | 2026-09-05 | 2026-09-05 | [TASK-324](./TASK-324-scoped-contextual-continuations.md) |
| TASK-325 | Verify real editor editing workflows | Complete | 2026-09-05 | 2026-09-05 | [TASK-325](./TASK-325-editor-workflows.md) |
| TASK-326 | Keep editor projects current across filesystem changes | Complete | 2026-09-05 | 2026-09-05 | [TASK-326](./TASK-326-editor-filesystem-lifecycle.md) |
| TASK-327 | Generalize scoped match host continuations | Complete | 2026-09-05 | 2026-09-05 | [TASK-327](./TASK-327-scoped-host-continuations.md) |
| TASK-328 | Preserve contextual typing across control-flow and cleanup arms | Complete | 2026-09-05 | 2026-09-05 | [TASK-328](./TASK-328-control-flow-contextual-arms.md) |
| TASK-329 | Audit mixed scoped siblings and nested match composition | Complete | 2026-09-05 | 2026-09-05 | [TASK-329](./TASK-329-scoped-sibling-composition.md) |
| TASK-330 | Investigate intermittent editor buffer-refresh test timeout | Complete | 2026-09-05 | 2026-09-05 | [TASK-330](./TASK-330-editor-refresh-test-timeout.md) |
| TASK-331 | Install bundler adapter dependencies before their CI gate | Complete | 2026-09-05 | 2026-09-05 | [TASK-331](./TASK-331-install-unplugin-test-dependencies.md) |
| TASK-332 | Preserve contextual typing for matches inside larger argument expressions | Complete | 2026-09-05 | 2026-09-05 | [TASK-332](./TASK-332-wrapped-argument-contextual-values.md) |
| TASK-333 | Preserve contextual types through scheduled captures | Complete | 2026-09-05 | 2026-09-05 | [TASK-333](./TASK-333-captured-argument-contextual-types.md) |
| TASK-334 | Keep one engine session per compiler and never crash on a dead pipe | Complete | 2026-09-05 | 2026-09-05 | [TASK-334](./TASK-334-engine-session-per-compiler.md) |
| TASK-335 | Read the compiler's rendered diagnostics in the one-shot fallback | Complete | 2026-09-05 | 2026-09-05 | [TASK-335](./TASK-335-fallback-diagnostic-parsing.md) |
| TASK-336 | Write the generated banner where the file allows it | Complete | 2026-09-05 | 2026-09-05 | [TASK-336](./TASK-336-banner-placement.md) |
| TASK-337 | Treat a closed stdout as an ordinary end, not an internal error | Complete | 2026-09-05 | 2026-09-05 | [TASK-337](./TASK-337-closed-stdout.md) |
| TASK-338 | Reject CLI inputs the contract already forbids | Complete | 2026-09-05 | 2026-09-05 | [TASK-338](./TASK-338-cli-input-validation.md) |
| TASK-339 | Correct user-facing documentation that no longer matches the tools | Complete | 2026-09-05 | 2026-09-05 | [TASK-339](./TASK-339-documentation-drift.md) |
| TASK-340 | Make an unusable compiler visible and recoverable in the editor | Complete | 2026-09-05 | 2026-09-05 | [TASK-340](./TASK-340-compiler-recovery-in-the-editor.md) |
| TASK-341 | A flag that takes a value does not take an option as one | Complete | 2026-09-05 | 2026-09-05 | [TASK-341](./TASK-341-value-flags-take-values.md) |
| TASK-342 | Follow the window's workspace folders while it is open | Complete | 2026-09-05 | 2026-09-05 | [TASK-342](./TASK-342-live-workspace-folders.md) |
| TASK-343 | Give the server's standing notices one owner and one reset | Complete | 2026-09-05 | 2026-09-05 | [TASK-343](./TASK-343-standing-notices.md) |
| TASK-344 | A sidecar directory that cannot be resolved is reported, not ignored | Complete | 2026-09-05 | 2026-09-05 | [TASK-344](./TASK-344-sidecar-directory-resolution.md) |
| TASK-345 | An engine that cannot answer is not an engine that answered "none" | Complete | 2026-09-05 | 2026-09-05 | [TASK-345](./TASK-345-unreachable-type-layer.md) |
| TASK-346 | Hold the task index and the task records to the same state | Complete | 2026-09-05 | 2026-09-05 | [TASK-346](./TASK-346-task-state-agreement.md) |
| TASK-347 | Rebase product audit onto updated main | Complete | 2026-09-09 | 2026-09-09 | [TASK-347](./TASK-347-rebase-product-audit.md) |
| TASK-348 | Audit product and mixed-source composition failures | Complete | 2026-09-06 | 2026-09-06 | [TASK-348](./TASK-348-product-composition-audit.md) |
| TASK-349 | Preserve contextual types across scoped values | Complete | 2026-09-06 | 2026-09-06 | [TASK-349](./TASK-349-contextual-type-materialization.md) |
| TASK-350 | Manually promote a published Nightly to latest | Complete | 2026-09-09 | 2026-09-09 | [TASK-350](./TASK-350-manual-nightly-latest.md) |
| TASK-351 | Tolerate registry propagation during latest verification | Complete | 2026-09-09 | 2026-09-09 | [TASK-351](./TASK-351-nightly-tag-verification.md) |
| TASK-352 | Repair the developer-facing surfaces of tt | Complete | 2026-09-09 | 2026-09-09 | [TASK-352](./TASK-352-developer-surface-structural-fixes.md) |
| TASK-353 | Correct PR 115 at the owning compiler and tooling layers | Complete | 2026-09-10 | 2026-09-10 | [TASK-353](./TASK-353-pr115-structural-corrections.md) |
| TASK-354 | A missing toolchain removes the refinement, not the compilation | Complete | 2026-09-10 | 2026-09-10 | [TASK-354](./TASK-354-contextual-refinement-degrades.md) |
| TASK-355 | Say which artifact an emit fixture pins | Complete | 2026-09-10 | 2026-09-10 | [TASK-355](./TASK-355-emit-fixture-toolchain-contract.md) |
| TASK-356 | Separate a missing toolchain from a project the pass cannot read | Complete | 2026-09-10 | 2026-09-10 | [TASK-356](./TASK-356-contextual-inputs-and-std-support.md) |
| TASK-357 | Preserve contextual project inputs and package resolution | Complete | 2026-09-10 | 2026-09-10 | [TASK-357](./TASK-357-contextual-project-boundaries.md) |
| TASK-358 | Audit developer workflows across every product surface | Complete | 2026-09-10 | 2026-09-10 | [TASK-358](./TASK-358-developer-workflow-audit.md) |
| TASK-359 | Preserve type-service failures across compiler and editor boundaries | Complete | 2026-09-10 | 2026-09-10 | [TASK-359](./TASK-359-type-service-failures.md) |
| TASK-360 | Give unsaved files full project type services | Complete | 2026-09-10 | 2026-09-10 | [TASK-360](./TASK-360-unsaved-file-type-services.md) |
| TASK-361 | Retire timed-out editor engine sessions | Complete | 2026-09-10 | 2026-09-10 | [TASK-361](./TASK-361-retire-timed-out-engine-session.md) |
| TASK-362 | Isolate terminated coverage children | Complete | 2026-09-10 | 2026-09-10 | [TASK-362](./TASK-362-isolate-terminated-coverage-children.md) |
| TASK-363 | Repair compiler boundary defects found by a parallel audit | Complete | 2026-09-11 | 2026-09-11 | [TASK-363](./TASK-363-compiler-structural-audit.md) |
| TASK-364 | Audit and repair a structural compiler defect | Complete | 2026-09-11 | 2026-09-11 | [TASK-364](./TASK-364-compiler-structural-repair.md) |
| TASK-365 | Audit enterprise mixed-source compatibility | Complete | 2026-09-11 | 2026-09-12 | [TASK-365](./TASK-365-enterprise-compatibility-audit.md) |
| TASK-366 | Preflight unbalanced delimiters before host verification | Complete | 2026-09-12 | 2026-09-12 | [TASK-366](./TASK-366-preflight-unbalanced-delimiters.md) |
| TASK-367 | Type-check mixed imports from TSX consumers | Complete | 2026-09-12 | 2026-09-12 | [TASK-367](./TASK-367-tsx-consumer-mixed-imports.md) |
| TASK-368 | Normalize diagnostic byte offsets at UTF-8 boundaries | Complete | 2026-09-12 | 2026-09-12 | [TASK-368](./TASK-368-normalize-diagnostic-byte-offsets.md) |
| TASK-369 | Remove the duplicated JSX preflight heuristic | Complete | 2026-09-12 | 2026-09-12 | [TASK-369](./TASK-369-remove-jsx-preflight-heuristic.md) |
| TASK-370 | Preserve unrecognized JSX numeric references | Complete | 2026-09-12 | 2026-09-12 | [TASK-370](./TASK-370-jsx-entity-parser-errors.md) |
| TASK-371 | Audit and repair editor type services | Complete | 2026-09-12 | 2026-09-12 | [TASK-371](./TASK-371-editor-type-services.md) |
| TASK-372 | Audit live typing and editor feedback latency | Complete | 2026-09-12 | 2026-09-12 | [TASK-372](./TASK-372-live-typing-feedback.md) |
| TASK-373 | Resolve editor audit review regressions | Complete | 2026-09-12 | 2026-09-12 | [TASK-373](./TASK-373-editor-review-regressions.md) |
| TASK-374 | Refresh native diagnostics across focus transitions | Complete | 2026-09-12 | 2026-09-12 | [TASK-374](./TASK-374-editor-discard-synchronization.md) |
| TASK-375 | Preserve completion candidates while typing patterns | Complete | 2026-09-12 | 2026-09-12 | [TASK-375](./TASK-375-match-pattern-completions.md) |
| TASK-376 | Isolate externally terminated mapper profiles | Complete | 2026-09-12 | 2026-09-12 | [TASK-376](./TASK-376-mapper-coverage-lifecycle.md) |
| TASK-377 | Repair compiler boundary and lowering defects | Complete | 2026-09-14 | 2026-09-14 | [TASK-377](./TASK-377-compiler-boundary-defects.md) |
| TASK-378 | Repair editor session and document ownership defects | Complete | 2026-09-14 | 2026-09-14 | [TASK-378](./TASK-378-editor-session-defects.md) |
| TASK-379 | Complete structurally owned lowering and the remaining audit defects | Complete | 2026-09-15 | 2026-09-16 | [TASK-379](./TASK-379-complete-lowering-ownership.md) |
| TASK-380 | Color match by the construct shape in the TextMate grammar | Complete | 2026-09-15 | 2026-09-16 | [TASK-380](./TASK-380-grammar-construct-shape.md) |
| TASK-381 | Resolve PR 125 structural review findings | Complete | 2026-09-18 | 2026-09-18 | [TASK-381](./TASK-381-structural-review.md) |
| TASK-382 | Review and rebase native diagnostic focus scheduling | Complete | 2026-09-18 | 2026-09-18 | [TASK-382](./TASK-382-native-diagnostic-review.md) |
| TASK-383 | Audit tt and ttx developer workflows | Complete | 2026-09-18 | 2026-09-18 | [TASK-383](./TASK-383-developer-workflow-audit.md) |
| TASK-384 | Repair developer workflow contracts | Complete | 2026-09-18 | 2026-09-18 | [TASK-384](./TASK-384-developer-workflow-repairs.md) |
| TASK-385 | Reuse projection imports during graph discovery | Complete | 2026-09-18 | 2026-09-18 | [TASK-385](./TASK-385-projection-import-discovery.md) |
| TASK-386 | Track canonical directory identity during source discovery | Complete | 2026-09-23 | 2026-09-23 | [TASK-386](./TASK-386-source-directory-identity.md) |
| TASK-387 | Classify excluded source entries before reading metadata | Complete | 2026-09-23 | 2026-09-23 | [TASK-387](./TASK-387-source-entry-admission.md) |
| TASK-388 | Report project, configuration, and syntax diagnostics from the typed check | Complete | 2026-09-27 | 2026-09-27 | [TASK-388](./TASK-388-typed-check-diagnostic-classes.md) |
| TASK-389 | Run the CLI typed-check suite against the repository TypeScript | Complete | 2026-09-27 | 2026-09-27 | [TASK-389](./TASK-389-cli-typed-suite-toolchain.md) |
| TASK-390 | Keep block returns of a value region that `try` propagates | Complete | 2026-09-27 | 2026-09-27 | [TASK-390](./TASK-390-propagated-value-region-exits.md) |
| TASK-391 | Honour automatic semicolon insertion around pipelines and statement constructs | Complete | 2026-09-27 | 2026-09-27 | [TASK-391](./TASK-391-automatic-semicolon-boundaries.md) |
| TASK-392 | Call member pipeline steps on their receiver | Complete | 2026-09-27 | 2026-09-27 | [TASK-392](./TASK-392-member-pipeline-steps.md) |
| TASK-393 | Make output owner identity cwd-independent and symlink-canonical | Complete | 2026-09-27 | 2026-09-27 | [TASK-393](./TASK-393-output-owner-identity.md) |
| TASK-394 | Check unsaved overlays and rebuild importers of deleted files in watch | Complete | 2026-09-27 | 2026-09-27 | [TASK-394](./TASK-394-unsaved-overlay-and-watch-deletions.md) |
| TASK-395 | Encode source map URLs and end the map comment with the output's line ending | Complete | 2026-09-27 | 2026-09-27 | [TASK-395](./TASK-395-source-map-urls-and-line-endings.md) |
| TASK-396 | Read sidecar declarations from tsc's layout and name rejected tt-only inputs accurately | Complete | 2026-09-27 | 2026-09-27 | [TASK-396](./TASK-396-sidecar-layout-and-tt-input-errors.md) |
| TASK-397 | Mirror the source tree in save-time sidecar refresh | Complete | 2026-09-27 | 2026-09-27 | [TASK-397](./TASK-397-sidecar-tree-layout.md) |
| TASK-398 | Own the compiler per workspace folder end to end | Complete | 2026-09-27 | 2026-09-27 | [TASK-398](./TASK-398-folder-compiler-ownership.md) |
| TASK-399 | Limit trigger-character completions to their registered contexts | Complete | 2026-09-27 | 2026-09-27 | [TASK-399](./TASK-399-completion-trigger-contexts.md) |
| TASK-400 | Version quick-fix edits and convert fallback diagnostic columns | Complete | 2026-09-27 | 2026-09-27 | [TASK-400](./TASK-400-versioned-fixes-and-columns.md) |
| TASK-401 | Judge only val-rooted paths and resolve hoisted declarations | Complete | 2026-09-27 | 2026-09-27 | [TASK-401](./TASK-401-val-path-roots-and-hoisting.md) |
| TASK-402 | Emit optional variant fields as absent properties and reject required-after-optional | Complete | 2026-09-27 | 2026-09-27 | [TASK-402](./TASK-402-optional-variant-fields.md) |
| TASK-403 | Claim let-else whose initializer contains an object literal | Complete | 2026-09-27 | 2026-09-27 | [TASK-403](./TASK-403-let-else-object-literal-initializer.md) |
| TASK-404 | Allocate every generated binding name around the file's identifiers | Complete | 2026-09-27 | 2026-09-27 | [TASK-404](./TASK-404-generated-name-hygiene.md) |
| TASK-405 | Write the runtime import before generated text at the top of the file | Complete | 2026-09-27 | 2026-09-27 | [TASK-405](./TASK-405-runtime-import-at-top.md) |
| TASK-406 | Encode sidecar map URLs and verify output before the contextual pass | Complete | 2026-09-27 | 2026-09-27 | [TASK-406](./TASK-406-sidecar-urls-and-contextual-diagnostics.md) |
| TASK-407 | Describe value-region placement without the retired IIFE lowering | Complete | 2026-09-27 | 2026-09-27 | [TASK-407](./TASK-407-value-region-placement-wording.md) |
| TASK-408 | Own the calls around a value in either branch of a conditional expression | Complete | 2026-09-27 | 2026-09-27 | [TASK-408](./TASK-408-ternary-active-branches.md) |
| TASK-409 | Emit a C-style loop test prefix once | Complete | 2026-09-27 | 2026-09-27 | [TASK-409](./TASK-409-loop-test-prefix-once.md) |
| TASK-410 | Serve tt modules without the project's tt content mapper in the typed check | Complete | 2026-09-27 | 2026-09-27 | [TASK-410](./TASK-410-typed-check-content-mappers.md) |
| TASK-411 | Detach CRLF-terminated inline maps in the bundler plugin | Complete | 2026-09-27 | 2026-09-27 | [TASK-411](./TASK-411-unplugin-crlf-maps.md) |
| TASK-412 | Resolve entry and root-relative tt specifiers in the bundler plugin | Complete | 2026-09-27 | 2026-09-27 | [TASK-412](./TASK-412-unplugin-entry-resolution.md) |
| TASK-413 | Report a malformed variant behind declaration modifiers once | Complete | 2026-09-27 | 2026-09-27 | [TASK-413](./TASK-413-malformed-variant-once.md) |
| TASK-414 | Own an exported `try` declaration as one statement | Complete | 2026-09-27 | 2026-09-27 | [TASK-414](./TASK-414-exported-try-declaration.md) |
| TASK-415 | Give numeric literal patterns their ECMAScript values | Complete | 2026-09-27 | 2026-09-27 | [TASK-415](./TASK-415-numeric-literal-values.md) |
| TASK-416 | Emit values the lowering plan cannot own as recovery placeholders | Complete | 2026-09-27 | 2026-09-27 | [TASK-416](./TASK-416-unowned-value-recovery-emission.md) |
| TASK-417 | Keep generated bindings out of completion, hover, and references | Complete | 2026-09-27 | 2026-09-27 | [TASK-417](./TASK-417-generated-bindings-out-of-service-answers.md) |
| TASK-418 | Compute dead arms in matches that have a `_` arm | Complete | 2026-09-27 | 2026-09-27 | [TASK-418](./TASK-418-dead-arms-beside-wildcards.md) |
| TASK-419 | Stop marking a case covered in completion when only a guarded arm handles it | Complete | 2026-09-27 | 2026-09-27 | [TASK-419](./TASK-419-guarded-arms-never-cover-in-completion.md) |
| TASK-420 | Clamp a position past the end of its line to the line's length | Complete | 2026-09-27 | 2026-09-27 | [TASK-420](./TASK-420-clamp-positions-to-the-line.md) |
| TASK-421 | Treat JSX text as opaque when classifying semantic tokens | Complete | 2026-09-27 | 2026-09-27 | [TASK-421](./TASK-421-jsx-text-semantic-tokens.md) |
| TASK-422 | Navigate from variant use sites to the variant declaration | Complete | 2026-09-27 | 2026-09-27 | [TASK-422](./TASK-422-variant-navigation.md) |
| TASK-423 | Find an imported variant's declaration the way the analysis resolved it | Complete | 2026-09-27 | 2026-09-27 | [TASK-423](./TASK-423-imported-tt-symbol-definition.md) |
| TASK-424 | Measure every reported position in the decoded text of a file with a byte order mark | Complete | 2026-09-27 | 2026-09-27 | [TASK-424](./TASK-424-byte-order-mark-positions.md) |
| TASK-425 | Check a requested file outside the configuration in its inferred project | Complete | 2026-09-27 | 2026-09-27 | [TASK-425](./TASK-425-inferred-project-typed-check.md) |
| TASK-426 | Dispatch a wildcard-only match without reading its subject | Complete | 2026-09-27 | 2026-09-27 | [TASK-426](./TASK-426-wildcard-only-match.md) |
| TASK-427 | Decide `result` ownership of `try` from the parsed construct boundaries | Complete | 2026-09-27 | 2026-09-27 | [TASK-427](./TASK-427-result-try-ownership.md) |
| TASK-428 | Route abrupt exits through `finally` in the divergence graph | Complete | 2026-09-27 | 2026-09-27 | [TASK-428](./TASK-428-finally-routing.md) |
| TASK-429 | Keep missing-arm suggestions free of duplicate bindings across tuple positions | Complete | 2026-09-27 | 2026-09-27 | [TASK-429](./TASK-429-tuple-suggestion-bindings.md) |
| TASK-430 | Explain let-else placement as the compiler enforces it | Complete | 2026-09-27 | 2026-09-27 | [TASK-430](./TASK-430-let-else-placement-explanation.md) |
| TASK-431 | Pipe into an optional member as the optional call | Complete | 2026-09-27 | 2026-09-27 | [TASK-431](./TASK-431-optional-member-steps.md) |
| TASK-432 | Reach the host `Error` and `JSON` past user declarations in generated guards | Complete | 2026-09-27 | 2026-09-27 | [TASK-432](./TASK-432-host-globals-in-guards.md) |
| TASK-433 | Map recovered syntax as atoms in the content mapper | Complete | 2026-09-27 | 2026-09-27 | [TASK-433](./TASK-433-mapper-recovered-spans.md) |
| TASK-434 | Make create-tt init check solution configs, require the verified TypeScript, and quote the printed directory | Complete | 2026-09-27 | 2026-09-27 | [TASK-434](./TASK-434-create-tt-init-project-setup.md) |
| TASK-435 | Make parse-only engine requests linear in the number of `match` expressions | Complete | 2026-09-27 | 2026-09-27 | [TASK-435](./TASK-435-linear-parse-only-requests.md) |
| TASK-436 | Reuse contextual projections and checker answers across a project's files | Complete | 2026-09-27 | 2026-09-27 | [TASK-436](./TASK-436-contextual-phase-reuse.md) |
| TASK-437 | Stop marking a case covered in completion when only a nested pattern handles it | Complete | 2026-09-27 | 2026-09-27 | [TASK-437](./TASK-437-nested-pattern-completion-coverage.md) |
| TASK-438 | Place watch-mode support modules by the whole input set | Complete | 2026-09-27 | 2026-09-27 | [TASK-438](./TASK-438-watch-support-placement.md) |
| TASK-439 | Serve unplugin standard modules under path-free ids | Complete | 2026-09-27 | 2026-09-27 | [TASK-439](./TASK-439-unplugin-std-virtual-ids.md) |
| TASK-440 | Preserve import queries on unplugin tt module ids | Complete | 2026-09-27 | 2026-09-27 | [TASK-440](./TASK-440-unplugin-query-ids.md) |
| TASK-441 | Let the Vite dependency scanner read tt modules | Complete | 2026-09-27 | 2026-09-27 | [TASK-441](./TASK-441-unplugin-dep-scan.md) |
| TASK-442 | Anchor unplugin source map sources to the tt file | Complete | 2026-09-27 | 2026-09-27 | [TASK-442](./TASK-442-unplugin-source-map-anchor.md) |
| TASK-443 | Map every copied token to its own column | Complete | 2026-09-27 | 2026-09-27 | [TASK-443](./TASK-443-token-granular-source-maps.md) |
| TASK-444 | Start a pipeline head after an `if`/`while`/`for`/`with` header | Complete | 2026-09-27 | 2026-09-27 | [TASK-444](./TASK-444-statement-header-pipeline-head.md) |
| TASK-445 | Keep `variant` followed by a line break an expression statement | Complete | 2026-09-27 | 2026-09-27 | [TASK-445](./TASK-445-variant-line-break-asi.md) |
| TASK-446 | Let `try` bind to a private-member operand | Complete | 2026-09-27 | 2026-09-27 | [TASK-446](./TASK-446-try-private-member-operand.md) |
| TASK-447 | Open a block for a value hoisted out of an unbraced body | Complete | 2026-09-27 | 2026-09-27 | [TASK-447](./TASK-447-unbraced-body-hoist-block.md) |
| TASK-448 | Project an `if let` in an unbraced body as one statement | Complete | 2026-09-27 | 2026-09-27 | [TASK-448](./TASK-448-if-let-unbraced-body-projection.md) |
| TASK-449 | Reject a match the class definition evaluates instead of hoisting it before the class | Complete | 2026-09-27 | 2026-09-27 | [TASK-449](./TASK-449-class-definition-placement.md) |
| TASK-450 | Project a value region in a generator as a generator so its `yield` parses | Complete | 2026-09-27 | 2026-09-27 | [TASK-450](./TASK-450-generator-value-region-projection.md) |
| TASK-451 | Start a block at a line-broken brace after a complete expression | Complete | 2026-09-27 | 2026-09-27 | [TASK-451](./TASK-451-brace-after-expression-starts-block.md) |
| TASK-452 | Claim a `val` parameter modifier only inside a proven parameter list | Complete | 2026-09-28 | 2026-09-28 | [TASK-452](./TASK-452-val-parameter-list-context.md) |
| TASK-453 | Never read a tt keyword out of the middle of a non-ASCII identifier | Complete | 2026-09-28 | 2026-09-28 | [TASK-453](./TASK-453-non-ascii-identifier-boundaries.md) |
| TASK-454 | Apply a type assertion after a pipeline step to the whole pipeline | Complete | 2026-09-28 | 2026-09-28 | [TASK-454](./TASK-454-pipeline-step-type-assertion.md) |
| TASK-455 | Lower a wrapped concise-arrow value to a block body | Complete | 2026-09-28 | 2026-09-28 | [TASK-455](./TASK-455-wrapped-arrow-value-block-body.md) |
| TASK-456 | Lower a let-else in an unbraced body inside its own block | Complete | 2026-09-28 | 2026-09-28 | [TASK-456](./TASK-456-let-else-unbraced-body.md) |
| TASK-457 | Keep a conditional value's operand when a later sibling captures it | Complete | 2026-09-28 | 2026-09-28 | [TASK-457](./TASK-457-conditional-value-sibling-capture.md) |
| TASK-458 | Reject a default-exported variant and locate generated-parse failures at their construct | Complete | 2026-09-28 | 2026-09-28 | [TASK-458](./TASK-458-variant-default-export.md) |
| TASK-459 | Collect variants exported through export specifiers for cross-file exhaustiveness | Complete | 2026-09-28 | 2026-09-28 | [TASK-459](./TASK-459-variant-export-specifiers.md) |
| TASK-460 | Write the separator a missing-arm edit needs after the last written arm | Complete | 2026-09-28 | 2026-09-28 | [TASK-460](./TASK-460-missing-arm-edit-after-unseparated-arm.md) |
| TASK-461 | Offer payload field completions only inside a pattern | Complete | 2026-09-28 | 2026-09-28 | [TASK-461](./TASK-461-payload-completions-only-in-patterns.md) |
| TASK-462 | Offer case tags only at arm positions, never in arm bodies or comments | Complete | 2026-09-28 | 2026-09-28 | [TASK-462](./TASK-462-arm-bodies-and-comments-are-not-case-positions.md) |
| TASK-463 | Rename a shorthand pattern binding from its declaration | Complete | 2026-09-28 | 2026-09-28 | [TASK-463](./TASK-463-shorthand-binding-rename.md) |
| TASK-464 | Or-pattern bindings navigate and rename as one binding | Complete | 2026-09-28 | 2026-09-28 | [TASK-464](./TASK-464-or-pattern-binding-navigation.md) |
| TASK-465 | Address a host TypeScript source as itself in the language service | Complete | 2026-09-28 | 2026-09-28 | [TASK-465](./TASK-465-host-source-service-paths.md) |
| TASK-466 | DocumentSymbol ranges enclose the whole variant and each case | Complete | 2026-09-28 | 2026-09-28 | [TASK-466](./TASK-466-document-symbol-ranges.md) |
| TASK-467 | Rewrite every literal relative .tt/.ttx module reference | Complete | 2026-09-28 | 2026-09-28 | [TASK-467](./TASK-467-module-reference-rewrite.md) |
| TASK-468 | Keep comments written inside a variant body | Complete | 2026-09-28 | 2026-09-28 | [TASK-468](./TASK-468-variant-body-comments.md) |
| TASK-469 | Report a literal or `is` tuple element as what it is | Complete | 2026-09-28 | 2026-09-28 | [TASK-469](./TASK-469-tuple-value-element-diagnostic.md) |
| TASK-470 | Check exhaustiveness of a bigint literal union | Complete | 2026-09-28 | 2026-09-28 | [TASK-470](./TASK-470-bigint-literal-union-exhaustiveness.md) |
| TASK-471 | Show any unexpected value in a match's runtime guard | Complete | 2026-09-28 | 2026-09-28 | [TASK-471](./TASK-471-match-guard-value-display.md) |
| TASK-472 | The typed engine resolves `.tt` specifiers through a content mapper, as `tsc` does | Complete | 2026-09-28 | 2026-09-28 | [TASK-472](./TASK-472-node-esm-typed-resolution.md) |
| TASK-473 | `@tt/std` and `@tt/runtime` are dual-format packages that resolve in every module mode | Complete | 2026-09-28 | 2026-09-28 | [TASK-473](./TASK-473-std-package-exports.md) |
| TASK-474 | std combinators keep the side a callback never returns | Complete | 2026-09-28 | 2026-09-28 | [TASK-474](./TASK-474-std-empty-side-defaults.md) |
| TASK-475 | `ttc explain` texts match what the compiler does | Complete | 2026-09-28 | 2026-09-28 | [TASK-475](./TASK-475-explain-text-audit.md) |
| TASK-476 | `ttc explain` accepts the number `tsc` prints | Complete | 2026-09-28 | 2026-09-28 | [TASK-476](./TASK-476-explain-numeric-codes.md) |
| TASK-477 | The typed `val` check sees every spelling of a member call | Complete | 2026-09-28 | 2026-09-28 | [TASK-477](./TASK-477-val-member-call-probes.md) |
| TASK-478 | Decide a guarded all-wildcard arm by its guard alone | Complete | 2026-09-28 | 2026-09-28 | [TASK-478](./TASK-478-guarded-wildcard-tuple-arm.md) |
| TASK-479 | Separate hover documentation from the signature | Complete | 2026-09-28 | 2026-09-28 | [TASK-479](./TASK-479-hover-documentation-split.md) |
| TASK-480 | Report an `if let` in any expression position as `if-let-placement` alone | Complete | 2026-09-28 | 2026-09-28 | [TASK-480](./TASK-480-if-let-expression-position.md) |
| TASK-481 | Project a jump that leaves a `result` block so only its crossing is reported | Complete | 2026-09-28 | 2026-09-28 | [TASK-481](./TASK-481-result-jump-crossing-projection.md) |
| TASK-482 | End a statement at a line break after a postfix operator or a restricted production | Complete | 2026-09-28 | 2026-09-28 | [TASK-482](./TASK-482-asi-postfix-restricted-boundaries.md) |
| TASK-483 | Keep generated declarations of script files from colliding in the shared global scope | Complete | 2026-09-28 | 2026-09-28 | [TASK-483](./TASK-483-script-global-generated-names.md) |
| TASK-484 | The editor service resolves `.tt` imports under node16/nodenext ES modules through the installed mapper | Complete | 2026-09-28 | 2026-09-28 | [TASK-484](./TASK-484-editor-node-esm-tt-resolution.md) |
| TASK-485 | The `@tt/std` CommonJS entry points are declaration files | Complete | 2026-09-28 | 2026-09-28 | [TASK-485](./TASK-485-std-commonjs-declarations.md) |
| TASK-486 | Place the runtime import after the parsed directive prologue | Complete | 2026-09-28 | 2026-09-28 | [TASK-486](./TASK-486-directive-prologue-import-placement.md) |
| TASK-487 | Report every missing case and an exact total | Complete | 2026-09-28 | 2026-09-28 | [TASK-487](./TASK-487-complete-missing-case-witnesses.md) |
| TASK-488 | Write authored match arms with the file's line ending | Complete | 2026-09-28 | 2026-09-28 | [TASK-488](./TASK-488-quick-fix-line-endings.md) |
| TASK-489 | Reach host globals when `globalThis` itself is shadowed | Complete | 2026-09-28 | 2026-09-28 | [TASK-489](./TASK-489-shadowed-global-this-host-access.md) |
| TASK-490 | Decide the `val` modifier structurally, once, in the parser | Complete | 2026-09-28 | 2026-09-28 | [TASK-490](./TASK-490-val-modifier-decided-once-in-the-parser.md) |
| TASK-491 | Model statement boundaries once, as token facts owned by the lexer | Complete | 2026-09-28 | 2026-09-28 | [TASK-491](./TASK-491-token-facts-statement-boundaries.md) |
| TASK-492 | Completion reads the parser's arm structure | Complete | 2026-09-28 | 2026-09-28 | [TASK-492](./TASK-492-completion-reads-parser-arm-structure.md) |
| TASK-493 | Document the missing-case enumeration bound as a named analysis limit | Complete | 2026-09-28 | 2026-09-28 | [TASK-493](./TASK-493-witness-enumeration-limit.md) |
| TASK-494 | Expect an operand after a statement the grammar has completed | Complete | 2026-09-28 | 2026-09-28 | [TASK-494](./TASK-494-operand-goal-after-finished-statements.md) |
| TASK-495 | Balance type-argument brackets through one token fact | Complete | 2026-09-28 | 2026-09-28 | [TASK-495](./TASK-495-type-argument-bracket-facts.md) |
| TASK-496 | Keep the source's automatic semicolons when generated code starts a statement | Complete | 2026-09-28 | 2026-09-28 | [TASK-496](./TASK-496-statement-boundaries-survive-lowering.md) |
| TASK-497 | Let an automatic semicolon end a block-bodied arrow function before an operator line | Complete | 2026-09-28 | 2026-09-28 | [TASK-497](./TASK-497-arrow-body-automatic-semicolon.md) |
| TASK-498 | Count lines once, under the line breaks each consumer speaks | Complete | 2026-09-28 | 2026-09-28 | [TASK-498](./TASK-498-one-line-model.md) |
| TASK-499 | Read a parenthesized arrow return type the way TypeScript does | Complete | 2026-09-28 | 2026-09-28 | [TASK-499](./TASK-499-parenthesized-return-type-arrow.md) |
| TASK-500 | Read an import-equals module reference as TypeScript's grammar does | Complete | 2026-09-28 | 2026-09-28 | [TASK-500](./TASK-500-import-equals-module-reference.md) |
| TASK-501 | Compose hoisted values inside pipeline operands like any other expression owner | Complete | 2026-09-28 | 2026-09-28 | [TASK-501](./TASK-501-hoisted-values-in-pipeline-operands.md) |
| TASK-502 | End an import type at a line break before a `<` | Complete | 2026-09-28 | 2026-09-28 | [TASK-502](./TASK-502-import-type-arguments-line-break.md) |
| TASK-503 | Read contextual type and declaration words under TypeScript's lookahead rules | Complete | 2026-09-28 | 2026-09-28 | [TASK-503](./TASK-503-contextual-word-lookahead.md) |
| TASK-504 | Evaluate a hoisted value in a member step after the piped value and its method | Complete | 2026-09-28 | 2026-09-28 | [TASK-504](./TASK-504-hoisted-values-in-member-steps.md) |
| TASK-505 | Give each value a structured pipeline pipes its own slot | Complete | 2026-09-28 | 2026-09-28 | [TASK-505](./TASK-505-pipeline-slot-per-step.md) |
| TASK-506 | Schedule a `try` inside a template in a pipeline operand | Complete | 2026-09-28 | 2026-09-28 | [TASK-506](./TASK-506-try-in-template-pipeline-operand.md) |
| TASK-507 | Judge path containment by path segments and canonical identity | Complete | 2026-09-28 | 2026-09-28 | [TASK-507](./TASK-507-path-containment-by-segments.md) |
| TASK-508 | Hold the start config and every written file to the project boundary | Complete | 2026-09-28 | 2026-09-28 | [TASK-508](./TASK-508-init-start-config-and-write-boundary.md) |
| TASK-509 | Report `--types` writes per file and settle editor sidecars from the report | Complete | 2026-09-28 | 2026-09-28 | [TASK-509](./TASK-509-types-write-report-contract.md) |
| TASK-510 | Restore compile throughput lost on the branch | Complete | 2026-09-28 | 2026-09-28 | [TASK-510](./TASK-510-compile-throughput.md) |
| TASK-511 | Give test temporary directories one owner per language | Complete | 2026-09-28 | 2026-09-28 | [TASK-511](./TASK-511-test-temp-dir-ownership.md) |
| TASK-512 | Bring single-file compile cost back within the CI budget | Complete | 2026-09-29 | 2026-09-29 | [TASK-512](./TASK-512-single-file-compile-cost.md) |
| TASK-513 | Plan the package.json update with every other init write | Complete | 2026-09-29 | 2026-09-29 | [TASK-513](./TASK-513-manifest-write-boundary.md) |
| TASK-514 | Run every test against the TypeScript that package.json pins | Complete | 2026-09-29 | 2026-09-29 | [TASK-514](./TASK-514-tests-pinned-typescript.md) |
| TASK-515 | Serve TypeScript's unused and deprecated suggestions in the editor | Complete | 2026-09-29 | 2026-09-29 | [TASK-515](./TASK-515-editor-suggestion-diagnostics.md) |
| TASK-516 | Exclude only an output root strictly inside a directory input | Complete | 2026-09-29 | 2026-09-29 | [TASK-516](./TASK-516-output-root-enclosing-input.md) |
| TASK-517 | Walk a symlinked directory under its link-free spelling | Complete | 2026-09-29 | 2026-09-29 | [TASK-517](./TASK-517-directory-alias-spelling.md) |
| TASK-518 | Write support modules from the imports codegen emitted | Complete | 2026-09-29 | 2026-09-29 | [TASK-518](./TASK-518-runtime-from-emitted-imports.md) |
| TASK-519 | Keep a lone shebang on the first line of its source map | Complete | 2026-09-29 | 2026-09-29 | [TASK-519](./TASK-519-lone-shebang-source-map.md) |
| TASK-520 | Report each file of a `--types` declaration collision once | Complete | 2026-09-29 | 2026-09-29 | [TASK-520](./TASK-520-types-collision-report-once.md) |
| TASK-521 | Close the hoisting block of a statement value that ends the file | Complete | 2026-09-29 | 2026-09-29 | [TASK-521](./TASK-521-statement-match-at-end-of-file.md) |
| TASK-522 | Evaluate an assignment's target before a hoisted right operand | Complete | 2026-09-29 | 2026-09-29 | [TASK-522](./TASK-522-assignment-target-evaluation-order.md) |
| TASK-523 | Read a line-broken brace after `match (…)` as a block statement | Complete | 2026-09-29 | 2026-09-29 | [TASK-523](./TASK-523-match-body-brace-after-a-line-break.md) |
| TASK-524 | Read a `val` write target through TypeScript's wrappers | Complete | 2026-09-29 | 2026-09-29 | [TASK-524](./TASK-524-val-targets-through-wrappers.md) |
| TASK-525 | Define a variant case named `__proto__` as an own constructor property | Complete | 2026-09-29 | 2026-09-29 | [TASK-525](./TASK-525-variant-case-named-proto.md) |
| TASK-526 | Carry auto-import edits from completion resolve onto the tt source | Complete | 2026-09-29 | 2026-09-29 | [TASK-526](./TASK-526-auto-import-completion-edits.md) |
| TASK-527 | Keep a file's type errors in the editor while its TypeScript does not parse | Complete | 2026-09-29 | 2026-09-29 | [TASK-527](./TASK-527-type-errors-survive-syntax-errors.md) |
| TASK-528 | Answer completion and signature help inside an unfinished tt value | Complete | 2026-09-29 | 2026-09-29 | [TASK-528](./TASK-528-unfinished-try-operand-service.md) |
| TASK-529 | Answer a document opened through a symlink under its own URI | Complete | 2026-09-29 | 2026-09-29 | [TASK-529](./TASK-529-symlinked-document-locations.md) |
| TASK-530 | Find every reference to a tt variant, case, or payload field | Complete | 2026-09-29 | 2026-09-29 | [TASK-530](./TASK-530-tt-name-references.md) |
| TASK-531 | Await the expected republish in the sidecar re-arm test | Complete | 2026-09-29 | 2026-09-29 | [TASK-531](./TASK-531-sidecar-rearm-test-wait.md) |
| TASK-532 | Show TypeScript's declarations in a tt file's outline | Complete | 2026-09-29 | 2026-09-29 | [TASK-532](./TASK-532-typescript-outline.md) |
| TASK-534 | Leave already-bound fields out of payload completion | Complete | 2026-09-29 | 2026-09-29 | [TASK-534](./TASK-534-bound-payload-fields.md) |
| TASK-535 | Find references and rename across every open project | Complete | 2026-09-29 | 2026-09-29 | [TASK-535](./TASK-535-cross-project-references.md) |
| TASK-536 | Share unsaved buffers with every open project | Complete | 2026-09-29 | 2026-09-29 | [TASK-536](./TASK-536-shared-document-overlays.md) |
| TASK-537 | Hover a pattern binding by its type and a tt name with its JSDoc | Complete | 2026-09-29 | 2026-09-29 | [TASK-537](./TASK-537-tt-name-hover.md) |
| TASK-538 | Keep a cursor's side where lowering splits touching source text | Complete | 2026-09-29 | 2026-09-29 | [TASK-538](./TASK-538-cursor-side-at-split-chunks.md) |
| TASK-540 | Report an unreadable root configuration as TS5083 and recover | Complete | 2026-09-29 | 2026-09-29 | [TASK-540](./TASK-540-unreadable-root-configuration.md) |
| TASK-541 | Write the `@tt/std` declarations under a TypeScript configuration | Complete | 2026-09-29 | 2026-09-29 | [TASK-541](./TASK-541-configured-std-declarations.md) |
| TASK-542 | Place sidecar map segments from declaration syntax | Complete | 2026-09-29 | 2026-09-29 | [TASK-542](./TASK-542-sidecar-syntax-positions.md) |
| TASK-543 | Leave the backend's own mapper package out of project dependencies | Complete | 2026-09-29 | 2026-09-29 | [TASK-543](./TASK-543-host-owned-dependencies.md) |
| TASK-544 | Lower a tt value inside a let-else or `if let` subject once | Complete | 2026-09-29 | 2026-09-29 | [TASK-544](./TASK-544-values-in-binding-statement-subjects.md) |
| TASK-545 | Test an optional call at the link its chain short-circuits at | Complete | 2026-09-29 | 2026-09-29 | [TASK-545](./TASK-545-optional-call-short-circuit-link.md) |
| TASK-546 | Annotate generated storage only with names visible at its declaration | Complete | 2026-09-29 | 2026-09-29 | [TASK-546](./TASK-546-accessible-storage-annotations.md) |
| TASK-547 | Bind a function or class expression's name only inside itself | Complete | 2026-09-29 | 2026-09-29 | [TASK-547](./TASK-547-function-expression-name-scope.md) |
| TASK-548 | Recover a discarded `result` block in the typed projection | Complete | 2026-09-29 | 2026-09-29 | [TASK-548](./TASK-548-recover-discarded-result.md) |
| TASK-549 | Lower the values of a `try` statement's operand inside a `result` block | Complete | 2026-09-29 | 2026-09-29 | [TASK-549](./TASK-549-try-statement-operand-values-in-result.md) |
| TASK-550 | Give a propagated operand its own storage | Complete | 2026-09-29 | 2026-09-29 | [TASK-550](./TASK-550-propagated-operand-storage.md) |
| TASK-551 | Leave storage unannotated when TypeScript cannot write its type | Complete | 2026-09-29 | 2026-09-29 | [TASK-551](./TASK-551-unwritable-annotation-types.md) |
| TASK-552 | Never annotate storage with a type that names generated storage | Complete | 2026-09-29 | 2026-09-29 | [TASK-552](./TASK-552-annotations-name-no-generated-storage.md) |
| TASK-553 | Annotate storage with the whole type, never a truncated one | Complete | 2026-09-29 | 2026-09-29 | [TASK-553](./TASK-553-untruncated-annotations.md) |
| TASK-554 | Keep a member step's simple key where the member is read | Complete | 2026-09-29 | 2026-09-29 | [TASK-554](./TASK-554-member-step-simple-keys.md) |
| TASK-555 | Bind a captured method at its call, after the arguments | Complete | 2026-09-29 | 2026-09-29 | [TASK-555](./TASK-555-late-method-binding.md) |
| TASK-556 | Keep the pipeline runtime's helpers out of completion | Complete | 2026-09-29 | 2026-09-29 | [TASK-556](./TASK-556-runtime-helpers-in-completion.md) |
| TASK-557 | Keep a pipeline whose last step is not written yet | Complete | 2026-09-29 | 2026-09-29 | [TASK-557](./TASK-557-unfinished-pipeline-step.md) |
| TASK-558 | Read the member-completion context from the token stream | Complete | 2026-09-29 | 2026-09-29 | [TASK-558](./TASK-558-member-context-from-tokens.md) |
| TASK-559 | Report a syntax error after an arm body where TypeScript puts it | Complete | 2026-09-29 | 2026-09-29 | [TASK-559](./TASK-559-syntax-error-after-copied-text.md) |
| TASK-560 | Read a pipeline step with an open list as TypeScript reads the list | Complete | 2026-09-29 | 2026-09-29 | [TASK-560](./TASK-560-unfinished-pipeline-call-step.md) |
| TASK-561 | Check an open document through its faithful projection while it does not parse | Complete | 2026-09-29 | 2026-09-29 | [TASK-561](./TASK-561-typed-check-of-an-open-unparsed-document.md) |
| TASK-562 | Treat a backend that cannot start as unavailable | Complete | 2026-09-29 | 2026-09-29 | [TASK-562](./TASK-562-unstartable-backend-is-unavailable.md) |
| TASK-563 | Leave the output directory out of the TypeScript program | Complete | 2026-09-29 | 2026-09-29 | [TASK-563](./TASK-563-exclude-output-directory-from-program.md) |
| TASK-564 | Keep `--check` from starting the TypeScript backend | Complete | 2026-09-29 | 2026-09-29 | [TASK-564](./TASK-564-check-without-typescript.md) |
| TASK-565 | Share one contextual TypeScript session per project across workers | Complete | 2026-09-29 | 2026-09-29 | [TASK-565](./TASK-565-shared-contextual-session.md) |
| TASK-566 | Write sidecar imports with the source's specifiers | Complete | 2026-09-29 | 2026-09-29 | [TASK-566](./TASK-566-sidecar-source-specifiers.md) |
| TASK-567 | Serve bundler compiles from one persistent ttc server | Complete | 2026-09-29 | 2026-09-29 | [TASK-567](./TASK-567-bundler-compile-server.md) |
| TASK-568 | Leave only ttc's own outputs out of the TypeScript program | Complete | 2026-09-29 | 2026-09-29 | [TASK-568](./TASK-568-exclude-only-ttc-outputs.md) |
| TASK-569 | Answer the server's buffer check without the TypeScript backend | Complete | 2026-09-29 | 2026-09-29 | [TASK-569](./TASK-569-server-check-without-backend.md) |
| TASK-570 | Type a value with no contextual type as TypeScript does at its source position | Complete | 2026-09-29 | 2026-09-29 | [TASK-570](./TASK-570-context-free-storage-writes.md) |
| TASK-576 | Read imported variants from the open buffer in tt's name surfaces | Complete | 2026-09-29 | 2026-09-29 | [TASK-576](./TASK-576-tt-names-read-open-imports.md) |
| TASK-577 | Map a variant's field types and type parameters to the source | Complete | 2026-09-29 | 2026-09-29 | [TASK-577](./TASK-577-variant-field-types-are-mapped.md) |
| TASK-578 | Offer tt completion items only where they are valid, ranked as TypeScript ranks | Complete | 2026-09-29 | 2026-09-29 | [TASK-578](./TASK-578-tt-completion-items-where-valid.md) |
| TASK-579 | Lex an unterminated template interpolation as an expression | Complete | 2026-09-29 | 2026-09-29 | [TASK-579](./TASK-579-unterminated-interpolation-is-an-expression.md) |
| TASK-580 | Report dependency directories apart from files and register each as its bundler expects | Complete | 2026-09-29 | 2026-09-29 | [TASK-580](./TASK-580-dependency-directories.md) |
| TASK-581 | Report esbuild load errors with their watch files | Complete | 2026-09-29 | 2026-09-29 | [TASK-581](./TASK-581-esbuild-load-errors.md) |
| TASK-582 | Keep a shebang first in a declaration sidecar | Complete | 2026-09-29 | 2026-09-29 | [TASK-582](./TASK-582-sidecar-shebang.md) |
| TASK-583 | Answer `--dependencies` and the server's `dependencies` through one implementation | Complete | 2026-09-29 | 2026-09-29 | [TASK-583](./TASK-583-one-dependencies-implementation.md) |
| TASK-571 | Lower every value a `result` return's argument consumes in the return's prelude | Complete | 2026-09-29 | 2026-09-29 | [TASK-571](./TASK-571-values-in-a-result-return-argument.md) |
| TASK-572 | Evaluate a comma operand before a value as a statement | Complete | 2026-09-29 | 2026-09-29 | [TASK-572](./TASK-572-discarded-comma-operands.md) |
| TASK-573 | Keep a method call around a value a member call on its receiver | Complete | 2026-09-29 | 2026-09-30 | [TASK-573](./TASK-573-method-calls-stay-member-calls.md) |
| TASK-574 | Report a postfix pipeline's result mismatch on the whole pipeline | Complete | 2026-09-30 | 2026-09-30 | [TASK-574](./TASK-574-postfix-pipeline-result-anchor.md) |
| TASK-575 | Annotate storage only with names that denote the type's own declarations | Complete | 2026-09-29 | 2026-09-29 | [TASK-575](./TASK-575-annotations-name-their-type-declarations.md) |
| TASK-584 | Infer a join only from values typed by settled storage | Complete | 2026-09-29 | 2026-09-29 | [TASK-584](./TASK-584-joins-wait-for-settled-inputs.md) |
| TASK-585 | Render only TypeScript's assignability diagnostics as type mismatches, about their own subject | Complete | 2026-09-29 | 2026-09-30 | [TASK-585](./TASK-585-assignability-facts-only-for-assignability.md) |
| TASK-586 | Never annotate storage with a type whose cycle the node builder elided | Complete | 2026-09-30 | 2026-09-30 | [TASK-586](./TASK-586-no-elided-cycles-in-annotations.md) |
| TASK-587 | Leave ttc's published outputs out of the TypeScript program | Complete | 2026-09-30 | 2026-09-30 | [TASK-587](./TASK-587-published-outputs-out-of-the-program.md) |
| TASK-588 | Follow configuration discovery in typed watch and dependencies | Complete | 2026-09-30 | 2026-09-30 | [TASK-588](./TASK-588-follow-configuration-discovery.md) |
| TASK-589 | Let an input take over the unedited output its vanished predecessor left | Complete | 2026-09-30 | 2026-09-30 | [TASK-589](./TASK-589-orphaned-output-takeover.md) |
| TASK-590 | Write no declarations from placeholders, and type a malformed variant as the error type | Complete | 2026-09-30 | 2026-09-30 | [TASK-590](./TASK-590-no-declarations-from-placeholders.md) |
| TASK-591 | Forward termination signals from the npm launcher to ttc | Complete | 2026-09-30 | 2026-09-30 | [TASK-591](./TASK-591-launcher-forwards-signals.md) |
| TASK-592 | Draw diagnostic carets at each character's display width | Complete | 2026-09-30 | 2026-09-30 | [TASK-592](./TASK-592-caret-display-width.md) |
| TASK-593 | Run earlier declarators before a later declarator's value | Complete | 2026-09-30 | 2026-09-30 | [TASK-593](./TASK-593-declarator-order-and-scope.md) |
| TASK-594 | Reject a statement value in an enum member initializer | Complete | 2026-09-30 | 2026-09-30 | [TASK-594](./TASK-594-enum-member-initializer-placement.md) |
| TASK-595 | Test a conditional operation's condition where it is evaluated | Complete | 2026-09-30 | 2026-09-30 | [TASK-595](./TASK-595-conditional-operation-narrowing.md) |
| TASK-596 | Keep an asserted value's own type in its storage | Complete | 2026-09-30 | 2026-09-30 | [TASK-596](./TASK-596-asserted-value-storage.md) |
| TASK-597 | Find a `result` block's `try` inside a template interpolation | Complete | 2026-09-30 | 2026-09-30 | [TASK-597](./TASK-597-result-claim-in-template-interpolations.md) |
| TASK-598 | Declare pipeline helpers in a module written with CommonJS syntax | Complete | 2026-09-30 | 2026-09-30 | [TASK-598](./TASK-598-commonjs-module-runtime-helpers.md) |
| TASK-599 | Report a broken `if let` chain once, where it stops | Complete | 2026-09-30 | 2026-09-30 | [TASK-599](./TASK-599-stray-if-let-owner.md) |
| TASK-600 | Reject a for-head value whose initializer reads a head binding | Complete | 2026-09-30 | 2026-09-30 | [TASK-600](./TASK-600-loop-head-binding-references.md) |
| TASK-601 | Lower a value inside a for initializer's operands before the loop | Complete | 2026-09-30 | 2026-09-30 | [TASK-601](./TASK-601-for-initializer-operands.md) |
| TASK-602 | Recover an unfinished `if let` only as far as TypeScript reads its statement | Complete | 2026-09-30 | 2026-09-30 | [TASK-602](./TASK-602-stray-if-let-stays-local.md) |
| TASK-603 | Answer signature help for the source call, never for a generated one | Complete | 2026-09-30 | 2026-09-30 | [TASK-603](./TASK-603-signature-help-for-source-calls.md) |
| TASK-604 | Keep a `try`'s signature help the same while the file has a syntax error | Complete | 2026-09-30 | 2026-09-30 | [TASK-604](./TASK-604-try-signature-help-with-syntax-errors.md) |
| TASK-605 | Keep a match arm whose body is not written yet | Complete | 2026-09-30 | 2026-09-30 | [TASK-605](./TASK-605-arm-without-body.md) |
| TASK-606 | Classify a `.tt` file's source as TypeScript does, with tt's tokens over its constructs | Complete | 2026-09-30 | 2026-09-30 | [TASK-606](./TASK-606-typescript-semantic-tokens.md) |
| TASK-607 | Complete an arm's pattern with what the scrutinee's type admits | Complete | 2026-09-30 | 2026-09-30 | [TASK-607](./TASK-607-pattern-completion-from-the-scrutinee-type.md) |
| TASK-608 | Complete a hand-written `kind` union's tags and fields, never a generated switch's cases | Complete | 2026-09-30 | 2026-09-30 | [TASK-608](./TASK-608-kind-union-patterns-and-generated-switch-cases.md) |
| TASK-609 | Offer `.tt` and `.ttx` modules in import path completion | Complete | 2026-09-30 | 2026-09-30 | [TASK-609](./TASK-609-tt-modules-in-import-path-completion.md) |
| TASK-610 | Go to a built-in tag's or field's declaration in the standard library | Complete | 2026-09-30 | 2026-09-30 | [TASK-610](./TASK-610-builtin-names-go-to-the-standard-library.md) |
| TASK-611 | Answer `textDocument/prepareRename` by the rules rename refuses by | Complete | 2026-09-30 | 2026-09-30 | [TASK-611](./TASK-611-prepare-rename.md) |
| TASK-612 | Name the module an auto-import entry imports from | Complete | 2026-09-30 | 2026-09-30 | [TASK-612](./TASK-612-auto-import-label-details.md) |
| TASK-613 | Pin that a pipeline step being typed answers as its TypeScript equivalent does | Complete | 2026-09-30 | 2026-09-30 | [TASK-613](./TASK-613-pipeline-step-typing-matches-typescript.md) |
| TASK-614 | Check edits made while the configuration was malformed | Complete | 2026-09-30 | 2026-09-30 | [TASK-614](./TASK-614-edits-under-a-malformed-configuration.md) |
| TASK-615 | Refuse a non-Unicode input path before writing, and publish the record first | Complete | 2026-09-30 | 2026-09-30 | [TASK-615](./TASK-615-non-unicode-input-paths.md) |
| TASK-616 | Keep TypeScript's `exclude` semantics for an owned output reached by import | Complete | 2026-09-30 | 2026-09-30 | [TASK-616](./TASK-616-owned-outputs-reached-by-import.md) |
| TASK-617 | Import the standard library in CommonJS syntax from a CommonJS module | Complete | 2026-09-30 | 2026-09-30 | [TASK-617](./TASK-617-commonjs-standard-library.md) |
| TASK-618 | Let a referenced type-check config emit declarations into a cache | Complete | 2026-09-30 | 2026-09-30 | [TASK-618](./TASK-618-referenced-type-configs-emit.md) |
| TASK-619 | Derive `tt:build` from the configured source roots | Complete | 2026-09-30 | 2026-09-30 | [TASK-619](./TASK-619-derived-build-roots.md) |
| TASK-620 | Report an impossible match case at its pattern | Complete | 2026-09-30 | 2026-09-30 | [TASK-620](./TASK-620-impossible-case-at-its-pattern.md) |
| TASK-621 | Read an arm whose guard is not written yet as a malformed arm | Complete | 2026-09-30 | 2026-09-30 | [TASK-621](./TASK-621-arm-guard-not-written-yet.md) |
| TASK-622 | Write a return's suffix after a template literal that ends its statement | Complete | 2026-09-30 | 2026-09-30 | [TASK-622](./TASK-622-return-suffix-after-a-template-literal.md) |
| TASK-623 | Widen only fresh literal types in a value's storage | Complete | 2026-09-30 | 2026-09-30 | [TASK-623](./TASK-623-storage-widens-only-fresh-literals.md) |
| TASK-624 | Accept a `using` declaration in a `for` initializer and a function as an `if` clause | Complete | 2026-09-30 | 2026-09-30 | [TASK-624](./TASK-624-for-using-and-if-function-clause.md) |
| TASK-625 | Keep another file's compiler failure out of the printed file | Complete | 2026-09-30 | 2026-09-30 | [TASK-625](./TASK-625-sibling-projection-failure.md) |
| TASK-626 | Store a literal left operand of a logical operation so the test narrows it | Complete | 2026-09-30 | 2026-09-30 | [TASK-626](./TASK-626-literal-left-operand-narrowing.md) |
| TASK-627 | Keep TypeScript's `unknown` for `try` on an always-failing value, and document it | Complete | 2026-09-30 | 2026-09-30 | [TASK-627](./TASK-627-try-on-an-always-failing-value.md) |
| TASK-628 | Claim a match whose arms reach a guard before any `=>` | Complete | 2026-09-30 | 2026-09-30 | [TASK-628](./TASK-628-only-arm-guard-without-body.md) |
| TASK-629 | Resolve each auto-import entry against its own module | Complete | 2026-09-30 | 2026-09-30 | [TASK-629](./TASK-629-auto-import-entry-identity.md) |
| TASK-630 | Name a stored callee's signature as the source call does | Complete | 2026-09-30 | 2026-09-30 | [TASK-630](./TASK-630-signature-help-for-a-stored-callee.md) |
| TASK-631 | Open completion on TypeScript's trigger characters and let TypeScript decide | Complete | 2026-09-30 | 2026-09-30 | [TASK-631](./TASK-631-typescript-trigger-characters.md) |
| TASK-632 | Complete an expression right after an arm's `=>` | Complete | 2026-09-30 | 2026-09-30 | [TASK-632](./TASK-632-arm-body-after-the-arrow.md) |
| TASK-633 | Fade a payload list whose bindings are all unused | Complete | 2026-09-30 | 2026-09-30 | [TASK-633](./TASK-633-unused-payload-lists.md) |
| TASK-634 | Run case files against multi-artifact baselines | Complete | 2026-09-30 | 2026-09-30 | [TASK-634](./TASK-634-case-runner-baselines.md) |
| TASK-635 | Fail on missing, modified, and unused baselines locally and in CI | Complete | 2026-09-30 | 2026-09-30 | [TASK-635](./TASK-635-baseline-tracking-and-ci.md) |
| TASK-636 | Require a test that fails before the fix, and reviewed baselines | Complete | 2026-09-30 | 2026-09-30 | [TASK-636](./TASK-636-contribution-regression-rules.md) |
| TASK-637 | Replay fuzz crashers as permanent regressions, and mutate the case corpus | Complete | 2026-09-30 | 2026-09-30 | [TASK-637](./TASK-637-fuzz-crashers-as-regressions.md) |
| TASK-638 | Hold TypeScript's own test cases to byte-identical passthrough | Complete | 2026-09-30 | 2026-09-30 | [TASK-638](./TASK-638-typescript-case-passthrough-parity.md) |
| TASK-639 | Pin editor behaviour with fourslash-style cases over both transports | Complete | 2026-09-30 | 2026-09-30 | [TASK-639](./TASK-639-fourslash-style-editor-cases.md) |
| TASK-640 | Leave the rules TypeScript checks after parsing to TypeScript | Complete | 2026-09-30 | 2026-09-30 | [TASK-640](./TASK-640-verbatim-errors-left-to-typescript.md) |
| TASK-641 | Read five TypeScript forms the vendored swc parser rejected | Complete | 2026-09-30 | 2026-09-30 | [TASK-641](./TASK-641-swc-typescript-grammar-gaps.md) |
| TASK-642 | Give a match that mixes tag and literal patterns no single-discriminant dispatch | Complete | 2026-09-30 | 2026-09-30 | [TASK-642](./TASK-642-mixed-pattern-match-dispatch.md) |
| TASK-643 | Read a comment inside a JSX tag as trivia in the lexer facts | Complete | 2026-09-30 | 2026-09-30 | [TASK-643](./TASK-643-comments-inside-jsx-tags.md) |
| TASK-644 | Go to a user variant's tag or field declaration through the engine's definition | Complete | 2026-09-30 | 2026-09-30 | [TASK-644](./TASK-644-engine-definition-of-tt-names.md) |
| TASK-645 | Leave the discriminant out of every completion answer in a payload pattern | Complete | 2026-09-30 | 2026-09-30 | [TASK-645](./TASK-645-payload-completion-without-the-discriminant.md) |
| TASK-646 | Color tt keywords as TypeScript's, with semantic tokens only where the grammar cannot decide | Complete | 2026-09-30 | 2026-09-30 | [TASK-646](./TASK-646-tt-keywords-in-semantic-tokens.md) |
| TASK-647 | Hold an edited project to the answers of a fresh one | Complete | 2026-09-30 | 2026-09-30 | [TASK-647](./TASK-647-incremental-equals-fresh.md) |
| TASK-648 | Baseline the Rust API, the server protocol, and the extension's capabilities | Complete | 2026-09-30 | 2026-09-30 | [TASK-648](./TASK-648-public-surface-baselines.md) |
| TASK-649 | Run a case once per value of a comma-separated option | Complete | 2026-09-30 | 2026-09-30 | [TASK-649](./TASK-649-option-variation-fan-out.md) |
| TASK-650 | Write new baselines beside the reference, and accept them with one command | Complete | 2026-09-30 | 2026-09-30 | [TASK-650](./TASK-650-local-baselines-and-accept.md) |
| TASK-651 | Compare the merge base's diagnostics and output with the change's, over real tt programs | Complete | 2026-09-30 | 2026-09-30 | [TASK-651](./TASK-651-real-world-diagnostic-delta.md) |
| TASK-652 | Execute case programs and hold their output to runtime baselines | Complete | 2026-09-30 | 2026-09-30 | [TASK-652](./TASK-652-runtime-execution-baselines.md) |
| TASK-653 | Reuse a project's contextual materialization while its inputs are unchanged | Complete | 2026-09-30 | 2026-09-30 | [TASK-653](./TASK-653-contextual-materialization-reuse.md) |
| TASK-654 | Read, check, and emit tt syntax of any nesting depth without overflowing the stack, in work linear in the input and output | Complete | 2026-09-30 | 2026-09-30 | [TASK-654](./TASK-654-deeply-nested-tt-syntax.md) |
| TASK-655 | Answer a request under its id when its parameters do not decode, and settle a `null`-id answer in every client | Complete | 2026-09-30 | 2026-09-30 | [TASK-655](./TASK-655-server-answers-without-a-readable-id.md) |
| TASK-656 | Read `#` and `?` in a directory or file name as part of the path in the bundler integration | Complete | 2026-09-30 | 2026-09-30 | [TASK-656](./TASK-656-unplugin-paths-with-hash-or-question-mark.md) |
| TASK-657 | Check an input that exists only as an `--overlay` buffer | Complete | 2026-09-30 | 2026-09-30 | [TASK-657](./TASK-657-overlay-for-an-unsaved-input.md) |
| TASK-658 | Rebuild an untyped watch when a `.tt` file an input imports changes | Complete | 2026-09-30 | 2026-09-30 | [TASK-658](./TASK-658-untyped-watch-imported-files.md) |
| TASK-659 | Read every libtest filter form, run `DIFF` from the root, and always clean up `diagnostic-delta` | Complete | 2026-09-30 | 2026-09-30 | [TASK-659](./TASK-659-baseline-tooling-filters-diff-and-delta.md) |
| TASK-660 | Fix five small CLI and initializer defects, and keep one reported behaviour | Complete | 2026-09-30 | 2026-09-30 | [TASK-660](./TASK-660-minor-cli-defects.md) |
| TASK-661 | Read `val` after a parameter property's modifiers the same way in both checks | Complete | 2026-09-30 | 2026-09-30 | [TASK-661](./TASK-661-val-after-parameter-property-modifier.md) |
| TASK-662 | Make a `flow` optional-chain step the optional call a pipeline makes | Complete | 2026-09-30 | 2026-09-30 | [TASK-662](./TASK-662-flow-optional-member-step.md) |
| TASK-663 | Open a block for a `result` block's statements in an unbraced body | Complete | 2026-09-30 | 2026-09-30 | [TASK-663](./TASK-663-result-block-unbraced-body-try.md) |
| TASK-664 | Keep a binding pattern's implied type off generated storage | Complete | 2026-09-30 | 2026-09-30 | [TASK-664](./TASK-664-binding-pattern-default-storage.md) |
| TASK-665 | Keep a comment directive's line and a statement's JSDoc where TypeScript reads them | Complete | 2026-09-30 | 2026-09-30 | [TASK-665](./TASK-665-directives-and-jsdoc-before-lowered-statements.md) |
| TASK-666 | Decide three reported behaviours: let-else placement, the `if let` head, and payload reads | Complete | 2026-09-30 | 2026-09-30 | [TASK-666](./TASK-666-let-else-placement-if-let-head-payload-reads.md) |
| TASK-667 | Write tt's specifier for a tt module in auto-imports, and reject its served names | Complete | 2026-09-30 | 2026-09-30 | [TASK-667](./TASK-667-tt-module-specifiers.md) |
| TASK-668 | Point `{@link}` targets in documentation at the `.tt` source | Complete | 2026-09-30 | 2026-09-30 | [TASK-668](./TASK-668-link-targets-in-tt-sources.md) |
| TASK-669 | Complete an arm's pattern before its `=>` is written | Complete | 2026-09-30 | 2026-09-30 | [TASK-669](./TASK-669-pattern-completion-before-the-arrow.md) |
| TASK-670 | Publish every typed diagnostic that states a rule no other layer states | Complete | 2026-09-30 | 2026-09-30 | [TASK-670](./TASK-670-publish-every-typed-diagnostic.md) |
| TASK-671 | Report TypeScript that stops before a tt construct as the user's TypeScript | Complete | 2026-09-30 | 2026-09-30 | [TASK-671](./TASK-671-construct-after-unparsable-typescript.md) |
| TASK-672 | Keep TypeScript's deprecated tag on completion entries | Complete | 2026-09-30 | 2026-09-30 | [TASK-672](./TASK-672-deprecated-completion-tag.md) |
| TASK-673 | Name a found union as TypeScript names it in a type mismatch | Complete | 2026-09-30 | 2026-09-30 | [TASK-673](./TASK-673-union-named-by-typescript-in-mismatches.md) |
| TASK-674 | Carry each completion entry's LSP kind from TypeScript to the editor unchanged | Complete | 2026-09-30 | 2026-09-30 | [TASK-674](./TASK-674-lossless-completion-kinds.md) |
| TASK-675 | Baseline what the editor adapter publishes and offers in the editor cases | Complete | 2026-09-30 | 2026-09-30 | [TASK-675](./TASK-675-editor-cases-ask-the-adapter.md) |
| TASK-676 | Export a let-else's bindings when the declaration is exported | Complete | 2026-09-30 | 2026-09-30 | [TASK-676](./TASK-676-exported-let-else.md) |
| TASK-677 | Keep the TypeScript host's stdin blocking so an idle host waits instead of spinning | Complete | 2026-09-30 | 2026-09-30 | [TASK-677](./TASK-677-idle-host-blocking-stdin.md) |
| TASK-678 | Generate a case matrix of tt constructs in host positions, each run against a TypeScript twin | Complete | 2026-09-30 | 2026-09-30 | [TASK-678](./TASK-678-case-matrix-generator.md) |
| TASK-679 | Populate the case matrix for match, try, result, let-else, and if-let | Complete | 2026-09-30 | 2026-09-30 | [TASK-679](./TASK-679-matrix-match-try-result-let-else-if-let.md) |
| TASK-680 | Populate the case matrix for pipelines, flow, val, variant, and .ttx positions | Complete | 2026-09-30 | 2026-09-30 | [TASK-680](./TASK-680-matrix-pipelines-flow-val-variant-ttx.md) |
| TASK-681 | Reject a statement `try` in class code of a class written inside a function | Complete | 2026-09-30 | 2026-09-30 | [TASK-681](./TASK-681-try-in-class-code-inside-function.md) |
| TASK-682 | Report a `try` in a C-style `for` test as try-placement at the `try` | Complete | 2026-09-30 | 2026-09-30 | [TASK-682](./TASK-682-try-in-for-test.md) |
| TASK-683 | Keep the function target of a `try` in a match block arm | Complete | 2026-09-30 | 2026-09-30 | [TASK-683](./TASK-683-try-in-match-block-arm.md) |
| TASK-684 | Lower a `try` nested in an operand of a conditional operation | Complete | 2026-09-30 | 2026-09-30 | [TASK-684](./TASK-684-try-in-conditional-operands.md) |
| TASK-685 | Generate editor cases from the case matrix, each asked against a TypeScript twin | Complete | 2026-09-30 | 2026-09-30 | [TASK-685](./TASK-685-editor-matrix-infrastructure.md) |
| TASK-686 | Populate the editor matrix for every construct and triage each difference from TypeScript | Complete | 2026-09-30 | 2026-09-30 | [TASK-686](./TASK-686-editor-matrix-populate.md) |
| TASK-687 | Leave the declaration being initialized out of completions inside a construct | Complete | 2026-09-30 | 2026-09-30 | [TASK-687](./TASK-687-completion-own-initializer.md) |
| TASK-688 | Offer a function body's keywords in the arms and blocks of a module-level construct | Complete | 2026-09-30 | 2026-09-30 | [TASK-688](./TASK-688-completion-keywords-in-module-level-constructs.md) |
| TASK-689 | Classify every alternative's binding of an or-pattern as a declaration in semantic tokens | Complete | 2026-09-30 | 2026-09-30 | [TASK-689](./TASK-689-or-pattern-binding-semantic-tokens.md) |
| TASK-690 | Emit a single-case variant as its case's object type so TypeScript names it | Complete | 2026-09-30 | 2026-09-30 | [TASK-690](./TASK-690-single-case-variant-alias.md) |
| TASK-691 | End the optional chain of a pipeline head before a postfix step | Complete | 2026-09-30 | 2026-09-30 | [TASK-691](./TASK-691-postfix-step-ends-optional-chain.md) |
| TASK-692 | Write a logical operation's right-operand branch as the operation over its stored operand | Complete | 2026-09-30 | 2026-10-01 | [TASK-692](./TASK-692-logical-operation-result-type.md) |
| TASK-693 | Decide once which coverage question a match asks | Complete | 2026-09-30 | 2026-09-30 | [TASK-693](./TASK-693-one-coverage-question-per-match.md) |
| TASK-694 | Bound a `result` block's `try`s at class code, and name the module reason everywhere | Complete | 2026-09-30 | 2026-09-30 | [TASK-694](./TASK-694-try-in-class-code-inside-result.md) |
| TASK-695 | Report a checker diagnostic on user-written text as TypeScript reports it | Complete | 2026-10-01 | 2026-10-01 | [TASK-695](./TASK-695-typescript-owned-diagnostics.md) |
| TASK-696 | Name the incompatible part of a union as TypeScript names it | Complete | 2026-10-01 | 2026-10-01 | [TASK-696](./TASK-696-partly-incompatible-union.md) |
| TASK-697 | Keep a directive on the JSDoc line it governs when the JSDoc moves to its declaration | Complete | 2026-10-01 | 2026-10-01 | [TASK-697](./TASK-697-jsdoc-and-directive-before-lowered-statement.md) |
| TASK-698 | Point a variant constructor's missing argument at the field it is for | Complete | 2026-10-01 | 2026-10-01 | [TASK-698](./TASK-698-variant-constructor-parameter-origin.md) |
| TASK-699 | Read TypeScript's keyword filter from the served syntax, not from its answer | Complete | 2026-10-01 | 2026-10-01 | [TASK-699](./TASK-699-keyword-filter-from-syntax.md) |
| TASK-700 | Generate a diagnostics matrix that holds every tt code to its range, and test the examples of `ttc explain` | Complete | 2026-10-01 | 2026-10-01 | [TASK-700](./TASK-700-diagnostics-matrix.md) |
| TASK-701 | Hold each diagnostic code to what the editor publishes and the command line reports | Complete | 2026-10-01 | 2026-10-01 | [TASK-701](./TASK-701-editor-diagnostics-surfaces.md) |
| TASK-702 | Keep the comments between match arms, and let a directive there govern its arm | Complete | 2026-10-01 | 2026-10-01 | [TASK-702](./TASK-702-comments-between-match-arms.md) |
| TASK-703 | Convert inline Rust tests to case files by proving each conversion | Complete | 2026-10-01 | 2026-10-01 | [TASK-703](./TASK-703-inline-test-conversion-tooling.md) |
| TASK-704 | Convert the compile suite's inline tests to case files | Complete | 2026-10-01 | 2026-10-01 | [TASK-704](./TASK-704-convert-compile-suite.md) |
| TASK-705 | Convert the integration suite's runtime and type-check tests to case files | Complete | 2026-10-01 | 2026-10-01 | [TASK-705](./TASK-705-convert-integration-suite.md) |
| TASK-706 | Write a value in a statement of a block a conditional operation holds | Complete | 2026-10-01 | 2026-10-01 | [TASK-706](./TASK-706-values-in-statements-under-conditional-operation.md) |
| TASK-707 | Report a statement a `result` block's `}` cuts off as the author's syntax error | Complete | 2026-10-01 | 2026-10-01 | [TASK-707](./TASK-707-result-body-end.md) |
| TASK-708 | Retire `stray-result`, which no `result` block can reach | Complete | 2026-10-01 | 2026-10-01 | [TASK-708](./TASK-708-retire-stray-result.md) |
| TASK-709 | Count a nested alternative's bindings when or-pattern alternatives are compared | Complete | 2026-10-01 | 2026-10-01 | [TASK-709](./TASK-709-nested-or-pattern-bindings.md) |
| TASK-710 | Report a malformed postfix pipeline and a crossing `yield` once | Complete | 2026-10-01 | 2026-10-01 | [TASK-710](./TASK-710-one-diagnostic-per-cause.md) |
| TASK-711 | Report an incomplete fragment in a construct where TypeScript stops | Complete | 2026-10-01 | 2026-10-01 | [TASK-711](./TASK-711-incomplete-fragment-position.md) |
| TASK-712 | Keep the comments written in patterns and in a construct's head | Complete | 2026-10-01 | 2026-10-01 | [TASK-712](./TASK-712-comments-in-patterns.md) |
| TASK-713 | Make the tt-only typed check the full check's tt layer | Complete | 2026-10-01 | 2026-10-01 | [TASK-713](./TASK-713-tt-only-is-the-tt-layer.md) |
| TASK-714 | Word a match's coverage hole the same way on every path | Complete | 2026-10-01 | 2026-10-01 | [TASK-714](./TASK-714-one-match-exhaustiveness-message.md) |
| TASK-715 | Point every `val-mutation` report at the binding's declaration | Complete | 2026-10-01 | 2026-10-01 | [TASK-715](./TASK-715-val-mutation-declaration-label.md) |
| TASK-716 | Read unclosed type-shaped brackets in linear time | Complete | 2026-10-01 | 2026-10-01 | [TASK-716](./TASK-716-linear-type-shaped-lookaheads.md) |
| TASK-717 | Hold `ttc --check-types` to the pinned `tsc` over TypeScript's own test cases | Complete | 2026-10-01 | 2026-10-01 | [TASK-717](./TASK-717-typed-parity-over-typescript-cases.md) |
| TASK-718 | Hold the editor answers to `tsgo --lsp` over TypeScript's fourslash tests | Complete | 2026-10-01 | 2026-10-01 | [TASK-718](./TASK-718-fourslash-editor-parity.md) |
| TASK-719 | Run a tt value in a logical assignment's right operand only when the assignment needs it | Complete | 2026-10-01 | 2026-10-01 | [TASK-719](./TASK-719-logical-assignment-conditional-operand.md) |
| TASK-720 | Lower a returned tt value in an `if let` or let-else block inside a `result` block or match block arm | Complete | 2026-10-01 | 2026-10-01 | [TASK-720](./TASK-720-returned-tt-value-in-nested-exit.md) |
| TASK-721 | Call a pipeline step that names its function directly, so TypeScript resolves its overloads | Complete | 2026-10-01 | 2026-10-01 | [TASK-721](./TASK-721-pipeline-step-resolves-overloads.md) |
| TASK-722 | Judge a pipeline step as the call it makes in the `val` call check | Complete | 2026-10-01 | 2026-10-01 | [TASK-722](./TASK-722-val-pass-through-pipelines.md) |
| TASK-723 | Name a `.ttx` import's output as `tsc` names it under the project's `jsx` option | Complete | 2026-10-01 | 2026-10-01 | [TASK-723](./TASK-723-ttx-import-follows-jsx-emit.md) |
| TASK-724 | Report `=>` after a later parenthesized item instead of asserting | Complete | 2026-10-01 | 2026-10-01 | [TASK-724](./TASK-724-arrow-after-a-later-parenthesized-item.md) |
| TASK-725 | One exhaustiveness rule on every surface, and `in` inside a pipeline head | Complete | 2026-10-01 | 2026-10-01 | [TASK-725](./TASK-725-one-exhaustiveness-rule-and-in-heads.md) |
| TASK-726 | Report a configuration diagnostic at its range in `tsconfig.json` | Complete | 2026-10-01 | 2026-10-01 | [TASK-726](./TASK-726-configuration-diagnostic-ranges.md) |
| TASK-727 | Stop at the stage where `tsc` stops | Complete | 2026-10-01 | 2026-10-01 | [TASK-727](./TASK-727-diagnostic-stages.md) |
| TASK-728 | Report declaration diagnostics as `tsc` does | Complete | 2026-10-01 | 2026-10-01 | [TASK-728](./TASK-728-declaration-diagnostics.md) |
| TASK-729 | Name a `.tt` module as TypeScript names it | Complete | 2026-10-01 | 2026-10-01 | [TASK-729](./TASK-729-module-names.md) |
| TASK-730 | Keep a declaration map's source in the fourslash comparison | Complete | 2026-10-01 | 2026-10-01 | [TASK-730](./TASK-730-declaration-map-sources.md) |
| TASK-731 | Hold the same documents open on both sides of the editor comparison | Complete | 2026-10-01 | 2026-10-01 | [TASK-731](./TASK-731-symmetric-open-documents.md) |
| TASK-732 | Verify PR 131 and fix yield scaling and else-continuation comments | In progress | 2026-10-01 | — | [TASK-732](./TASK-732-pr-131-follow-up.md) |
| TASK-733 | Preserve authored declaration-map target coordinates | Complete | 2026-10-02 | 2026-10-03 | [TASK-733](./TASK-733-declaration-map-coordinates.md) |
| TASK-734 | Use TypeScript file identities in reachability and contextual dependencies | Complete | 2026-10-02 | 2026-10-03 | [TASK-734](./TASK-734-oracle-file-identities.md) |

| TASK-735 | Design an authored-source service contract | Complete | 2026-10-03 | 2026-10-03 | [TASK-735](./TASK-735-source-serving-contract.md) |

| TASK-736 | Make path verification portable on macOS | Complete | 2026-10-03 | 2026-10-03 | [TASK-736](./TASK-736-portable-path-tests.md) |

| TASK-737 | Serve authored buffers with their contextual projections | Complete | 2026-10-03 | 2026-10-03 | [TASK-737](./TASK-737-authored-source-service.md) |

| TASK-738 | Exercise an expanding mixed-source React application in VS Code | Complete | 2026-10-03 | 2026-10-03 | [TASK-738](./TASK-738-react-vscode-dogfood.md) |
| TASK-739 | Check val parameters of functions whose return type has type arguments | Complete | 2026-10-03 | 2026-10-03 | [TASK-739](./TASK-739-val-generic-return-type.md) |

| TASK-740 | Design a behavior-preserving refactoring program | Complete | 2026-10-03 | 2026-10-03 | [TASK-740](./TASK-740-behavior-preserving-refactoring-design.md) |

| TASK-741 | Isolate server response projection | Complete | 2026-10-03 | 2026-10-03 | [TASK-741](./TASK-741-server-response-projection.md) |

| TASK-742 | Isolate service response projections | Complete | 2026-10-04 | 2026-10-04 | [TASK-742](./TASK-742-service-response-projections.md) |

| TASK-743 | Isolate target placement diagnostics | Complete | 2026-10-04 | 2026-10-04 | [TASK-743](./TASK-743-target-placement-diagnostics.md) |

| TASK-744 | Isolate recovery source projection | Complete | 2026-10-04 | 2026-10-04 | [TASK-744](./TASK-744-recovery-projection.md) |

| TASK-745 | Isolate language service text presentation | Complete | 2026-10-04 | 2026-10-04 | [TASK-745](./TASK-745-service-presentation.md) |

| TASK-746 | Isolate project completion operations | In progress | 2026-10-04 | — | [TASK-746](./TASK-746-completion-operations.md) |

| TASK-747 | Isolate service target coordinate mapping | In progress | 2026-10-04 | — | [TASK-747](./TASK-747-target-coordinates.md) |

| TASK-748 | Isolate match arm list recognition and recovery | In progress | 2026-10-04 | — | [TASK-748](./TASK-748-match-arm-lists.md) |

| TASK-749 | Isolate projection segment representation | In progress | 2026-10-04 | — | [TASK-749](./TASK-749-projection-segments.md) |

| TASK-750 | Isolate source rewrite records and local edit helpers | In progress | 2026-10-04 | — | [TASK-750](./TASK-750-source-rewrite-records.md) |

| TASK-751 | Isolate editor diagnostic symbol and fix projections | In progress | 2026-10-04 | — | [TASK-751](./TASK-751-lsp-projections.md) |

| TASK-752 | Separate engine wire types from session transport | In progress | 2026-10-04 | — | [TASK-752](./TASK-752-engine-protocol-types.md) |

| TASK-753 | Isolate bundler module ID recognition | In progress | 2026-10-04 | — | [TASK-753](./TASK-753-bundler-module-ids.md) |

| TASK-754 | Separate website highlighting from artifact writes | In progress | 2026-10-04 | — | [TASK-754](./TASK-754-website-highlighting.md) |

| TASK-755 | Separate deliberation formatting from execution | In progress | 2026-10-04 | — | [TASK-755](./TASK-755-deliberation-formatting.md) |

| TASK-756 | Isolate baseline run selection | In progress | 2026-10-04 | — | [TASK-756](./TASK-756-baseline-selection.md) |

| TASK-757 | Complete the refactoring roadmap audit and validation | In progress | 2026-10-04 | — | [TASK-757](./TASK-757-refactoring-final-audit.md) |

| TASK-758 | Preserve the Project API layout after completion extraction | In progress | 2026-10-04 | — | [TASK-758](./TASK-758-preserve-project-api-layout.md) |

| TASK-759 | Preserve editor structure during incomplete syntax | Complete | 2026-10-05 | 2026-10-05 | [TASK-759](./TASK-759-structural-editor-recovery.md) |

| TASK-760 | Review and correct structural editor recovery | Complete | 2026-10-05 | 2026-10-05 | [TASK-760](./TASK-760-review-structural-editor-recovery.md) |

| TASK-761 | Preserve template boundaries during editor recovery | Complete | 2026-10-05 | 2026-10-05 | [TASK-761](./TASK-761-editor-recovery-template-boundaries.md) |

| TASK-762 | Audit structural editor recovery for regressions | Complete | 2026-10-05 | 2026-10-05 | [TASK-762](./TASK-762-editor-recovery-regression-audit.md) |

| TASK-763 | Validate editor buffers per file, lazily and cancellably | Complete | 2026-10-05 | 2026-10-05 | [TASK-763](./TASK-763-editor-validation-scheduling.md) |

| TASK-764 | Fix defects found by a CLI audit | Complete | 2026-10-05 | 2026-10-05 | [TASK-764](./TASK-764-cli-audit-defects.md) |

| TASK-765 | Keep valid TypeScript out of tt claims and rewrites | Complete | 2026-10-05 | 2026-10-05 | [TASK-765](./TASK-765-passthrough-claim-defects.md) |

| TASK-766 | Fix defects found by a compiler audit | Complete | 2026-10-05 | 2026-10-05 | [TASK-766](./TASK-766-compiler-audit-defects.md) |

| TASK-767 | Fix defects found by an editor audit | Complete | 2026-10-05 | 2026-10-06 | [TASK-767](./TASK-767-editor-audit-defects.md) |

| TASK-768 | Fix defects found by the second audit | Complete | 2026-10-06 | 2026-10-06 | [TASK-768](./TASK-768-editor-audit-round-two.md) |

| TASK-769 | Fix defects found by the third audit | Complete | 2026-10-06 | 2026-10-06 | [TASK-769](./TASK-769-third-audit.md) |

| TASK-770 | Fix defects found by the fourth audit | Complete | 2026-10-06 | 2026-10-06 | [TASK-770](./TASK-770-fourth-audit.md) |
| TASK-771 | Keep a logical test's narrowing and fix the fourth audit's remaining editor findings | Complete | 2026-10-06 | 2026-10-06 | [TASK-771](./TASK-771-narrowing-and-editor-cost.md) |
| TASK-772 | Fix the deferred findings of earlier audits | Complete | 2026-10-06 | 2026-10-06 | [TASK-772](./TASK-772-deferred-findings.md) |
| TASK-773 | Fix defects found by the fifth audit | Complete | 2026-10-06 | 2026-10-07 | [TASK-773](./TASK-773-fifth-audit.md) |
| TASK-774 | Make the evaluation protocol linear in the tt values of an expression | Complete | 2026-10-07 | 2026-10-07 | [TASK-774](./TASK-774-linear-evaluation-protocol.md) |
| TASK-775 | Judge a match's exhaustiveness on the typed path by the cases its value can still be | Cancelled | 2026-10-07 | 2026-10-07 | [TASK-775](./TASK-775-typed-exhaustiveness-over-narrowed-cases.md) |
| TASK-776 | Lower an expression's tt values over one shared evaluation tree | Complete | 2026-10-07 | 2026-10-07 | [TASK-776](./TASK-776-shared-evaluation-tree.md) |
| TASK-777 | Give a value in a nested concise arrow body its layout scope | Complete | 2026-10-07 | 2026-10-07 | [TASK-777](./TASK-777-nested-concise-arrow-layout-scope.md) |
| TASK-778 | Pin the TypeScript-twin parity of an `@tt/std` case as a clean checkout answers it | Complete | 2026-10-07 | 2026-10-07 | [TASK-778](./TASK-778-twin-parity-without-stray-std.md) |
| TASK-779 | Share the pattern analysis' declaration entries across the scopes it narrows | Complete | 2026-10-07 | 2026-10-07 | [TASK-779](./TASK-779-shared-pattern-table-entries.md) |
| TASK-780 | Fix the sixth audit's command-line findings | Complete | 2026-10-07 | 2026-10-07 | [TASK-780](./TASK-780-sixth-audit-cli.md) |
| TASK-781 | Fix the sixth audit's compiler findings | Complete | 2026-10-07 | 2026-10-07 | [TASK-781](./TASK-781-sixth-audit-compiler.md) |
| TASK-782 | Fix the sixth audit's editor findings | Complete | 2026-10-07 | 2026-10-07 | [TASK-782](./TASK-782-sixth-audit-editor.md) |
| TASK-783 | Fix the seventh audit's command-line findings | Complete | 2026-10-07 | 2026-10-07 | [TASK-783](./TASK-783-seventh-audit-cli.md) |
| TASK-784 | Fix two regressions of TASK-781 found by the seventh audit | Complete | 2026-10-07 | 2026-10-07 | [TASK-784](./TASK-784-super-optional-call-reference.md) |
| TASK-785 | Remove the entity-name set that slowed every compile | Complete | 2026-10-07 | 2026-10-07 | [TASK-785](./TASK-785-entity-name-prefilter.md) |
| TASK-786 | Keep authored comments inside the forms a lowering rebuilds | Complete | 2026-10-07 | 2026-10-07 | [TASK-786](./TASK-786-authored-gaps-in-rebuilt-forms.md) |
| TASK-787 | Fix the seventh audit's remaining compiler findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-787](./TASK-787-seventh-audit-compiler.md) |
| TASK-788 | Fix the seventh audit's editor findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-788](./TASK-788-seventh-audit-editor.md) |
| TASK-789 | Recover the first-snapshot time this branch lost to main | Complete | 2026-10-08 | 2026-10-08 | [TASK-789](./TASK-789-first-snapshot-regression.md) |
| TASK-790 | Fix the round-eight compiler findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-790](./TASK-790-round-eight-compiler-findings.md) |
| TASK-791 | Fix the round-eight CLI findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-791](./TASK-791-round-eight-cli-findings.md) |
| TASK-792 | Fix the round-eight editor findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-792](./TASK-792-round-eight-editor-findings.md) |
| TASK-793 | Fix the round-nine CLI findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-793](./TASK-793-round-nine-cli-findings.md) |
| TASK-794 | Fix the round-nine compiler findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-794](./TASK-794-round-nine-compiler-findings.md) |
| TASK-795 | Fix the round-nine editor findings | Complete | 2026-10-08 | 2026-10-08 | [TASK-795](./TASK-795-round-nine-editor-findings.md) |
| TASK-796 | Carry out the round-nine design decisions | Complete | 2026-10-08 | 2026-10-08 | [TASK-796](./TASK-796-round-nine-decisions.md) |
| TASK-797 | Bound the checker requests of contextual storage | Complete | 2026-10-08 | 2026-10-09 | [TASK-797](./TASK-797-contextual-checker-round-trips.md) |
| TASK-798 | Project only the candidates the program contains | Complete | 2026-10-09 | 2026-10-09 | [TASK-798](./TASK-798-project-only-program-members.md) |
| TASK-799 | Show typed-parity paths outside the case as the CLI does | Complete | 2026-10-13 | 2026-10-14 | [TASK-799](./TASK-799-typed-parity-paths-outside-the-case.md) |
| TASK-800 | Fix the crashes the scheduled mutation pass found | Complete | 2026-10-13 | 2026-10-14 | [TASK-800](./TASK-800-scheduled-mutation-crashes.md) |
| TASK-801 | Keep a snapshot's files in source path order | Complete | 2026-10-14 | 2026-10-14 | [TASK-801](./TASK-801-snapshot-files-in-path-order.md) |
| TASK-802 | Regenerate the verify-failed matrix baseline TASK-764 left stale | Complete | 2026-10-14 | 2026-10-14 | [TASK-802](./TASK-802-stale-verify-failed-matrix-baseline.md) |
| TASK-803 | Drop a suggestion that covers a construct's glue again | Complete | 2026-10-14 | 2026-10-14 | [TASK-803](./TASK-803-suggestion-over-construct-glue.md) |
| TASK-804 | List the incremental differences the TypeScript service causes | Complete | 2026-10-14 | 2026-10-14 | [TASK-804](./TASK-804-incremental-differences-list.md) |
| TASK-805 | Record the pipeline step completion TypeScript's `Symbol` entry differs in | Complete | 2026-10-14 | 2026-10-14 | [TASK-805](./TASK-805-pipeline-step-symbol-completion.md) |
| TASK-806 | Keep an arm after one that always matches out of the conditional-expression form | Complete | 2026-10-14 | 2026-10-14 | [TASK-806](./TASK-806-arm-after-total-arm-inline.md) |
| TASK-807 | Regenerate the matrix diagnostic baselines left stale since TASK-514 | Complete | 2026-10-14 | 2026-10-14 | [TASK-807](./TASK-807-stale-matrix-diagnostic-baselines.md) |
| TASK-808 | Run the test gates on pull requests only, not on the deploy path | Complete | 2026-10-14 | 2026-10-14 | [TASK-808](./TASK-808-deploy-path-ci.md) |
| TASK-809 | Move to TypeScript 7.1.2 | Complete | 2026-12-23 | 2026-12-23 | [TASK-809](./TASK-809-typescript-7-1-2.md) |
| TASK-810 | Build the macOS release binaries on Intel runners | Complete | 2026-12-24 | 2026-12-24 | [TASK-810](./TASK-810-intel-macos-runners.md) |
| TASK-811 | Record an evaluation of the architecture and of real development use | Complete | 2026-12-25 | 2026-12-25 | [TASK-811](./TASK-811-language-evaluation.md) |
| TASK-812 | Keep a payload's declared fields when the scrutinee has no type | Complete | 2026-12-30 | 2026-12-30 | [TASK-812](./TASK-812-payload-fields-without-a-scrutinee-type.md) |
| TASK-813 | Fail a workflow step when a command inside a pipeline fails | Complete | 2026-12-30 | 2026-12-30 | [TASK-813](./TASK-813-workflow-pipefail.md) |
| TASK-814 | Let every exhaustive sweep of `Soak` finish | Complete | 2026-12-30 | 2026-12-30 | [TASK-814](./TASK-814-soak-exhaustive-sweeps.md) |
| TASK-815 | Regenerate the editor matrix baselines TypeScript 7.1.2 moved | Complete | 2026-12-30 | 2026-12-30 | [TASK-815](./TASK-815-editor-matrix-library-lines.md) |

## Next task number

**TASK-816**
