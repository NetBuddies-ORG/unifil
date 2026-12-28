//! What the trial draws from the network (`docs/adr/0052-essai-de-l-installation.md`): usual powers, a supposed
//! sharing of the single-phase circuits between the phases, and the current in each breaker, each differential and
//! the supply. Exercise values, nowhere in the document: nothing here is a rule of Livre 1, and nothing may be read by
//! `rules.rs` or printed (advice of the RGIE expert, 28 December 2026).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::catalog;
use crate::model::{Circuit, Document, Id, Network};

/// The appliance one can plug into a circuit of sockets, in watts.
pub const PLUGGED_W: u32 = 2000;
const VOLTS: f64 = 230.0;

/// Usual power of a kind, in watts, on a single-phase or a three-phase circuit; 0 for what draws nothing by itself (a
/// socket, a control, a transformer, which counts for what stands behind it) or gives power instead.
pub fn watts(kind: &str, three_phase: bool) -> u32 {
    let (one, three) = match kind {
        "light" | "wall_light" => (10, 10),
        "spot" | "beacon" | "emergency_light" | "emergency_block" => (5, 5),
        "fluorescent" => (40, 40),
        "fluorescent_triple" => (110, 110),
        "led_strip" => (30, 30),
        "floodlight" | "floodlight_narrow" | "floodlight_wide" => (50, 50),
        "washing_machine" | "dryer" | "dishwasher" => (2200, 2200),
        "oven" => (3000, 3000),
        "cooker" | "hob" => (7000, 7000),
        "hood" => (150, 150),
        "fridge" | "freezer" => (100, 100),
        "microwave" => (1200, 1200),
        "boiler" => (2400, 2400),
        "water_heater" => (3500, 3500),
        "heater" => (1500, 1500),
        "storage_heater" | "storage_heater_fan" => (2000, 3000),
        "heat_pump" => (2500, 4000),
        "charger" => (7360, 11040),
        "fan" => (50, 50),
        "motor" => (1500, 3000),
        "pump" => (800, 1500),
        "valve" => (10, 10),
        "appliance" | "whirlpool" => (2000, 2000),
        _ => (0, 0),
    };
    if three_phase {
        three
    } else {
        one
    }
}

/// What runs by itself from the start of a trial: lights follow their switch, and nobody switches a fridge off.
pub fn always(kind: &str) -> bool {
    matches!(kind, "fridge" | "freezer") || catalog::kind(kind).is_some_and(|k| k.light)
}

/// How hard a device is loaded. A breaker must hold 1.13 times its rating and must open at 1.45 times, both within an
/// hour; in between, it may do either (EN 60898-1, known from a manufacturer's page, not from the standard). A
/// differential and the supply are only `Fine` or `Over`, above their rating: neither is shown opening for it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Strain {
    Fine,
    /// A breaker above its rating, up to 1.13 times.
    Slight,
    /// A breaker between 1.13 and 1.45 times; a differential or the supply above its rating.
    Over,
    /// A breaker from 1.45 times: it opens (`Part::Overload`), after a delay the interface keeps.
    Trips,
}

/// The current in one live conductor.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PhaseCurrent {
    /// 1 to 3 for L1 to L3, supposed; 0 on a network that is not three-phase.
    pub phase: u8,
    /// In tenths of an ampere, rounded.
    pub amps_x10: u32,
}

/// The current through a breaker (`id` is its circuit), a differential, or the supply (`id` is then 0).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Flow {
    pub id: Id,
    pub lines: Vec<PhaseCurrent>,
    /// 0 when it is not known (the supply).
    pub rating_a: u32,
    pub strain: Strain,
}

/// How a circuit takes its power: on all three phases, or on one share of the network: a phase with a neutral, a pair
/// of phases without (0 is L1-L2, 1 is L2-L3, 2 is L3-L1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Share {
    One(usize),
    All,
}

/// Power on each share, in watts.
type Shares = [f64; 3];

fn feed_of(doc: &Document, board: Id) -> Option<&Circuit> {
    doc.board(board)
        .and_then(|b| b.feed)
        .and_then(|f| doc.circuit(f))
}

