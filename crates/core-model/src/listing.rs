//! List of circuits, printed in the file between the diagram and the position plan.

use serde::Serialize;

use crate::labels::Labels;
use crate::layout::cable_text;
use crate::model::*;

/// One line per circuit. Names of kinds and of the laying are keys: the UI translates them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row {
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
    pub laying: String,
    /// Kind key and how many, in order of appearance.
    pub content: Vec<(String, u32)>,
    /// Name of the sub-board this circuit feeds; empty for a final circuit.
    pub feeds: String,
}

pub fn rows(doc: &Document, labels: &Labels) -> Vec<Row> {
    doc.ordered_circuits().into_iter().map(|c| {
        let mut content: Vec<(String, u32)> = Vec::new();
        for p in &c.points {
            match content.iter_mut().find(|(k, _)| *k == p.kind) {
                Some(entry) => entry.1 += p.quantity,
                None => content.push((p.kind.clone(), p.quantity)),
            }
        }
        // Its own residual current function, or the nearest differential upstream: a circuit right on a sub-board's
        // feed is protected by those before it.
        let d = doc.upstream(c).into_iter().next();
        let (sensitivity_ma, differential_type) = match c.rcd {
            Some(r) => (r.sensitivity_ma, r.kind),
            None => (d.map_or(0, |d| d.sensitivity_ma), d.map_or(DifferentialType::A, |d| d.kind)),
        };
        Row {
            letter: labels.circuits.get(&c.id).cloned().unwrap_or_default(),
            name: c.name.clone(),
            sensitivity_ma,
            differential_type,
            breaker_a: c.breaker_a,
            curve: c.curve,
            rcbo: c.rcd.is_some(),
            poles: if c.three_phase { doc.network.poles() } else { 2 },
            cable: cable_text(doc, c),
            laying: c.laying.clone(),
            content,
            feeds: doc.fed_board(c.id).map_or(String::new(), |b| b.name.clone()),
        }
    }).collect()
}
