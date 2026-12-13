//! Measurement harness for Unifil (`docs/performance/`). Never shipped with the application.
//!
//! `reference()` builds the reference project of `docs/03-architecture.md` ("3 tableaux, 40 circuits,
//! 400 points, 4 niveaux") through the core's own commands, so the file it writes is one the core accepts.
//! Two things cannot go through a command today and are written directly in the document, then checked by
//! `file::read` like any file:
//! - levels 2 to 4: there is no command to add a level (`docs/adr/0009-plan-de-position.md`: one level on screen);
//! - the level names, for the same reason.
//!
//! Floor plan backgrounds do not exist in format 9 (`docs/adr/0003-fichier-unifil.md`): none is generated.

use core_model::command::{apply, Command};
use core_model::model::{DifferentialType, Document, Floor, Id, Placed, Supply};
use std::time::Duration;

fn run(doc: &mut Document, cmd: Command) {
    if let Err(e) = apply(doc, &cmd) {
        panic!("{cmd:?}: {e:?}");
    }
}

fn last_branch(doc: &Document, circuit: Id) -> Id {
    doc.circuit(circuit)
        .and_then(|c| c.branches.last())
        .expect("branch just added")
        .id
}

fn last_circuit(doc: &Document) -> Id {
    doc.circuits.last().expect("a circuit was just added").id
}

fn last_differential(doc: &Document) -> Id {
    doc.differentials
        .last()
        .expect("a differential was just added")
        .id
}

