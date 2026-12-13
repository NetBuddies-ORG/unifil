//! List of circuits, printed in the file between the diagram and the position plan.

use serde::Serialize;

use crate::labels::Labels;
use crate::layout::cable_text;
use crate::model::*;

/// One line per circuit. Names of kinds and of the laying are keys: the UI translates them.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row {
    /// The circuit of this line, the board it sits in and what it hangs on (a differential, or the sub-board
    /// itself for a circuit right on its feed): the screen groups and edits the lines with them; print ignores them.
    pub circuit: Id,
    pub board: Id,
    pub holder: Id,
    pub letter: String,
    pub name: String,
    pub sensitivity_ma: u32,
    pub differential_type: DifferentialType,
    pub breaker_a: u32,
    /// Tripping curve, written before the rating ("C20").
    pub curve: Curve,
    /// The breaker has its own residual current function: the sensitivity and type above are its own.
    pub rcbo: bool,
    pub poles: u8,
    pub cable: String,
    /// A key of `catalog::LAYINGS`, or of its `ConduitMark` for a cable in a conduit.
    pub laying: String,
    /// Kind key and how many, in order of appearance.
    pub content: Vec<(String, u32)>,
    /// The free notes of its elements, in order, each with the label of its point (a switch carries those of what
    /// it switches): "A3", "lave-linge". Plain text. Empty when no element has a note.
    pub notes: Vec<RowNote>,
    /// Name of the sub-board this circuit feeds; empty for a final circuit.
    pub feeds: String,
    /// Built before 1/10/1981 ("partie ancienne", RGIE 3.1.2.1 a).
    pub old_part: bool,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RowNote {
    pub label: String,
    pub note: String,
}

pub fn rows(doc: &Document, labels: &Labels) -> Vec<Row> {
    doc.ordered_circuits()
        .into_iter()
        .map(|c| {
            let mut content: Vec<(String, u32)> = Vec::new();
            // Controls are drawn on the diagram, not listed: what the circuit feeds is listed.
            for p in c.items().filter(|p| !p.is_control()) {
                match content.iter_mut().find(|(k, _)| *k == p.kind) {
                    Some(entry) => entry.1 += p.quantity,
                    None => content.push((p.kind.clone(), p.quantity)),
                }
            }
            let notes: Vec<RowNote> = c
                .items()
                .filter(|p| !p.note.is_empty())
                .map(|p| RowNote {
                    label: labels.points.get(&p.id).cloned().unwrap_or_default(),
                    note: p.note.clone(),
                })
                .collect();
            // Its own residual current function, or the nearest differential upstream: a circuit right on a sub-board's
            // feed is protected by those before it.
            let d = doc.upstream(c).into_iter().next();
            let (sensitivity_ma, differential_type) = match c.rcd {
                Some(r) => (r.sensitivity_ma, r.kind),
                None => (
                    d.map_or(0, |d| d.sensitivity_ma),
                    d.map_or(DifferentialType::A, |d| d.kind),
                ),
            };
            Row {
                circuit: c.id,
                board: doc.board_of(c).unwrap_or_default(),
                holder: c.differential,
                letter: labels.circuits.get(&c.id).cloned().unwrap_or_default(),
                name: c.name.clone(),
                sensitivity_ma,
                differential_type,
                breaker_a: c.breaker_a,
                curve: c.curve,
                rcbo: c.rcd.is_some(),
                poles: if c.three_phase {
                    doc.network.poles()
                } else {
                    2
                },
                cable: cable_text(doc, c),
                // In a conduit: the key of its marks ("conduit_embedded"), translated as the laying and the conduit.
                laying: crate::catalog::laying_marks(&c.laying, c.in_conduit)
                    .map_or_else(|| c.laying.clone(), |(k, _)| k.to_string()),
                content,
                notes,
                feeds: doc
                    .fed_board(c.id)
                    .map_or(String::new(), |b| b.name.clone()),
                old_part: c.old_part,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{apply, Command};
    use crate::labels;

    fn run(doc: &mut Document, cmd: Command) {
        apply(doc, &cmd).unwrap_or_else(|e| panic!("{cmd:?}: {e:?}"));
    }

    fn circuit(doc: &mut Document, holder: Id) -> Id {
        run(
            doc,
            Command::AddCircuit {
                differential: holder,
            },
        );
        doc.circuits.last().unwrap().id
    }

    #[test]
    fn each_line_says_its_circuit_its_board_and_what_it_hangs_on() {
        let mut doc = Document::new();
        let main = doc.boards[0].id;
        let diff = doc.differentials[1].id;
        let first = circuit(&mut doc, diff);
        let feed = circuit(&mut doc, diff);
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
            Command::AddBoard {
                circuit: feed,
                name: "Garage".into(),
            },
        );
        let garage = doc.boards.last().unwrap().id;
        let on_feed = circuit(&mut doc, garage);

        let rows = rows(&doc, &labels::compute(&doc));
        let seen: Vec<(Id, Id, Id, &str)> = rows
            .iter()
            .map(|r| (r.circuit, r.board, r.holder, r.letter.as_str()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (first, main, diff, "A"),
                (feed, main, diff, "B"),
                (on_feed, garage, garage, "C")
            ]
        );
        assert_eq!(rows[1].feeds, "Garage");
    }

    #[test]
    fn the_notes_of_a_circuit_are_listed_with_the_label_of_their_point() {
        let mut doc = Document::new();
        let d = doc.differentials[1].id;
        let c = circuit(&mut doc, d);
        for kind in ["control_switch", "light", "socket"] {
            run(
                &mut doc,
                Command::AddBranch {
                    circuit: c,
                    kind: kind.into(),
                },
            );
        }
        let ids: Vec<Id> = doc.circuit(c).unwrap().items().map(|p| p.id).collect();
        run(
            &mut doc,
            Command::SetNote {
                point: ids[2],
                note: "lave-linge".into(),
            },
        );
        run(
            &mut doc,
            Command::SetNote {
                point: ids[0],
                note: "entrée".into(),
            },
        );
        let rows = rows(&doc, &labels::compute(&doc));
        // The switch is on a branch of its own here and switches nothing: its label is empty; the socket is A2.
        assert_eq!(
            rows[0]
                .notes
                .iter()
                .map(|n| (n.label.as_str(), n.note.as_str()))
                .collect::<Vec<_>>(),
            [("", "entrée"), ("A2", "lave-linge")]
        );
        let empty = circuit(&mut doc, d);
        assert!(super::rows(&doc, &labels::compute(&doc))
            .iter()
            .find(|r| r.circuit == empty)
            .unwrap()
            .notes
            .is_empty());
    }
}
