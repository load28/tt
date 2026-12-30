//! An edited project answers as a freshly opened one does.
//!
//! TypeScript checks its incremental parser by parsing the same new text
//! twice, once from scratch and once from the old tree and the change, and
//! requiring the same tree and the same diagnostics
//! (`src/testRunner/unittests/incrementalParser.ts`, `compareTrees`, with
//! `insertCode` and `deleteCode` typing and deleting one character at a
//! time). The engine's incremental state is larger than a tree: projections
//! kept per content version, the semantic cache, the pattern-analysis
//! cache, and a TypeScript language service fed one change at a time. This
//! suite holds all of it to the same rule.
//!
//! Each sample opens a case or fixture project in a [`Workspace`], applies
//! a seeded sequence of edits to one document as an editor sends them,
//! asking the engine a question between some of the edits, and then
//! records the diagnostics, the emitted TypeScript, the service
//! diagnostics, the semantic tokens, and hover, definition and completion
//! at fixed points of the final text. A second workspace opened on the
//! final text must record the same.
//!
//! A pull request runs a fixed-seed sample; `TT_INCREMENTAL=all` runs every
//! sample, `TT_INCREMENTAL=<count>` and `TT_INCREMENTAL_SEED=<number>`
//! choose another sample, and `TT_INCREMENTAL_ONLY=<sample>` runs the one a
//! failure names.
//!
//! `tests/incremental-differences.txt` lists the units whose edited project
//! is known to answer differently, by case and unit name (`<case>#<unit>`),
//! so a line survives cases added to the corpus. A `stable` line expects a
//! difference, and a run of every sample fails when none of the unit's
//! samples differs. An `unstable` line, for an answer TypeScript does not
//! give on every run, could accept only either outcome, so a sweep does not
//! run the unit's samples; `TT_INCREMENTAL_ONLY` still does.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::cases::{self, DEFAULT_TSCONFIG, Unit, is_tt};
use common::{Workspace, toolchain};
use ttc::engine::{CheckRequest, Engine, Position, Workspace as EngineWorkspace};

const SEED: u64 = 0x7474_696e_6372_656d;
const SAMPLE: usize = 8;
const SEQUENCES: u64 = 3;
const LONGEST_SPAN: usize = 12;
const HOVER_POINTS: usize = 8;

