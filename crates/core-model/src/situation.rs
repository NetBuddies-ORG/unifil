//! Ready-made situations for a trial (`docs/adr/0052-essai-de-l-installation.md`), found in the project as drawn: one that
//! the project does not allow is not offered. Computed from the kinds of its elements, never written for a project.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::fault::Fault;
use crate::load;
use crate::model::{Circuit, Document, Id};

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situation {
    /// Heating, hot water and cooking all at once.
    Winter,
    /// Everything on one circuit of sockets.
    Sockets,
    /// An appliance that leaks to earth.
    Leak,
    /// A differential opens: which of its circuits leaks?
    Hunt,
}

pub const ALL: [Situation; 4] = [
    Situation::Winter,
    Situation::Sockets,
    Situation::Leak,
    Situation::Hunt,
];

/// The leak of the last two, above any differential of 30 mA.
const LEAK: Fault = Fault::Leak { ma: 35 };

/// What a situation sets on a trial just started.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    /// Appliances switched on.
    pub loads: Vec<Id>,
    /// The circuit that gets the extra appliance.
    pub plugged: Option<Id>,
    pub fault: Option<(Id, Fault)>,
    /// The fault is to be found: nothing names its circuit.
    pub hidden: bool,
    /// The circuit to look at.
    pub target: Option<Id>,
}

/// The appliances of a circuit that have a switch of their own, with their power.
fn appliances(c: &Circuit) -> Vec<(Id, u32)> {
    c.items()
        .filter(|p| !catalog::kind(&p.kind).is_some_and(|k| k.light))
        .map(|p| (p.id, load::watts(&p.kind, c.three_phase) * p.quantity))
        .filter(|(_, w)| *w > 0)
        .collect()
}

/// The first protection above the leak of a circuit that sees it, when it is sensitive enough.
fn opened_by(doc: &Document, c: &Circuit) -> Option<Id> {
    crate::fault::next_trip(doc, &[(c.id, LEAK)]).map(|(id, _)| id)
}

/// How to set `situation` up on the project; `pick` chooses among equals (the core draws no lots). `None` when the
/// project does not allow it.
pub fn setup(doc: &Document, situation: Situation, pick: u32) -> Option<Setup> {
    let circuits = doc.ordered_circuits();
    match situation {
        Situation::Winter => {
            let loads: Vec<Id> = circuits
                .iter()
                .flat_map(|c| c.items())
                .filter(|p| {
                    matches!(
                        p.kind.as_str(),
                        "hob" | "cooker" | "oven" | "boiler" | "water_heater" | "heat_pump"
                    ) || catalog::kind(&p.kind).is_some_and(|k| k.heating)
                })
                .map(|p| p.id)
                .collect();
            (loads.len() > 1).then(|| Setup {
                loads,
                ..Setup::default()
            })
        }
        Situation::Sockets => {
            // The most loaded for its breaker; the first one when equal.
            let mut best: Option<(u32, &Circuit, Vec<Id>)> = None;
            for c in circuits {
                let own = appliances(c);
                if own.is_empty() || crate::trial::free_sockets(c).is_empty() {
                    continue;
                }
                let watts = own.iter().map(|(_, w)| w).sum::<u32>() + load::PLUGGED_W;
                let strain = watts * 100 / c.breaker_a.max(1);
                if best.as_ref().is_none_or(|(s, _, _)| strain > *s) {
                    best = Some((strain, c, own.into_iter().map(|(id, _)| id).collect()));
                }
            }
            best.map(|(_, c, loads)| Setup {
                loads,
                plugged: Some(c.id),
                target: Some(c.id),
                ..Setup::default()
            })
        }
        Situation::Leak => {
            let water = |c: &Circuit| {
                c.items()
                    .any(|p| catalog::kind(&p.kind).is_some_and(|k| k.water))
            };
            let fits: Vec<&Circuit> = circuits
                .into_iter()
                .filter(|c| !appliances(c).is_empty() && opened_by(doc, c).is_some())
                .collect();
            let c = fits.iter().find(|c| water(c)).or(fits.first())?;
            Some(Setup {
                loads: appliances(c).into_iter().map(|(id, _)| id).collect(),
                fault: Some((c.id, LEAK)),
                ..Setup::default()
            })
        }
        Situation::Hunt => {
            // Behind the differential with the most circuits, one that has no residual current function of its own and
            // feeds no other board.
            let behind = |d: Id| doc.circuits.iter().filter(|c| c.differential == d).count();
            let suspects = |d: Id| -> Vec<Id> {
                circuits
                    .iter()
                    .filter(|c| c.differential == d && opened_by(doc, c) == Some(d))
                    .filter(|c| !doc.boards.iter().any(|b| b.feed == Some(c.id)))
                    .map(|c| c.id)
                    .collect()
            };
            let d = doc
                .differentials
                .iter()
                .map(|d| d.id)
                .filter(|d| behind(*d) > 2 && suspects(*d).len() > 1)
                .max_by_key(|d| (behind(*d), std::cmp::Reverse(*d)))?;
            let s = suspects(d);
            Some(Setup {
                fault: Some((s[pick as usize % s.len()], LEAK)),
                hidden: true,
                ..Setup::default()
            })
        }
    }
}
