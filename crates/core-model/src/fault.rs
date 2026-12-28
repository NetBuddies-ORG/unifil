//! Faults one can simulate in a trial, and what a measure would show (`docs/adr/0052-essai-de-l-installation.md`): a leak
//! to earth or a short circuit on a circuit, the protection it opens, the voltage and the insulation of each circuit.
//! A teaching aid, not a check: nothing here is read by `rules.rs` or printed, and no value is compared with the
//! minimum of 6.4.5.1 (advice of the RGIE expert, 28 December 2026).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::load;
use crate::model::{Document, Id, Network};

/// The leaks one can simulate, in milliamperes: under and above a differential of 30 mA.
pub const LEAKS: [u32; 2] = [15, 35];

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Fault {
    /// Current that goes to earth, one of `LEAKS`.
    Leak { ma: u32 },
    /// Two live wires touch, the earth left out: no differential sees it.
    Short,
}

impl Fault {
    pub fn known(self) -> bool {
        match self {
            Fault::Leak { ma } => LEAKS.contains(&ma),
            Fault::Short => true,
        }
    }
}

/// The current that leaks to earth behind a differential, or behind the breaker of a circuit with a residual current
/// function (`id` is then the circuit). Leaks add up as if all were on the same phase: the worst case.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Leak {
    pub id: Id,
    pub ma: u32,
    pub sensitivity_ma: u32,
    /// How many circuits leak.
    pub circuits: u32,
    /// Above half its sensitivity, a real one may trip or not; here it holds.
    pub may_trip: bool,
}

/// What a measure on a circuit shows, below its breaker.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub circuit: Id,
    /// Between a phase and the neutral, or between two phases; 0 without power.
    pub volts: u32,
    /// Between two phases rather than with the neutral.
    pub phases: bool,
    /// Between a live wire and the earth; `null` beyond the scale, without a simulated leak.
    pub earth_ohm: Option<u32>,
    /// The two live wires touch.
    pub short: bool,
}

/// The sensitivity of a protection that sees leaks, if it does.
fn sensitivity(doc: &Document, id: Id) -> Option<u32> {
    doc.differential(id)
        .map(|d| d.sensitivity_ma)
        .or_else(|| doc.circuit(id)?.rcd.map(|r| r.sensitivity_ma))
}

/// What leaks through each protection that sees it, given the faults of the circuits that have power.
pub fn leaks(doc: &Document, live: &[(Id, Fault)]) -> Vec<Leak> {
    let mut sum: BTreeMap<Id, (u32, u32)> = BTreeMap::new();
    for (circuit, fault) in live {
        let Fault::Leak { ma } = fault else { continue };
        for id in load::chain(doc, *circuit) {
            let s = sum.entry(id).or_default();
            *s = (s.0 + ma, s.1 + 1);
        }
    }
    sum.into_iter()
        .filter_map(|(id, (ma, circuits))| {
            let sensitivity_ma = sensitivity(doc, id)?;
            Some(Leak {
                id,
                ma,
                sensitivity_ma,
                circuits,
                may_trip: ma * 2 > sensitivity_ma && ma < sensitivity_ma,
            })
        })
        .collect()
}

/// The next protection the faults open: the breaker of a circuit in short circuit, else the nearest protection of a
/// leaking circuit whose sensitivity is reached. In a real house one above may open too: the interface says so.
pub fn next_trip(doc: &Document, live: &[(Id, Fault)]) -> Option<(Id, Fault)> {
    if let Some(short) = live.iter().find(|(_, f)| *f == Fault::Short) {
        return Some(*short);
    }
    let leaks = leaks(doc, live);
    live.iter().find_map(|(circuit, _)| {
        load::chain(doc, *circuit).into_iter().find_map(|id| {
            let l = leaks.iter().find(|l| l.id == id)?;
            (l.ma >= l.sensitivity_ma).then_some((id, Fault::Leak { ma: l.ma }))
        })
    })
}

/// What a measure on the circuit `id` shows.
pub fn reading(doc: &Document, id: Id, powered: bool, fault: Option<Fault>) -> Reading {
    let three = doc.circuit(id).is_some_and(|c| c.three_phase);
    let (volts, phases) = match doc.network {
        Network::Mono230 => (230, false),
        Network::Tri400N if three => (400, true),
        Network::Tri400N => (230, false),
        Network::Bi230 | Network::Tri230 => (230, true),
    };
    // Without a neutral, a phase stands at about 230 / √3 V from the earth.
    let to_earth = match doc.network {
        Network::Mono230 | Network::Tri400N => 230,
        Network::Bi230 | Network::Tri230 => 133,
    };
    Reading {
        circuit: id,
        volts: if powered { volts } else { 0 },
        phases,
        earth_ohm: match fault {
            Some(Fault::Leak { ma }) if ma > 0 => Some(to_earth * 1000 / ma),
            _ => None,
        },
        short: fault == Some(Fault::Short),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Circuit;

    #[test]
    fn a_measure_names_what_it_is_between_and_follows_the_network() {
        let mut doc = Document::new();
        let id = doc.fresh_id();
        doc.circuits.push(Circuit::new(id, doc.differentials[1].id));
        let leak = Some(Fault::Leak { ma: 35 });
        let read = |doc: &Document, f| reading(doc, id, true, f);
        doc.network = Network::Mono230;
        let r = read(&doc, leak);
        assert_eq!((r.volts, r.phases, r.earth_ohm), (230, false, Some(6571)));
        doc.network = Network::Tri230;
        let r = read(&doc, leak);
        assert_eq!((r.volts, r.phases, r.earth_ohm), (230, true, Some(3800)));
        doc.network = Network::Tri400N;
        assert_eq!(read(&doc, None).volts, 230);
        doc.circuits[0].three_phase = true;
        let r = read(&doc, Some(Fault::Short));
        assert_eq!((r.volts, r.phases), (400, true));
        assert_eq!((r.earth_ohm, r.short), (None, true), "the earth is fine");
        assert_eq!(reading(&doc, id, false, None).volts, 0);
    }
}