#[test]
fn recovery_sequences_keep_independent_answers_at_every_revision() {
    if !toolchain() {
        return;
    }
    for (extension, mapped) in [("tt", false), ("ttx", false), ("tt", true), ("ttx", true)] {
        let disk = Workspace::in_repo("recovery-incremental");
        let dir = disk.path().canonicalize().unwrap();
        fs::write(dir.join("tsconfig.json"), DEFAULT_TSCONFIG).unwrap();
        if mapped {
            common::installed_mapper::install(&dir);
        }
        let path = dir.join(format!("provider.{extension}"));
        let consumer = dir.join(format!("consumer.{extension}"));
        let consumer_text =
            format!("import {{ later }} from './provider.{extension}';\nlater.toUpperCase();\n");
        fs::write(&consumer, &consumer_text).unwrap();
        let mut edited = EngineWorkspace::new(Engine::new(None));
        let mut fragments = vec![
            "const broken = 1;",
            "const broken = ;",
            "const broken = subject.",
            "const broken = f(",
            "const broken = [",
            "const broken = { value:",
            "type Broken = { x: ;",
            "type Broken = Array<",
            "const broken = 1 +",
            "const broken = f<",
        ];
        if extension == "ttx" {
            fragments.extend([
                "const broken = <div title={ } />;",
                "const broken = <div><span {match (subject) { Idle => 1, Busy => 2 }}</div>;",
            ]);
        }
        fragments.push("const broken = 1;");
        for fragment in fragments {
            let text = format!(
                "variant Status {{ Idle, Busy }}\ndeclare const subject: Status;\ndeclare function f(...xs: unknown[]): unknown;\n{fragment}\nconst a = match (subject) {{ Idle => 1, Busy => 2 }};\nconst b = match (subject) {{ Idle => 3, Busy => 4 }};\nexport const later = '정상';\nconst wrong: number = 'wrong';\nlater.toUpperCase();\n"
            );
            // Disk and open-buffer revisions deliberately differ after the
            // first state: consumers must read the current provider overlay.
            if !path.exists() {
                fs::write(&path, &text).unwrap();
            }
            edited.open_document(&path, text.clone()).unwrap();
            edited
                .open_document(&consumer, consumer_text.clone())
                .unwrap();
            let cursor = text.rfind("later.toUpperCase").unwrap() + "later.".len();
            let at = position(&text, cursor);
            let answers = completion(&mut edited, &path, at);
            assert!(
                answers.contains("toUpperCase"),
                "{extension}: {fragment}: {answers}"
            );
            let diagnostics = edited
                .project_for(&path)
                .unwrap()
                .service_diagnostics(&path)
                .unwrap();
            assert!(
                diagnostics.iter().any(|d| d.code == 2322),
                "{fragment}: {diagnostics:?}"
            );
            assert!(
                !diagnostics
                    .iter()
                    .any(|d| d.message.contains("$tt_")
                        || d.message.contains("Cannot find name 'let'")),
                "recovery must not manufacture generated-code errors: {fragment}: {diagnostics:?}"
            );
            assert!(
                edited
                    .project_for(&consumer)
                    .unwrap()
                    .service_diagnostics(&consumer)
                    .unwrap()
                    .is_empty(),
                "the independent export remains available: {fragment}"
            );
            let hover_at = position(&text, cursor - "later.".len());
            assert!(
                edited
                    .project_for(&path)
                    .unwrap()
                    .hover(&path, hover_at)
                    .unwrap()
                    .is_some()
            );
            assert!(
                !edited
                    .project_for(&path)
                    .unwrap()
                    .definition(&path, hover_at)
                    .unwrap()
                    .is_empty()
            );
            let units = [path.clone(), consumer.clone()];
            let observed = observe(&mut edited, &dir, &path, &units, &text, cursor);
            let mut fresh = EngineWorkspace::new(Engine::new(None));
            fresh.open_document(&path, text.clone()).unwrap();
            fresh
                .open_document(&consumer, consumer_text.clone())
                .unwrap();
            assert_eq!(
                observed,
                observe(&mut fresh, &dir, &path, &units, &text, cursor),
                "{extension}: {fragment}"
            );
        }
    }
}

