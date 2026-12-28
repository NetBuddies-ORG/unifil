use std::hint::black_box;
use std::time::Instant;

use core_model::Engine;
use serde_json::{json, Value};

const REFERENCE: &str = include_str!("../fixtures/reference.unifil");
const WARMUP: usize = 3;
const SAMPLES: usize = 11;

fn median_ms(mut run: impl FnMut()) -> f64 {
    for _ in 0..WARMUP {
        run();
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        run();
        samples.push(start.elapsed().as_secs_f64() * 1_000.0);
    }
    samples.sort_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

fn assert_ok(engine: &mut Engine, request: &str) {
    let output = black_box(engine.dispatch(request));
    let response: Value = serde_json::from_str(&output).expect("dispatch returns JSON");
    assert!(
        response["ok"].as_bool().unwrap_or(false),
        "core request failed: {}",
        response["error"]
    );
}

fn load_request() -> String {
    json!({ "op": "open", "file": REFERENCE }).to_string()
}

#[test]
fn reference_project_respects_core_budgets() {
    let load = load_request();
    let mut open_engine = Engine::new();
    let open_ms = median_ms(|| assert_ok(&mut open_engine, &load));
    assert!(
        open_ms <= 1_000.0,
        "opening took {open_ms:.1} ms; budget is 1000 ms"
    );

    let mut engine = Engine::new();
    assert_ok(&mut engine, &load);
    let document = core_model::file::read(REFERENCE).expect("reference fixture is a valid project");
    let circuit = document
        .circuits
        .iter()
        .find(|circuit| !circuit.branches.is_empty())
        .expect("reference project has a terminal circuit");
    let current_breaker = json!({
        "op": "apply",
        "command": { "type": "set_breaker", "circuit": circuit.id, "amps": circuit.breaker_a }
    })
    .to_string();
    let alternate_breaker = if circuit.breaker_a == 16 { 20 } else { 16 };
    let alternate = json!({
        "op": "apply",
        "command": { "type": "set_breaker", "circuit": circuit.id, "amps": alternate_breaker }
    })
    .to_string();
    let mut use_alternate = false;
    let action_ms = median_ms(|| {
        use_alternate = !use_alternate;
        assert_ok(
            &mut engine,
            if use_alternate {
                &alternate
            } else {
                &current_breaker
            },
        );
    });
    assert!(
        action_ms <= 50.0,
        "command took {action_ms:.1} ms; budget is 50 ms"
    );

    // A click of the trial recomputes the whole view, like a command.
    assert_ok(&mut engine, r#"{"op":"trial_start"}"#);
    let lever = json!({ "op": "trial_flip", "part": { "t": "protection", "id": circuit.id } });
    let lever = lever.to_string();
    let flip_ms = median_ms(|| assert_ok(&mut engine, &lever));
    assert!(
        flip_ms <= 50.0,
        "a click of the trial took {flip_ms:.1} ms; budget is 50 ms"
    );
    println!("command {action_ms:.1} ms, trial {flip_ms:.1} ms");
    assert_ok(&mut engine, r#"{"op":"trial_end"}"#);

    let pdf_ms = median_ms(|| assert_ok(&mut engine, r#"{"op":"pdf"}"#));
    assert!(
        pdf_ms <= 3_000.0,
        "PDF export took {pdf_ms:.1} ms; budget is 3000 ms"
    );
}