/// Shares the single-phase circuits in turn, in the order of their letters. Behind a single-phase feed, everything is on
/// the share of that feed. The project does not say how it really is: the interface writes that this is supposed.
fn shares(doc: &Document) -> BTreeMap<Id, Share> {
    if !doc.network.is_three_phase() {
        return doc.circuits.iter().map(|c| (c.id, Share::One(0))).collect();
    }
    let mut out = BTreeMap::new();
    let mut turn = 0;
    // A feed is met before the circuits of its board, whatever the letters: each pass settles one level of boards.
    let ordered = doc.ordered_circuits();
    for _ in 0..=doc.boards.len() {
        for c in &ordered {
            if out.contains_key(&c.id) {
                continue;
            }
            let above = match doc.board_of(c).and_then(|b| feed_of(doc, b)) {
                None => Share::All,
                Some(f) => match out.get(&f.id) {
                    Some(s) => *s,
                    None => continue,
                },
            };
            let share = match above {
                Share::One(_) => above,
                Share::All if c.three_phase => Share::All,
                Share::All => {
                    turn += 1;
                    Share::One((turn - 1) % 3)
                }
            };
            out.insert(c.id, share);
        }
    }
    out
}

/// The current in each line for the power on each share, all resistive. Without a neutral, two shares meet in each
/// phase, 60 degrees apart: their currents do not simply add up.
fn amps(network: Network, w: &Shares) -> [f64; 3] {
    let j = w.map(|p| p / VOLTS);
    match network {
        Network::Tri230 => {
            let meet = |a: f64, b: f64| (a * a + b * b + a * b).sqrt();
            [meet(j[0], j[2]), meet(j[0], j[1]), meet(j[1], j[2])]
        }
        _ => j,
    }
}

fn lines(network: Network, share: Share, w: &Shares) -> (Vec<PhaseCurrent>, f64) {
    let i = amps(network, w);
    let phases: Vec<usize> = match (network, share) {
        (Network::Mono230 | Network::Bi230, _) => vec![0],
        (_, Share::All) => vec![0, 1, 2],
        (Network::Tri230, Share::One(s)) => {
            let mut p = vec![s, (s + 1) % 3];
            p.sort_unstable();
            p
        }
        (_, Share::One(s)) => vec![s],
    };
    let most = phases.iter().map(|p| i[*p]).fold(0.0, f64::max);
    let out = phases
        .into_iter()
        .map(|p| PhaseCurrent {
            phase: if network.is_three_phase() {
                p as u8 + 1
            } else {
                0
            },
            amps_x10: (i[p] * 10.0).round() as u32,
        })
        .collect();
    (out, most)
}

fn breaker_strain(amps: f64, rating_a: u32) -> Strain {
    let r = amps / f64::from(rating_a.max(1));
    // A hair of room for the sums of floats: a current right on a limit counts as below it.
    const HAIR: f64 = 1e-9;
    if r <= 1.0 + HAIR {
        Strain::Fine
    } else if r <= 1.13 + HAIR {
        Strain::Slight
    } else if r < 1.45 - HAIR {
        Strain::Over
    } else {
        Strain::Trips
    }
}

fn plain_strain(amps: f64, rating_a: u32) -> Strain {
    if rating_a > 0 && amps > f64::from(rating_a) + 1e-9 {
        Strain::Over
    } else {
        Strain::Fine
    }
}

/// Every protection from the circuit `id` up to the meter, the nearest first: its breaker, its differentials, the feed
/// of its board, and so on. The bounds stop the climb in a damaged document.
pub fn chain(doc: &Document, id: Id) -> Vec<Id> {
    let mut out = Vec::new();
    let mut at = doc.circuit(id);
    for _ in 0..=doc.boards.len() {
        let Some(c) = at else { break };
        out.push(c.id);
        let mut d = doc.differential(c.differential);
        for _ in 0..doc.differentials.len() {
            let Some(x) = d else { break };
            out.push(x.id);
            d = x.parent.and_then(|p| doc.differential(p));
        }
        at = doc.board_of(c).and_then(|b| feed_of(doc, b));
    }
    out
}