#[test]
fn recovery_retains_immediate_exports_in_both_service_arrangements() {
    if !toolchain() {
        return;
    }
    for mapped in [false, true] {
        let disk = Workspace::in_repo("recovery-exports");
        let dir = disk.path().canonicalize().unwrap();
        fs::write(dir.join("tsconfig.json"), DEFAULT_TSCONFIG).unwrap();
        if mapped {
            common::installed_mapper::install(&dir);
        }
        let path = dir.join("provider.tt");
        let consumer = dir.join("consumer.tt");
        let consumer_text =
            "import { good } from './provider.tt'; const ok: number = good; export { ok };";
        fs::write(&consumer, consumer_text).unwrap();
        for broken in [
            "type Bad = { x: ;",
            "interface Bad { x: ;",
            "type Bad = Array<",
            "const broken =",
            "const broken = 1 +",
            "const broken = f<",
            "const broken = obj.",
        ] {
            let text = format!(
                "declare const flag: boolean;\ndeclare const obj: {{ x: number }};\ndeclare function f(): void;\n{broken}\nexport const good = match (flag) {{ true => 1, false => 2 }};\n"
            );
            fs::write(&path, &text).unwrap();
            let mut workspace = EngineWorkspace::new(Engine::new(None));
            workspace.open_document(&path, text).unwrap();
            workspace
                .open_document(&consumer, consumer_text.to_string())
                .unwrap();
            let diagnostics = workspace
                .project_for(&consumer)
                .unwrap()
                .service_diagnostics(&consumer)
                .unwrap();
            assert!(
                diagnostics.is_empty(),
                "mapped={mapped}, {broken}: {diagnostics:?}"
            );
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

struct Input {
    name: String,
    units: Vec<Unit>,
}

fn corpus() -> Vec<Input> {
    let mut out = Vec::new();
    let mut files = Vec::new();
    for suite in ["compiler", "conformance"] {
        cases::files(&root().join("tests/cases").join(suite), &mut files);
    }
    files.sort();
    let generated = root().join("tests/cases/conformance/matrix");
    for path in files {
        if path.starts_with(&generated) {
            continue;
        }
        let text = fs::read_to_string(&path).expect("readable case");
        let file_name = path.file_name().unwrap().to_string_lossy().into_owned();
        let parsed = cases::parse(&text, &file_name, &path);
        out.push(Input {
            name: relative(&path),
            units: parsed.units,
        });
    }
    for suite in ["emit", "diagnostic"] {
        let mut dirs: Vec<PathBuf> = fs::read_dir(root().join("tests/fixtures").join(suite))
            .expect("fixture directory")
            .map(|entry| entry.expect("fixture entry").path())
            .filter(|path| path.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            for name in ["input.tt", "input.ttx"] {
                let path = dir.join(name);
                if let Ok(content) = fs::read_to_string(&path) {
                    out.push(Input {
                        name: relative(&path),
                        units: vec![Unit {
                            name: name.to_string(),
                            content,
                        }],
                    });
                }
            }
        }
    }
    out
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[derive(Clone)]
struct Sample {
    input: usize,
    unit: usize,
    seed: u64,
}

fn label(inputs: &[Input], sample: &Sample) -> String {
    let input = &inputs[sample.input];
    format!(
        "{}#{}#{:x}",
        input.name, input.units[sample.unit].name, sample.seed
    )
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn every_sample(inputs: &[Input]) -> Vec<Sample> {
    let mut all = Vec::new();
    for (input, entry) in inputs.iter().enumerate() {
        for (unit, file) in entry.units.iter().enumerate() {
            if !is_tt(Path::new(&file.name)) || file.content.is_empty() {
                continue;
            }
            for sequence in 0..SEQUENCES {
                let mut state = SEED ^ (input as u64) << 32 ^ (unit as u64) << 16 ^ sequence;
                all.push(Sample {
                    input,
                    unit,
                    seed: splitmix(&mut state),
                });
            }
        }
    }
    all
}

struct Request {
    only: Option<String>,
    count: String,
    seed: Option<u64>,
}

impl Request {
    fn from_env() -> Self {
        Request {
            only: std::env::var("TT_INCREMENTAL_ONLY")
                .ok()
                .filter(|value| !value.is_empty()),
            count: std::env::var("TT_INCREMENTAL").unwrap_or_default(),
            seed: std::env::var("TT_INCREMENTAL_SEED")
                .ok()
                .and_then(|value| value.parse().ok()),
        }
    }

    fn is_every_sample(&self) -> bool {
        self.only.is_none() && self.count == "all"
    }
}

fn samples(
    inputs: &[Input],
    all: Vec<Sample>,
    listed: &BTreeMap<String, Listed>,
    request: &Request,
) -> (Vec<Sample>, String) {
    if let Some(only) = &request.only {
        let chosen: Vec<Sample> = all
            .into_iter()
            .filter(|sample| label(inputs, sample) == *only)
            .collect();
        assert!(!chosen.is_empty(), "no sample is named {only}");
        return (chosen, format!("the sample {only}"));
    }
    let (undecided, all): (Vec<Sample>, Vec<Sample>) = all.into_iter().partition(|sample| {
        listed
            .get(&unit_key(inputs, sample))
            .is_some_and(|entry| !entry.stable)
    });
    let left_out = undecided.len();
    let total = all.len();
    if request.is_every_sample() {
        return (
            all,
            format!("all {total} samples, {left_out} of `unstable` units left out"),
        );
    }
    let count = request.count.parse().unwrap_or(SAMPLE).min(total);
    let mut state = request.seed.unwrap_or(SEED);
    let mut indices: Vec<usize> = (0..total).collect();
    for i in 0..count {
        let j = i + (splitmix(&mut state) % (total - i) as u64) as usize;
        indices.swap(i, j);
    }
    let mut chosen: Vec<usize> = indices[..count].to_vec();
    chosen.sort_unstable();
    (
        chosen.into_iter().map(|i| all[i].clone()).collect(),
        format!("{count} of {total} samples"),
    )
}

#[derive(Clone, Copy, Debug)]
enum Query {
    Nothing,
    Check,
    ServiceDiagnostics,
    Hover,
    Completion,
    Tokens,
}

struct Step {
    text: String,
    cursor: usize,
    query: Query,
}

struct Script {
    summary: String,
    steps: Vec<Step>,
}

fn boundaries(text: &str) -> Vec<usize> {
    let mut out: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    out.push(text.len());
    out
}

fn span(text: &str, state: &mut u64) -> (usize, usize) {
    let bounds = boundaries(text);
    if bounds.len() < 2 {
        return (0, 0);
    }
    let start = (splitmix(state) % (bounds.len() - 1) as u64) as usize;
    let chars = 1 + (splitmix(state) % LONGEST_SPAN as u64) as usize;
    let end = (start + chars).min(bounds.len() - 1);
    (bounds[start], bounds[end])
}

fn query(state: &mut u64) -> Query {
    match splitmix(state) % 10 {
        0..=3 => Query::Nothing,
        4 | 5 => Query::Check,
        6 => Query::ServiceDiagnostics,
        7 => Query::Hover,
        8 => Query::Completion,
        _ => Query::Tokens,
    }
}

fn script(original: &str, seed: u64) -> Script {
    let mut state = seed;
    let mut steps = Vec::new();
    let mut text = original.to_string();
    let summary;
    match splitmix(&mut state) % 3 {
        0 => {
            let (start, end) = span(&text, &mut state);
            let removed = text[start..end].to_string();
            summary = format!("retype {start}..{end} {removed:?}");
            let mut cursor = end;
            while cursor > start {
                let previous = text[..cursor].char_indices().last().unwrap().0;
                text.replace_range(previous..cursor, "");
                cursor = previous;
                steps.push(Step {
                    text: text.clone(),
                    cursor,
                    query: query(&mut state),
                });
            }
            for c in removed.chars() {
                text.insert(cursor, c);
                cursor += c.len_utf8();
                steps.push(Step {
                    text: text.clone(),
                    cursor,
                    query: query(&mut state),
                });
            }
        }
        1 => {
            let (start, end) = span(&text, &mut state);
            let (from, to) = span(&text, &mut state);
            let donor = text[from..to].to_string();
            summary = format!("replace {start}..{end} with {from}..{to} {donor:?}");
            text.replace_range(start..end, "");
            steps.push(Step {
                text: text.clone(),
                cursor: start,
                query: query(&mut state),
            });
            let mut cursor = start;
            for c in donor.chars() {
                text.insert(cursor, c);
                cursor += c.len_utf8();
                steps.push(Step {
                    text: text.clone(),
                    cursor,
                    query: query(&mut state),
                });
            }
        }
        _ => {
            let lines: Vec<(usize, usize)> = line_spans(&text);
            let (from, to) = lines[(splitmix(&mut state) % lines.len() as u64) as usize];
            let (at, _) = lines[(splitmix(&mut state) % lines.len() as u64) as usize];
            let pasted = format!("{}\n", &text[from..to]);
            text.insert_str(at, &pasted);
            steps.push(Step {
                text: text.clone(),
                cursor: at + pasted.len(),
                query: query(&mut state),
            });
            let (start, end) = span(&text, &mut state);
            summary = format!("paste line {from}..{to} at {at}, then delete {start}..{end}");
            text.replace_range(start..end, "");
            steps.push(Step {
                text: text.clone(),
                cursor: start,
                query: query(&mut state),
            });
        }
    }
    Script { summary, steps }
}

fn line_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            out.push((start, i));
            start = i + 1;
        }
    }
    out.push((start, text.len()));
    out
}

fn position(text: &str, offset: usize) -> Position {
    let before = &text[..offset];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    Position {
        line: before.matches('\n').count() as u32,
        character: before[line_start..].encode_utf16().count() as u32,
    }
}

fn identifier_starts(text: &str) -> Vec<usize> {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let bytes = text.as_bytes();
    (0..bytes.len())
        .filter(|&i| {
            (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') && (i == 0 || !word(bytes[i - 1]))
        })
        .collect()
}

fn points(text: &str, cursor: usize) -> (Vec<usize>, Vec<usize>) {
    let starts = identifier_starts(text);
    let mut hover: Vec<usize> = if starts.len() <= HOVER_POINTS {
        starts.clone()
    } else {
        (0..HOVER_POINTS)
            .map(|k| starts[k * starts.len() / HOVER_POINTS])
            .collect()
    };
    hover.push(cursor);
    hover.sort_unstable();
    hover.dedup();
    let mut completion = vec![cursor];
    if let Some(dot) = text.find('.') {
        completion.push(dot + 1);
    }
    completion.sort_unstable();
    completion.dedup();
    (hover, completion)
}

fn ask(
    workspace: &mut EngineWorkspace,
    dir: &Path,
    path: &Path,
    text: &str,
    cursor: usize,
    what: Query,
) -> String {
    let at = position(text, cursor);
    match what {
        Query::Nothing => String::new(),
        Query::Check => check(workspace, dir, path),
        Query::ServiceDiagnostics => {
            let project = workspace.project_for(path).expect("a project");
            format!("{:?}", project.service_diagnostics(path))
        }
        Query::Hover => {
            let project = workspace.project_for(path).expect("a project");
            format!("{:?}", project.hover(path, at))
        }
        Query::Completion => completion(workspace, path, at),
        Query::Tokens => {
            let project = workspace.project_for(path).expect("a project");
            format!("{:?}", project.semantic_tokens(path))
        }
    }
}

fn check(workspace: &mut EngineWorkspace, dir: &Path, path: &Path) -> String {
    let project = workspace.project_for(path).expect("a project");
    let mut files = project.scan().expect("a readable project");
    files.push(path.to_path_buf());
    files.sort();
    files.dedup();
    let snapshot = match project.update(&files) {
        Ok(snapshot) => snapshot,
        Err(blocked) => {
            return format!(
                "blocked {}: {}",
                relative_to(&blocked.path, dir),
                blocked.error.message
            );
        }
    };
    let mut out = String::new();
    for file in snapshot.files() {
        out.push_str(&format!(
            "emit {}\n{}\n",
            relative_to(&file.source_path, dir),
            file.code()
        ));
    }
    for file in &files {
        if snapshot.is_blocked(file) {
            out.push_str(&format!("blocked {}\n", relative_to(file, dir)));
        }
    }
    match project.check(
        &snapshot,
        &CheckRequest {
            emit_declarations: true,
            tt_only: false,
        },
    ) {
        Err(error) => out.push_str(&format!("check error {error}\n")),
        Ok(checked) => {
            for diagnostic in &checked.diagnostics {
                out.push_str(&format!("diagnostic {diagnostic:?}\n"));
            }
            for module in &checked.declarations.modules {
                out.push_str(&format!(
                    "declaration {}\n{}\n",
                    relative_to(&module.file.source_path, dir),
                    module.text
                ));
            }
            out.push_str(&format!("backend {:?}\n", checked.backend_error));
        }
    }
    out
}

fn completion(workspace: &mut EngineWorkspace, path: &Path, at: Position) -> String {
    let project = workspace.project_for(path).expect("a project");
    match project.triggered_completion(path, at, false, None) {
        Err(error) => format!("error {error}"),
        Ok(answer) => {
            let mut items: Vec<String> = answer
                .items
                .iter()
                .map(|item| format!("{item:?}"))
                .collect();
            items.sort();
            format!(
                "member {} probe {} items\n{}",
                answer.member,
                answer.probe.is_some(),
                items.join("\n")
            )
        }
    }
}

fn relative_to(path: &Path, dir: &Path) -> String {
    path.strip_prefix(dir)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn observe(
    workspace: &mut EngineWorkspace,
    dir: &Path,
    edited: &Path,
    units: &[PathBuf],
    text: &str,
    cursor: usize,
) -> String {
    let mut out = check(workspace, dir, edited);
    for unit in units {
        let project = workspace.project_for(unit).expect("a project");
        out.push_str(&format!(
            "service diagnostics {}\n{:?}\n",
            relative_to(unit, dir),
            project.service_diagnostics(unit)
        ));
        out.push_str(&format!(
            "tokens {}\n{:?}\n",
            relative_to(unit, dir),
            project.semantic_tokens(unit)
        ));
    }
    let (hover, completions) = points(text, cursor);
    for offset in hover {
        let at = position(text, offset);
        let project = workspace.project_for(edited).expect("a project");
        out.push_str(&format!(
            "hover {}:{} {:?}\n",
            at.line,
            at.character,
            project.hover(edited, at)
        ));
        out.push_str(&format!(
            "definition {}:{} {:?}\n",
            at.line,
            at.character,
            project.definition(edited, at)
        ));
    }
    for offset in completions {
        let at = position(text, offset);
        out.push_str(&format!(
            "completion {}:{} {}\n",
            at.line,
            at.character,
            completion(workspace, edited, at)
        ));
    }
    out.replace(dir.to_string_lossy().as_ref(), "$DIR")
}

fn run(input: &Input, sample: &Sample) -> Result<(), String> {
    let workspace = Workspace::in_repo("incremental");
    let dir = workspace.path().canonicalize().expect("a workspace");
    for unit in &input.units {
        let path = dir.join(&unit.name);
        fs::create_dir_all(path.parent().unwrap()).expect("writable unit directory");
        fs::write(&path, &unit.content).expect("writable unit");
    }
    if !dir.join("tsconfig.json").exists() {
        fs::write(dir.join("tsconfig.json"), DEFAULT_TSCONFIG).expect("writable tsconfig");
    }
    let edited = dir.join(&input.units[sample.unit].name);
    let units: Vec<PathBuf> = input
        .units
        .iter()
        .filter(|unit| is_tt(Path::new(&unit.name)))
        .map(|unit| dir.join(&unit.name))
        .collect();
    let original = &input.units[sample.unit].content;
    let script = script(original, sample.seed);
    let last = script.steps.last().expect("a script edits");

    let mut incremental = EngineWorkspace::new(Engine::new(None));
    incremental
        .open_document(&edited, original.clone())
        .expect("opens");
    ask(&mut incremental, &dir, &edited, original, 0, Query::Check);
    ask(&mut incremental, &dir, &edited, original, 0, Query::Hover);
    for step in &script.steps {
        incremental
            .open_document(&edited, step.text.clone())
            .expect("updates");
        ask(
            &mut incremental,
            &dir,
            &edited,
            &step.text,
            step.cursor,
            step.query,
        );
    }
    let after_edits = observe(
        &mut incremental,
        &dir,
        &edited,
        &units,
        &last.text,
        last.cursor,
    );
    drop(incremental);

    let mut fresh = EngineWorkspace::new(Engine::new(None));
    fresh
        .open_document(&edited, last.text.clone())
        .expect("opens");
    let from_scratch = observe(&mut fresh, &dir, &edited, &units, &last.text, last.cursor);

    if after_edits == from_scratch {
        return Ok(());
    }
    let queries: Vec<String> = script
        .steps
        .iter()
        .map(|step| format!("{:?}", step.query))
        .collect();
    Err(format!(
        "{} ({}; {} edit(s), queries {})\nthe edited project (-) and a fresh one (+) differ:\n{}",
        edited.file_name().unwrap().to_string_lossy(),
        script.summary,
        script.steps.len(),
        queries.join(","),
        common::baseline::diff(&from_scratch, &after_edits)
    ))
}

#[test]
fn an_edited_project_answers_as_a_fresh_one() {
    if !toolchain() {
        eprintln!("SKIP incremental equivalence: no TypeScript installed — run `npm ci`");
        return;
    }
    let inputs = corpus();
    let listed = listed_differences();
    let all = every_sample(&inputs);
    let units: BTreeSet<String> = all.iter().map(|sample| unit_key(&inputs, sample)).collect();
    let request = Request::from_env();
    let (samples, description) = samples(&inputs, all, &listed, &request);
    eprintln!("incremental equivalence: {description}");
    let next = AtomicUsize::new(0);
    let failures: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let outcomes: Mutex<BTreeMap<String, (usize, usize)>> = Mutex::new(BTreeMap::new());
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(4);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::SeqCst);
                    let Some(sample) = samples.get(index) else {
                        break;
                    };
                    let input = &inputs[sample.input];
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        run(input, sample)
                    }));
                    let unit = unit_key(&inputs, sample);
                    let differed = !matches!(outcome, Ok(Ok(())));
                    {
                        let mut outcomes = outcomes.lock().unwrap();
                        let entry = outcomes.entry(unit.clone()).or_default();
                        if differed {
                            entry.1 += 1;
                        } else {
                            entry.0 += 1;
                        }
                    }
                    if listed.contains_key(&unit) {
                        continue;
                    }
                    let message = match outcome {
                        Ok(Ok(())) => continue,
                        Ok(Err(message)) => message,
                        Err(payload) => payload
                            .downcast_ref::<String>()
                            .cloned()
                            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                            .unwrap_or_else(|| "a non-string panic".to_string()),
                    };
                    failures.lock().unwrap().push(format!(
                        "{}\nrerun with TT_INCREMENTAL_ONLY='{}'\n{message}",
                        label(&inputs, sample),
                        label(&inputs, sample)
                    ));
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    let outcomes = outcomes.into_inner().unwrap();
    let full = request.is_every_sample();
    for (unit, entry) in &listed {
        if full && !units.contains(unit) {
            failures.push(format!(
                "tests/{INCREMENTAL_DIFFERENCES} lists {unit}, which no sample of the corpus edits"
            ));
        }
        match outcomes.get(unit) {
            Some(&(_, 0)) if entry.stable && full => failures.push(format!(
                "{unit} now answers as a fresh project in every sample: remove it from \
                 tests/{INCREMENTAL_DIFFERENCES} ({})",
                entry.reason
            )),
            Some(_) | None => {}
        }
    }
    assert!(
        failures.is_empty(),
        "{} sample(s) answered differently after edits than when opened fresh:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

#[test]
fn a_sweep_leaves_out_the_units_either_outcome_is_accepted_for() {
    let inputs = corpus();
    let listed = listed_differences();
    let all = every_sample(&inputs);
    let every_unit: BTreeSet<String> = all.iter().map(|sample| unit_key(&inputs, sample)).collect();
    let request = |only: Option<String>, count: &str| Request {
        only,
        count: count.to_string(),
        seed: None,
    };

    let (swept, _) = samples(&inputs, all.clone(), &listed, &request(None, "all"));
    let swept: BTreeSet<String> = swept
        .iter()
        .map(|sample| unit_key(&inputs, sample))
        .collect();
    let left_out: BTreeSet<String> = every_unit.difference(&swept).cloned().collect();
    let unstable: BTreeSet<String> = listed
        .iter()
        .filter(|(_, entry)| !entry.stable)
        .map(|(unit, _)| unit.clone())
        .collect();
    assert_eq!(left_out, unstable);

    for unit in &unstable {
        let sample = all
            .iter()
            .find(|sample| unit_key(&inputs, sample) == *unit)
            .unwrap();
        let name = label(&inputs, sample);
        let (chosen, _) = samples(
            &inputs,
            all.clone(),
            &listed,
            &request(Some(name.clone()), "all"),
        );
        assert_eq!(chosen.len(), 1, "{name}");
    }
}

const INCREMENTAL_DIFFERENCES: &str = "incremental-differences.txt";

struct Listed {
    stable: bool,
    reason: String,
}

fn unit_key(inputs: &[Input], sample: &Sample) -> String {
    let input = &inputs[sample.input];
    format!("{}#{}", input.name, input.units[sample.unit].name)
}

fn listed_differences() -> BTreeMap<String, Listed> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(INCREMENTAL_DIFFERENCES);
    let text = fs::read_to_string(&path).unwrap_or_default();
    let mut out = BTreeMap::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.splitn(4, '\t').collect();
        let [unit, stability, class, reason] = fields[..] else {
            panic!(
                "tests/{INCREMENTAL_DIFFERENCES}: `{line}` is not \
                 `<case>#<unit>\\t<stable|unstable>\\t<by-design|defect>\\t<reason>`"
            );
        };
        let stable = match stability {
            "stable" => true,
            "unstable" => false,
            other => panic!(
                "tests/{INCREMENTAL_DIFFERENCES}: `{unit}` is `{other}`, neither stable nor unstable"
            ),
        };
        match class {
            "by-design" => assert!(
                reason.contains("docs/"),
                "tests/{INCREMENTAL_DIFFERENCES}: `{unit}` is by design but cites no document under docs/"
            ),
            "defect" => assert!(
                reason.starts_with("TASK-"),
                "tests/{INCREMENTAL_DIFFERENCES}: `{unit}` is a defect but names no TASK-NNN"
            ),
            other => panic!(
                "tests/{INCREMENTAL_DIFFERENCES}: `{unit}` is `{other}`, neither by-design nor defect"
            ),
        }
        let previous = out.insert(
            unit.to_string(),
            Listed {
                stable,
                reason: reason.to_string(),
            },
        );
        assert!(
            previous.is_none(),
            "tests/{INCREMENTAL_DIFFERENCES}: `{unit}` is listed twice"
        );
    }
    out
}