/// What a terminal circuit carries.
#[derive(Clone, Copy)]
enum Use {
    /// `n` lights (ceiling and wall lights alternating), 1.5 mm², 16 A.
    Lights(u32),
    /// `n` sockets (one data socket in four), 2.5 mm², 20 A.
    Sockets(u32),
    /// One appliance on its own circuit.
    Dedicated(&'static str),
}

const DEDICATED: [&str; 6] = [
    "washing_machine",
    "dryer",
    "dishwasher",
    "oven",
    "cooker",
    "water_heater",
];

/// 38 terminal circuits carrying exactly 400 points: 14 lighting circuits (250 lights), 18 socket circuits
/// (8 sockets each, 144 in all) and 6 dedicated appliances.
fn uses() -> Vec<Use> {
    let mut out = Vec::new();
    for i in 0..14 {
        out.push(Use::Lights(if i < 12 { 18 } else { 17 }));
    }
    for _ in 0..18 {
        out.push(Use::Sockets(8));
    }
    for d in DEDICATED {
        out.push(Use::Dedicated(d));
    }
    // Interleave (light, socket, socket, light, appliance, ...) so that every board and every level gets lights,
    // sockets and appliances.
    let (l, rest) = out.split_at(14);
    let (s, d) = rest.split_at(18);
    let (mut l, mut s, mut d) = (l.iter().copied(), s.iter().copied(), d.iter().copied());
    let mut mixed = Vec::with_capacity(out.len());
    while mixed.len() < out.len() {
        mixed.extend(l.next());
        mixed.extend(s.next());
        mixed.extend(s.next());
        mixed.extend(l.next());
        mixed.extend(d.next());
    }
    mixed
}

fn fill(doc: &mut Document, holder: Id, what: Use, nth_light: &mut u32) -> Id {
    run(
        doc,
        Command::AddCircuit {
            differential: holder,
        },
    );
    let c = last_circuit(doc);
    match what {
        Use::Lights(n) => {
            run(
                doc,
                Command::SetSection {
                    circuit: c,
                    section_x10: 15,
                },
            );
            run(
                doc,
                Command::SetBreaker {
                    circuit: c,
                    amps: 16,
                },
            );
            // Each light on its own branch behind its switch (format 16, docs/adr/0024-interrupteurs-sur-le-fil.md);
            // one in five behind a two-way chain.
            for i in 0..n {
                *nth_light += 1;
                let switch = if nth_light.is_multiple_of(5) {
                    "control_two_way"
                } else {
                    "control_switch"
                };
                run(
                    doc,
                    Command::AddBranch {
                        circuit: c,
                        kind: switch.into(),
                    },
                );
                let b = last_branch(doc, c);
                run(
                    doc,
                    Command::AddItem {
                        branch: b,
                        kind: if i % 3 == 2 { "wall_light" } else { "light" }.into(),
                    },
                );
            }
        }
        Use::Sockets(n) => {
            for i in 0..n {
                run(
                    doc,
                    Command::AddBranch {
                        circuit: c,
                        kind: if i % 4 == 3 { "data_socket" } else { "socket" }.into(),
                    },
                );
            }
        }
        Use::Dedicated(kind) => {
            run(
                doc,
                Command::AddBranch {
                    circuit: c,
                    kind: kind.into(),
                },
            );
        }
    }
    c
}

pub const LEVEL_NAMES: [&str; 4] = ["Cave", "Rez-de-chaussée", "Étage", "Combles"];

/// Origin and size of every level's outline, in centimetres.
const ORIGIN: i32 = 1_000;
const WIDTH: i32 = 1_600;
const DEPTH: i32 = 1_050;
const COLS: i32 = 4;
const ROWS: i32 = 3;
/// Distance between two symbols put on the plan.
const STEP: i32 = 75;

/// The reference project. Deterministic: two calls give the same document.
pub fn reference() -> Document {
    let mut doc = Document::new();
    for (field, value) in [
        ("street", "Rue de la Mesure"),
        ("house", "400"),
        ("postcode", "1000"),
        ("city", "Bruxelles"),
        ("client", "Projet de référence (banc de mesure)"),
        ("responsible", "Banc de mesure Unifil"),
        ("quality", "Installateur"),
        ("organism", "Organisme agréé"),
        ("number", "PERF-400"),
        ("version", "1"),
        ("date", "2026-11-12"),
    ] {
        run(
            &mut doc,
            Command::SetMeta {
                field: field.into(),
                value: value.into(),
            },
        );
    }
    let supply = Supply {
        cable: "EXVB".into(),
        section_x10: 160,
        laying: "buried".into(),
        meter_a: Some(40),
        ..doc.supply.clone()
    };
    run(&mut doc, Command::SetSupply { supply });
    // Main board: 300 mA head (from `Document::new`), its 30 mA child, and a second 30 mA child.
    let head = doc.differentials[0].id;
    let first = doc.differentials[1].id;
    run(
        &mut doc,
        Command::SetDifferential {
            differential: head,
            sensitivity_ma: 300,
            kind: DifferentialType::A,
            rating_a: 63,
        },
    );
    run(
        &mut doc,
        Command::AddDifferential {
            parent: Some(head),
            board: None,
        },
    );
    let second = last_differential(&doc);

    // Two feeds under the 300 mA head, each becoming a sub-board.
    let mut boards = Vec::new();
    for name in ["Tableau garage", "Tableau étage"] {
        run(&mut doc, Command::AddCircuit { differential: head });
        let feed = last_circuit(&doc);
        run(
            &mut doc,
            Command::SetSection {
                circuit: feed,
                section_x10: 100,
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: feed,
                amps: 40,
            },
        );
        run(
            &mut doc,
            Command::SetThreePhase {
                circuit: feed,
                on: true,
            },
        );
        run(
            &mut doc,
            Command::AddBoard {
                circuit: feed,
                name: name.into(),
            },
        );
        let board = doc.boards.last().expect("board just added").id;
        boards.push(board);
    }
    // Two 30 mA heads in each sub-board.
    let mut holders = vec![first, second];
    for &b in &boards {
        for _ in 0..2 {
            run(
                &mut doc,
                Command::AddDifferential {
                    parent: None,
                    board: Some(b),
                },
            );
            let d = last_differential(&doc);
            run(
                &mut doc,
                Command::SetDifferential {
                    differential: d,
                    sensitivity_ma: 30,
                    kind: DifferentialType::A,
                    rating_a: 40,
                },
            );
            holders.push(d);
        }
    }
    // 38 terminal circuits: 14 on the main board (7 + 7), 12 on each sub-board (6 + 6). Every holder gets 8 at most.
    let per_holder = [7usize, 7, 6, 6, 6, 6];
    let mut uses = uses().into_iter();
    let mut nth_light = 0;
    let mut terminal = Vec::new();
    for (h, n) in holders.iter().zip(per_holder) {
        for _ in 0..n {
            let u = uses.next().expect("38 uses for 38 circuits");
            terminal.push(fill(&mut doc, *h, u, &mut nth_light));
        }
    }
    assert!(uses.next().is_none());

    // Levels: the first comes with the document; three more, written directly (no command adds a level).
    for _ in 1..LEVEL_NAMES.len() {
        let id = doc.fresh_id();
        doc.floors.push(Floor::new(id));
    }
    for (f, name) in doc.floors.iter_mut().zip(LEVEL_NAMES) {
        f.name = name.to_string();
    }
    let floors: Vec<Id> = doc.floors.iter().map(|f| f.id).collect();
    for &floor in &floors {
        build_walls(&mut doc, floor);
    }

    // Everything goes on the plan: circuit k on level k % 4, boards on levels 1, 0 and 2.
    let mut slots = vec![0i32; floors.len()];
    let mut put = |doc: &mut Document, level: usize, what: Placed| {
        let i = slots[level];
        slots[level] += 1;
        let per_row = (WIDTH - STEP) / STEP;
        let (x, y) = (
            ORIGIN + STEP / 2 + 20 + (i % per_row) * STEP,
            ORIGIN + STEP / 2 + 20 + (i / per_row) * STEP,
        );
        assert!(y < ORIGIN + DEPTH, "level {level} is full");
        run(
            doc,
            Command::Place {
                floor: floors[level],
                what,
                x,
                y,
                angle: 0,
            },
        );
    };
    let main = doc.main_board();
    put(&mut doc, 1, Placed::Board { board: main });
    put(&mut doc, 0, Placed::Board { board: boards[0] });
    put(&mut doc, 2, Placed::Board { board: boards[1] });
    for (k, &c) in terminal.iter().enumerate() {
        let level = k % floors.len();
        let items: Vec<Id> = doc
            .circuit(c)
            .expect("terminal circuit")
            .items()
            .map(|p| p.id)
            .collect();
        for p in items {
            // Whatever the plan wants of it: the load's symbols, a switch (two for a two-way pair), its intermediates.
            for what in [
                Placed::Point { point: p },
                Placed::Intermediate { point: p },
            ] {
                for _ in 0..core_model::plan::wanted(&doc, what) {
                    put(&mut doc, level, what);
                }
            }
        }
    }
    doc
}

/// A rectangle cut into `COLS` x `ROWS` rooms, every wall a separate segment, and a name in each room.
fn build_walls(doc: &mut Document, floor: Id) {
    let (w, d) = (WIDTH / COLS, DEPTH / ROWS);
    for r in 0..=ROWS {
        for c in 0..COLS {
            let y = ORIGIN + r * d;
            run(
                doc,
                Command::AddWall {
                    floor,
                    x1: ORIGIN + c * w,
                    y1: y,
                    x2: ORIGIN + (c + 1) * w,
                    y2: y,
                    kind: core_model::WallKind::Partition,
                },
            );
        }
    }
    for c in 0..=COLS {
        for r in 0..ROWS {
            let x = ORIGIN + c * w;
            run(
                doc,
                Command::AddWall {
                    floor,
                    x1: x,
                    y1: ORIGIN + r * d,
                    x2: x,
                    y2: ORIGIN + (r + 1) * d,
                    kind: core_model::WallKind::Partition,
                },
            );
        }
    }
    for r in 0..ROWS {
        for c in 0..COLS {
            let name = format!("Pièce {}", r * COLS + c + 1);
            run(
                doc,
                Command::AddRoom {
                    floor,
                    name,
                    x: ORIGIN + c * w + w / 2,
                    y: ORIGIN + r * d + 30,
                },
            );
        }
    }
}

/// Counts that the report quotes.
pub fn census(doc: &Document) -> String {
    let points: usize = doc.circuits.iter().map(|c| c.loads().count()).sum();
    let feeds = doc.boards.iter().filter(|b| b.feed.is_some()).count();
    let placements: usize = doc.floors.iter().map(|f| f.placements.len()).sum();
    let walls: usize = doc.floors.iter().map(|f| f.walls.len()).sum();
    let rooms: usize = doc.floors.iter().map(|f| f.rooms.len()).sum();
    let per_floor: Vec<String> = doc
        .floors
        .iter()
        .map(|f| format!("{} : {} symboles", f.name, f.placements.len()))
        .collect();
    format!(
        "tableaux {}, différentiels {}, circuits {} (dont {} départs de sous-tableau), points {}, niveaux {}, murs {}, pièces {}, symboles placés {} ({})",
        doc.boards.len(),
        doc.differentials.len(),
        doc.circuits.len(),
        feeds,
        points,
        doc.floors.len(),
        walls,
        rooms,
        placements,
        per_floor.join(", ")
    )
}

/// Median, min, max, first and third quartile of a set of durations, in milliseconds.
pub struct Stats {
    pub n: usize,
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub q1: f64,
    pub q3: f64,
}

pub fn stats(samples: &[Duration]) -> Stats {
    let mut ms: Vec<f64> = samples.iter().map(|d| d.as_secs_f64() * 1_000.0).collect();
    ms.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
    let at = |q: f64| {
        let pos = q * (ms.len() - 1) as f64;
        let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
        ms[lo] + (ms[hi] - ms[lo]) * (pos - lo as f64)
    };
    Stats {
        n: ms.len(),
        median: at(0.5),
        min: ms[0],
        max: ms[ms.len() - 1],
        q1: at(0.25),
        q3: at(0.75),
    }
}

impl std::fmt::Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "n={} médiane {:.3} ms, min {:.3}, max {:.3}, Q1 {:.3}, Q3 {:.3}",
            self.n, self.median, self.min, self.max, self.q1, self.q3
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_project_has_the_size_of_the_budget_and_reads_back() {
        let doc = reference();
        let points: usize = doc.circuits.iter().map(|c| c.loads().count()).sum();
        assert_eq!(
            (
                doc.boards.len(),
                doc.circuits.len(),
                points,
                doc.floors.len()
            ),
            (3, 40, 400, 4)
        );
        assert_eq!(core_model::plan::remaining(&doc), 0, "everything is placed");
        let text = core_model::file::write(&doc);
        assert_eq!(
            core_model::file::read(&text).expect("the core accepts its own file"),
            doc
        );
        assert_eq!(reference(), doc, "deterministic");
    }
}