/// The current everywhere, given what each circuit draws by itself, in watts: every differential, then every circuit in
/// the order of the letters, and the supply apart.
pub fn flows(doc: &Document, drawn: &BTreeMap<Id, f64>) -> (Vec<Flow>, Flow) {
    let shares = shares(doc);
    let share = |id: Id| shares.get(&id).copied().unwrap_or(Share::One(0));
    let mut through: BTreeMap<Id, Shares> = BTreeMap::new();
    let mut total: Shares = [0.0; 3];
    for (id, w) in drawn.iter().filter(|(_, w)| **w > 0.0) {
        let mut own: Shares = [0.0; 3];
        match share(*id) {
            Share::One(s) => own[s] = *w,
            Share::All => own = [w / 3.0; 3],
        }
        let add = |at: &mut Shares| at.iter_mut().zip(own).for_each(|(a, b)| *a += b);
        for id in chain(doc, *id) {
            add(through.entry(id).or_default());
        }
        add(&mut total);
    }
    let zero: Shares = [0.0; 3];
    let of = |id: Id| through.get(&id).unwrap_or(&zero);
    let mut out = Vec::with_capacity(doc.differentials.len() + doc.circuits.len());
    for d in &doc.differentials {
        let s = feed_of(doc, d.board).map_or(Share::All, |f| share(f.id));
        let (lines, most) = lines(doc.network, s, of(d.id));
        out.push(Flow {
            id: d.id,
            lines,
            rating_a: d.rating_a,
            strain: plain_strain(most, d.rating_a),
        });
    }
    for c in doc.ordered_circuits() {
        let (lines, most) = lines(doc.network, share(c.id), of(c.id));
        out.push(Flow {
            id: c.id,
            lines,
            rating_a: c.breaker_a,
            strain: breaker_strain(most, c.breaker_a),
        });
    }
    let (lines, most) = lines(doc.network, Share::All, &total);
    let rating_a = doc.supply.meter_a.unwrap_or(0);
    let supply = Flow {
        id: 0,
        lines,
        rating_a,
        strain: plain_strain(most, rating_a),
    };
    (out, supply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    /// A new document on `network` with `n` single-phase circuits of 20 A under its last differential.
    fn doc_with(network: Network, n: usize) -> (Document, Vec<Id>) {
        let mut doc = Document::new();
        doc.network = network;
        let under = doc.differentials[1].id;
        let ids: Vec<Id> = (0..n)
            .map(|_| {
                let id = doc.fresh_id();
                let mut c = Circuit::new(id, under);
                c.breaker_a = 20;
                doc.circuits.push(c);
                id
            })
            .collect();
        (doc, ids)
    }

    fn run(doc: &Document, drawn: &[(Id, f64)]) -> (Vec<Flow>, Flow) {
        flows(doc, &drawn.iter().copied().collect())
    }

    fn tenths(f: &Flow) -> Vec<u32> {
        f.lines.iter().map(|l| l.amps_x10).collect()
    }

    fn of(flows: &[Flow], id: Id) -> &Flow {
        flows.iter().find(|f| f.id == id).unwrap()
    }

    #[test]
    fn every_kind_that_uses_power_has_one_and_nothing_else_has() {
        for k in catalog::KINDS {
            let none = k.socket || k.passive || k.switch || k.source || k.key == "transformer";
            assert_eq!(watts(k.key, false) == 0, none, "{}", k.key);
            assert_eq!(watts(k.key, true) == 0, none, "{}", k.key);
        }
    }

    #[test]
    fn a_single_phase_house_adds_everything_on_one_line() {
        let (doc, ids) = doc_with(Network::Mono230, 2);
        let (all, supply) = run(&doc, &[(ids[0], 2300.0), (ids[1], 1150.0)]);
        assert_eq!(tenths(&supply), [150]);
        assert_eq!(supply.lines[0].phase, 0);
        assert_eq!(tenths(of(&all, doc.differentials[0].id)), [150]);
        assert_eq!(tenths(of(&all, ids[1])), [50]);
    }

    #[test]
    fn with_a_neutral_the_circuits_take_the_phases_in_turn() {
        let (doc, ids) = doc_with(Network::Tri400N, 4);
        let drawn: Vec<(Id, f64)> = ids.iter().map(|id| (*id, 2300.0)).collect();
        let (all, supply) = run(&doc, &drawn);
        assert_eq!(tenths(&supply), [200, 100, 100]);
        let phases: Vec<u8> = ids.iter().map(|id| of(&all, *id).lines[0].phase).collect();
        assert_eq!(phases, [1, 2, 3, 1]);
    }

    #[test]
    fn a_three_phase_circuit_loads_the_three_alike_and_takes_no_turn() {
        let (mut doc, ids) = doc_with(Network::Tri400N, 2);
        doc.circuits[0].three_phase = true;
        let (all, supply) = run(&doc, &[(ids[0], 11040.0), (ids[1], 230.0)]);
        assert_eq!(tenths(of(&all, ids[0])), [160, 160, 160]);
        assert_eq!(of(&all, ids[1]).lines[0].phase, 1);
        assert_eq!(tenths(&supply), [170, 160, 160]);
    }

    #[test]
    fn without_a_neutral_two_loads_meeting_in_a_phase_do_not_simply_add_up() {
        let (mut doc, ids) = doc_with(Network::Tri230, 3);
        // One alone: the same current in its two phases, none in the third.
        let (all, supply) = run(&doc, &[(ids[0], 2300.0)]);
        assert_eq!(tenths(&supply), [100, 100, 0]);
        assert_eq!(tenths(of(&all, ids[0])), [100, 100]);
        // L1-L2 and L3-L1 meet in L1: 17.3 A, not 20.
        let (all, supply) = run(&doc, &[(ids[0], 2300.0), (ids[2], 2300.0)]);
        assert_eq!(tenths(&supply), [173, 100, 100]);
        let phases: Vec<u8> = of(&all, ids[2]).lines.iter().map(|l| l.phase).collect();
        assert_eq!(phases, [1, 3]);
        // All alike: the square root of three.
        let even: Vec<(Id, f64)> = ids.iter().map(|id| (*id, 2300.0)).collect();
        assert_eq!(tenths(&run(&doc, &even).1), [173, 173, 173]);
        // A balanced three-phase circuit of the same power in all draws the same.
        doc.circuits[0].three_phase = true;
        assert_eq!(tenths(&run(&doc, &[(ids[0], 6900.0)]).1), [173, 173, 173]);
    }

    #[test]
    fn a_sub_board_loads_its_feed_and_stays_on_its_phase() {
        let (mut doc, ids) = doc_with(Network::Tri400N, 4);
        let board = doc.fresh_id();
        doc.boards.push(Board {
            id: board,
            name: String::new(),
            feed: Some(ids[1]),
            row_modules: 13,
        });
        for i in [2, 3] {
            doc.circuits[i].differential = board;
        }
        let (all, supply) = run(&doc, &[(ids[2], 2300.0), (ids[3], 2300.0)]);
        assert_eq!(tenths(of(&all, ids[1])), [200], "the feed carries both");
        let phase = of(&all, ids[1]).lines[0].phase;
        assert_eq!(of(&all, ids[2]).lines[0].phase, phase);
        assert_eq!(of(&all, ids[3]).lines[0].phase, phase);
        assert_eq!(supply.lines[usize::from(phase) - 1].amps_x10, 200);
        // Behind a three-phase feed, the turns go on.
        doc.circuits[1].three_phase = true;
        let (all, _) = run(&doc, &[]);
        assert_ne!(
            of(&all, ids[2]).lines[0].phase,
            of(&all, ids[3]).lines[0].phase
        );
    }

    #[test]
    fn a_breaker_has_three_limits_and_a_differential_or_the_meter_only_its_rating() {
        let (mut doc, ids) = doc_with(Network::Mono230, 1);
        doc.differentials[0].rating_a = 40;
        doc.supply.meter_a = Some(25);
        let at = |amps: f64| run(&doc, &[(ids[0], amps * 230.0)]);
        let strain = |amps: f64| of(&at(amps).0, ids[0]).strain;
        assert_eq!(strain(20.0), Strain::Fine);
        assert_eq!(strain(20.1), Strain::Slight);
        assert_eq!(strain(22.6), Strain::Slight);
        assert_eq!(strain(22.7), Strain::Over);
        assert_eq!(strain(28.9), Strain::Over);
        assert_eq!(strain(29.0), Strain::Trips);
        let head = doc.differentials[0].id;
        assert_eq!(of(&at(40.0).0, head).strain, Strain::Fine);
        assert_eq!(of(&at(100.0).0, head).strain, Strain::Over);
        assert_eq!(at(25.0).1.strain, Strain::Fine);
        assert_eq!(at(26.0).1.strain, Strain::Over);
        doc.supply.meter_a = None;
        let supply = run(&doc, &[(ids[0], 23000.0)]).1;
        assert_eq!((supply.strain, supply.rating_a), (Strain::Fine, 0));
    }
}
