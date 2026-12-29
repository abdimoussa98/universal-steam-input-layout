//! Random physical sessions from tools/demo_fuzz.py, replayed step by step.
use super::{Engine, Input, Layout};

#[derive(serde::Deserialize)]
struct Trace {
    controller: String,
    #[serde(default = "super::data::always")]
    gyro: String,
    variant: String,
    name: String,
    steps: Vec<Step>,
}
#[derive(serde::Deserialize)]
struct Step {
    at: u64,
    control: String,
    down: bool,
    stack: Option<Vec<String>>,
    outputs: Option<Vec<String>>,
    typed: Option<Vec<String>>,
}
/// What the reference last said; a step lists only what changed.
#[derive(Default)]
struct Expected {
    stack: Vec<String>,
    outputs: Vec<String>,
    typed: Vec<String>,
}
impl Expected {
    fn update(&mut self, step: &Step) {
        if let Some(stack) = &step.stack {
            self.stack.clone_from(stack);
        }
        if let Some(outputs) = &step.outputs {
            self.outputs.clone_from(outputs);
        }
        self.typed.extend(step.typed.iter().flatten().cloned());
    }
}

/// Returns the first disagreement, with the recent input that led to it.
fn replay(engine: &mut Engine, trace: &Trace) -> Option<String> {
    let mut expected = Expected::default();
    let mut typed: Vec<String> = vec![];
    let mut sequence = 0;
    for (index, step) in trace.steps.iter().enumerate() {
        engine.advance_to(step.at);
        if !step.control.is_empty() {
            engine.input(&Input::Button {
                control: step.control.clone(),
                down: step.down,
            });
        }
        expected.update(step);
        typed.extend(
            engine
                .output
                .events
                .iter()
                .filter(|e| e.sequence > sequence && matches!(e.kind.as_str(), "down" | "tap"))
                .map(|e| e.detail.clone()),
        );
        sequence = engine.output.sequence;
        let down: Vec<_> = engine.output.down.iter().cloned().collect();
        let same = engine.stack_titles() == expected.stack
            && down == expected.outputs
            && typed == expected.typed;
        if !same || engine.error.is_some() {
            let recent: Vec<_> = trace.steps[index.saturating_sub(12)..=index]
                .iter()
                .map(|s| format!("{} {} {}", s.at, if s.down { "+" } else { "-" }, s.control))
                .collect();
            return Some(format!(
                "{} {} {}\n  input {recent:?}\n  stack {:?}\n  want  {:?}\n  down {down:?} want {:?}\n  typed {typed:?}\n  want  {:?}\n  {:?}",
                trace.controller,
                trace.variant,
                trace.name,
                engine.stack_titles(),
                expected.stack,
                expected.outputs,
                expected.typed,
                engine.error
            ));
        }
    }
    None
}

fn check(json: &str) {
    let catalog = Layout::catalog().unwrap();
    let traces: Vec<Trace> = serde_json::from_str(json).unwrap();
    assert!(!traces.is_empty());
    let failures: Vec<_> = traces
        .iter()
        .filter_map(|trace| {
            let layout = catalog
                .iter()
                .find(|l| {
                    (&l.controller, &l.gyro, &l.variant)
                        == (&trace.controller, &trace.gyro, &trace.variant)
                })
                .unwrap();
            replay(&mut Engine::new(layout.clone()), trace)
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} sessions differ; first:\n{}",
        failures.len(),
        traces.len(),
        failures[..failures.len().min(4)].join("\n")
    );
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn random_physical_sessions_match_the_python_simulator() {
    check(include_str!("../../tests/fixtures/demo-fuzz.json"));
}

/// A larger run: `python3 -m tools.demo_fuzz <path> --sessions 400`, then DEMO_FUZZ_TRACES=<path>.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn random_sessions_from_the_environment_match() {
    if let Ok(path) = std::env::var("DEMO_FUZZ_TRACES") {
        check(&std::fs::read_to_string(path).unwrap());
    }
}
