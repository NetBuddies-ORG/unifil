//! The front of each distribution board, computed from the document (`docs/adr/0035-vue-tableau.md`): the devices
//! on the DIN rail, row after row, with the room they take and the room left. Nothing here is stored: the devices
//! are the differentials, the circuits, the board devices of their branches and the surge arrester; the order on
//! the rail is the order of the diagram. A third view of the single model, beside the diagram and the plan.
//!
//! The widths are the market's usual ones, not the RGIE's (Livre 1 says nothing of the room in a board; advice of
//! the RGIE expert, 13 December 2026). The enclosure is only proposed: the smallest one, in rows of
//! `Board::row_modules`, that keeps `RESERVE_PERCENT` of its room free.

use serde::Serialize;

use crate::labels::Labels;
use crate::layout::{self, Target};
use crate::model::*;

/// Room proposed free in an enclosure, in percent: a habit of the trade, not a rule of Livre 1.
pub const RESERVE_PERCENT: u32 = 20;

/// What a place on the rail holds. Plain keys: the interface names them in its language.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    Differential,
    Breaker,
    /// A breaker with its own residual current function (`Circuit::rcd`).
    Rcbo,
    /// The breaker of a circuit that feeds a sub-board.
    Feed,
    Surge,
    /// A board device of a branch: its key in `catalog::DEVICES` is `device`.
    Device,
}

/// One device on the rail.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Slot {
    pub kind: SlotKind,
    /// What choosing it chooses: the differential, the circuit (its breaker and its board devices), the surge arrester.
    pub target: Target,
    /// Row, from 0 at the top, and first module, from 0 at the left.
    pub row: u32,
    pub start: u32,
    /// Width in modules of 17.5 mm.
    pub modules: u32,
    pub poles: u8,
    /// The letter of its circuit, for a breaker and a board device; empty otherwise.
    pub letter: String,
    /// What the label under it says: the name of the circuit or of the differential, as written; empty otherwise.
    pub name: String,
    /// The number of a differential on its board, from 1, in the diagram's order; 0 otherwise.
    pub number: u32,
    /// What feeds it, for drawing the wires: a differential, or the board itself for what sits right on its supply
    /// (the head differentials, the surge arrester, the circuits on a sub-board's feed).
    pub holder: Id,
    /// Rated current of a differential or a breaker, in amperes; 0 otherwise.
    pub rating_a: u32,
    /// Sensitivity of a differential or of a breaker with its own residual current function, in mA; 0 otherwise.
    pub sensitivity_ma: u32,
    /// Cross-section of the cable leaving a breaker, in tenths of mm²; 0 otherwise.
    pub section_x10: u32,
    /// What is written on its front, in the diagram's words: "C20", "40A Δ0,03A", "Type A".
    pub lines: Vec<String>,
    /// Key of `catalog::DEVICES` for a board device; empty otherwise.
    pub device: String,
    /// The cable leaving it ("XVB 3G2,5"), for a breaker; empty otherwise.
    pub cable: String,
    /// The sub-board it feeds, for a feed.
    pub feeds: Option<Id>,
}

/// Free room on a row: `modules` free modules from `start`.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Spare {
    pub row: u32,
    pub start: u32,
    pub modules: u32,
}

/// The front of one board.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BoardFace {
    pub board: Id,
    /// The board's name as written; empty for a main board left with its default name.
    pub name: String,
    /// Letter of the circuit that feeds it; empty for the main board.
    pub fed_by: String,
    pub rows: u32,
    pub row_modules: u32,
    /// Modules taken by the devices, and left free in the proposed enclosure.
    pub used: u32,
    pub free: u32,
    /// Free room in percent of the enclosure, rounded down.
    pub free_percent: u32,
    pub slots: Vec<Slot>,
    /// The free room, row by row, at the end of each row (the gaps left when a group moves to the next row included).
    pub spare: Vec<Spare>,
    /// The cable coming in from the meter, as on the diagram ("XVB 4G10"), for the main board; empty otherwise.
    pub supply: String,
    /// Terminals on the earth bar: one per circuit leaving the board, and one for the cable coming in.
    pub earth_terminals: u32,
}

/// Usual width in modules of a breaker: one per pole; four for a three-phase one with its residual current function.
/// Compact two-pole breakers of one module exist: the wider one is kept, so the enclosure is never proposed too small.
fn breaker_modules(doc: &Document, c: &Circuit) -> u32 {
    if c.rcd.is_some() && c.three_phase {
        4
    } else {
        doc.breaker_poles(c) as u32
    }
}

fn differential_modules(doc: &Document) -> u32 {
    if doc.network.poles() > 2 {
        4
    } else {
        2
    }
}

fn surge_modules(doc: &Document) -> u32 {
    doc.network.poles() as u32
}

/// Width of a board device: a contactor of a three-phase circuit takes two, a load shedder two, the rest one.
pub fn device_modules(key: &str, three_phase: bool) -> u32 {
    match key {
        "contactor" if three_phase => 2,
        "load_shedder" => 2,
        _ => 1,
    }
}

fn breaker_line(c: &Circuit) -> String {
    format!("{:?}{}", c.curve, c.breaker_a)
}

fn circuit_slots(doc: &Document, labels: &Labels, c: &Circuit) -> Vec<Slot> {
    let letter = labels.circuits.get(&c.id).cloned().unwrap_or_default();
    let feeds = doc.fed_board(c.id).map(|b| b.id);
    let kind = if feeds.is_some() {
        SlotKind::Feed
    } else if c.rcd.is_some() {
        SlotKind::Rcbo
    } else {
        SlotKind::Breaker
    };
    let mut lines = vec![breaker_line(c)];
    if let Some(r) = c.rcd {
        lines.push(format!(
            "{} {:?}",
            layout::sensitivity_text(doc, r.sensitivity_ma),
            r.kind
        ));
    }
    let target = Target {
        t: "circuit",
        id: c.id,
    };
    let mut out = vec![Slot {
        kind,
        target,
        row: 0,
        start: 0,
        modules: breaker_modules(doc, c),
        poles: doc.breaker_poles(c),
        letter: letter.clone(),
        name: c.name.clone(),
        number: 0,
        holder: c.differential,
        rating_a: c.breaker_a,
        sensitivity_ma: c.rcd.map_or(0, |r| r.sensitivity_ma),
        section_x10: c.section_x10,
        lines,
        device: String::new(),
        cable: layout::cable_text(doc, c),
        feeds,
    }];
    // Its board devices right after it, in the order of its branches.
    for b in &c.branches {
        if let Some(key) = b.device.as_deref() {
            out.push(Slot {
                kind: SlotKind::Device,
                target: Target {
                    t: "branch",
                    id: b.id,
                },
                row: 0,
                start: 0,
                modules: device_modules(key, c.three_phase),
                poles: if c.three_phase {
                    doc.network.poles()
                } else {
                    2
                },
                letter: letter.clone(),
                name: String::new(),
                number: 0,
                holder: c.differential,
                rating_a: 0,
                sensitivity_ma: 0,
                section_x10: 0,
                lines: vec![],
                device: key.to_string(),
                cable: String::new(),
                feeds: None,
            });
        }
    }
    out
}

fn differential_slot(doc: &Document, d: &Differential, number: u32) -> Slot {
    Slot {
        kind: SlotKind::Differential,
        target: Target {
            t: "differential",
            id: d.id,
        },
        row: 0,
        start: 0,
        modules: differential_modules(doc),
        poles: doc.network.poles(),
        letter: String::new(),
        name: d.name.clone(),
        number,
        holder: d.parent.unwrap_or(d.board),
        rating_a: d.rating_a,
        sensitivity_ma: d.sensitivity_ma,
        section_x10: 0,
        lines: vec![
            format!(
                "{}A {}",
                d.rating_a,
                layout::sensitivity_text(doc, d.sensitivity_ma)
            ),
            format!("Type {:?}", d.kind),
        ],
        device: String::new(),
        cable: String::new(),
        feeds: None,
    }
}

/// The devices of one board in groups kept together on a row when they can be: the circuits right on a sub-board's
/// feed, then each differential with its own circuits, in the diagram's order (`Document::board_holders`). On the
/// main board the surge arrester follows the first head, or comes first when there is none.
fn groups(doc: &Document, labels: &Labels, board: Id) -> Vec<Vec<Slot>> {
    let mut out: Vec<Vec<Slot>> = Vec::new();
    let mut number = 0;
    let mut surge = (board == doc.main_board() && doc.surge).then(|| surge_slot(doc, board));
    for holder in doc.board_holders(board) {
        let mut g = Vec::new();
        let differential = doc.differentials.iter().find(|d| d.id == holder);
        if let Some(d) = differential {
            number += 1;
            g.push(differential_slot(doc, d, number));
        }
        g.extend(
            doc.circuits
                .iter()
                .filter(|c| c.differential == holder)
                .flat_map(|c| circuit_slots(doc, labels, c)),
        );
        if !g.is_empty() {
            out.push(g);
        }
        if differential.is_some_and(|d| d.parent.is_none()) {
            if let Some(s) = surge.take() {
                out.push(vec![s]);
            }
        }
    }
    if let Some(s) = surge {
        out.insert(0, vec![s]);
    }
    out
}

fn surge_slot(doc: &Document, board: Id) -> Slot {
    Slot {
        kind: SlotKind::Surge,
        target: Target { t: "surge", id: 0 },
        row: 0,
        start: 0,
        modules: surge_modules(doc),
        poles: doc.network.poles(),
        letter: String::new(),
        name: String::new(),
        number: 0,
        holder: board,
        rating_a: 0,
        sensitivity_ma: 0,
        section_x10: 0,
        lines: vec![],
        device: String::new(),
        cable: String::new(),
        feeds: None,
    }
}

/// Lays the groups on rows of `width` modules: a group that does not fit in what is left of a row starts the next
/// one, unless it is wider than a whole row, and is then cut where the row ends. Returns the rows taken.
fn pack(groups: &mut [Vec<Slot>], width: u32) -> u32 {
    let (mut row, mut at) = (0u32, 0u32);
    for g in groups.iter_mut() {
        let total: u32 = g.iter().map(|s| s.modules).sum();
        if at > 0 && at + total > width && total <= width {
            row += 1;
            at = 0;
        }
        for s in g.iter_mut() {
            if at + s.modules > width && at > 0 {
                row += 1;
                at = 0;
            }
            s.row = row;
            s.start = at;
            at += s.modules;
        }
    }
    if at == 0 && row > 0 {
        row
    } else {
        row + 1
    }
}

/// The front of every board, in the order of `Document::ordered_boards`.
pub fn faces(doc: &Document, labels: &Labels) -> Vec<BoardFace> {
    doc.ordered_boards()
        .into_iter()
        .map(|board| {
            let mut gs = groups(doc, labels, board.id);
            let width = board.row_modules;
            let taken = pack(&mut gs, width);
            let slots: Vec<Slot> = gs.into_iter().flatten().collect();
            let used: u32 = slots.iter().map(|s| s.modules).sum();
            // The smallest enclosure that keeps the reserve: used <= (100 - reserve) % of rows x width.
            let keep = 100 - RESERVE_PERCENT;
            let for_reserve = (used * 100).div_ceil(keep * width).max(1);
            let rows = taken.max(for_reserve);
            let room = rows * width;
            let free = room - used;
            let spare = (0..rows)
                .filter_map(|row| {
                    let end = slots
                        .iter()
                        .filter(|s| s.row == row)
                        .map(|s| s.start + s.modules)
                        .max()
                        .unwrap_or(0);
                    (end < width).then_some(Spare {
                        row,
                        start: end,
                        modules: width - end,
                    })
                })
                .collect();
            let circuits = doc
                .circuits
                .iter()
                .filter(|c| doc.board_of(c) == Some(board.id))
                .count() as u32;
            BoardFace {
                board: board.id,
                name: labels.boards.get(&board.id).cloned().unwrap_or_default(),
                fed_by: board
                    .feed
                    .and_then(|f| labels.circuits.get(&f).cloned())
                    .unwrap_or_default(),
                rows,
                row_modules: width,
                used,
                free,
                free_percent: free * 100 / room,
                slots,
                spare,
                supply: if board.feed.is_none() {
                    layout::supply_text(doc)
                } else {
                    String::new()
                },
                earth_terminals: circuits + 1,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::labels;

    /// A new document (3 x 400 V + N, a 300 mA head and a 30 mA under it) with `n` circuits under the 30 mA.
    fn doc_with(n: usize) -> Document {
        let mut doc = Document::new();
        let under = doc.differentials[1].id;
        for _ in 0..n {
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, under));
        }
        doc
    }

    fn face(doc: &Document) -> BoardFace {
        faces(doc, &labels::compute(doc)).remove(0)
    }

    #[test]
    fn a_single_phase_breaker_takes_two_modules_and_a_four_pole_differential_four() {
        let doc = doc_with(3);
        let f = face(&doc);
        let kinds: Vec<(SlotKind, u32)> = f.slots.iter().map(|s| (s.kind, s.modules)).collect();
        assert_eq!(
            kinds,
            vec![
                (SlotKind::Differential, 4),
                (SlotKind::Differential, 4),
                (SlotKind::Breaker, 2),
                (SlotKind::Breaker, 2),
                (SlotKind::Breaker, 2)
            ]
        );
        assert_eq!(f.used, 14);
        assert_eq!(f.slots[2].letter, "A");
        assert_eq!(f.slots[2].lines, vec!["C20"]);
        assert_eq!(f.slots[2].cable, "XVB 3G2,5");
    }

    #[test]
    fn widths_follow_the_network_and_the_circuit() {
        let mut doc = doc_with(3);
        doc.circuits[1].three_phase = true;
        doc.circuits[2].rcd = Some(Rcd {
            sensitivity_ma: 30,
            kind: DifferentialType::A,
        });
        let f = face(&doc);
        assert_eq!(f.slots[3].modules, 4, "3P+N on 3 x 400 V + N");
        assert_eq!((f.slots[4].kind, f.slots[4].modules), (SlotKind::Rcbo, 2));
        assert_eq!(f.slots[4].lines, vec!["C20", "Δ0,03A A"]);
        doc.network = Network::Mono230;
        doc.circuits[1].three_phase = false;
        let f = face(&doc);
        assert_eq!(f.slots[0].modules, 2, "a two-pole differential");
        assert_eq!(f.slots[3].modules, 2);
        doc.network = Network::Bi230;
        assert_eq!(face(&doc).slots[3].modules, 2, "two phases: 2P");
    }

    #[test]
    fn a_breaker_has_the_same_poles_in_every_view() {
        for (network, three_phase, poles) in [
            (Network::Mono230, false, 2),
            (Network::Bi230, false, 2),
            (Network::Tri230, false, 2),
            (Network::Tri230, true, 3),
            (Network::Tri400N, false, 2),
            (Network::Tri400N, true, 4),
        ] {
            let mut doc = doc_with(1);
            doc.network = network;
            doc.circuits[0].three_phase = three_phase;
            let labels = labels::compute(&doc);
            assert_eq!(face(&doc).slots[2].poles, poles, "{network:?}");
            assert_eq!(crate::listing::rows(&doc, &labels)[0].poles, poles);
            let written = format!("{poles}P");
            assert!(
                layout::unifilaire(&doc, &labels)
                    .texts
                    .iter()
                    .any(|t| t.text == written),
                "{network:?}: {written} on the diagram"
            );
        }
    }

    #[test]
    fn the_enclosure_keeps_a_fifth_free() {
        // 4 + 4 + 2 = 10 modules on one row of 13: 10 <= 0.8 x 13, one row, 3 free (23 %).
        let f = face(&doc_with(1));
        assert_eq!((f.used, f.rows, f.free, f.free_percent), (10, 1, 3, 23));
        // 12 > 10.4: a second row is proposed, 14 free.
        let f = face(&doc_with(2));
        assert_eq!((f.used, f.rows, f.free), (12, 2, 14));
        assert!(f.free_percent >= RESERVE_PERCENT);
        assert_eq!(
            f.spare,
            vec![
                Spare {
                    row: 0,
                    start: 12,
                    modules: 1
                },
                Spare {
                    row: 1,
                    start: 0,
                    modules: 13
                }
            ]
        );
        assert_eq!(f.spare.iter().map(|s| s.modules).sum::<u32>(), f.free);
    }

    #[test]
    fn a_group_that_does_not_fit_starts_the_next_row() {
        let mut doc = doc_with(4);
        // A second 30 mA under the head, with 4 circuits: 4 on row 0, then 4 + 8 = 12 on row 1 and on row 2.
        let head = doc.differentials[0].id;
        let main = doc.main_board();
        let second = doc.fresh_id();
        doc.differentials.push(Differential {
            id: second,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 40,
            parent: Some(head),
            board: main,
            name: String::new(),
        });
        for _ in 0..4 {
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, second));
        }
        let f = face(&doc);
        let diff2 = f.slots.iter().find(|s| s.target.id == second).unwrap();
        assert_eq!(
            (diff2.row, diff2.start),
            (2, 0),
            "kept with its circuits on a new row"
        );
        assert!(f.slots.iter().all(|s| s.start + s.modules <= 13));
    }

    #[test]
    fn wider_rows_hold_more_and_each_board_has_its_own() {
        use crate::command::{apply, Command};
        let mut doc = doc_with(20);
        let main = doc.main_board();
        let feed = doc.circuits[19].id;
        apply(
            &mut doc,
            &Command::AddBoard {
                circuit: feed,
                name: "Garage".into(),
            },
        )
        .unwrap();
        let sub = doc.boards[1].id;
        let under = doc.differentials[1].id;
        let narrow = faces(&doc, &labels::compute(&doc));
        for modules in ROW_WIDTHS {
            apply(
                &mut doc,
                &Command::SetBoardWidth {
                    board: main,
                    modules,
                },
            )
            .unwrap();
            let fs = faces(&doc, &labels::compute(&doc));
            let f = &fs[0];
            assert_eq!(f.row_modules, modules);
            assert!(f.slots.iter().all(|s| s.start + s.modules <= modules));
            assert_eq!(f.used, narrow[0].used);
            assert!(f.rows <= narrow[0].rows && f.free_percent >= RESERVE_PERCENT);
            assert_eq!(f.free, f.spare.iter().map(|s| s.modules).sum::<u32>());
            assert_eq!(fs[1], narrow[1], "the sub-board keeps its own width");
        }
        for (board, modules) in [(main, 14), (main, 0), (under, 18)] {
            assert!(apply(&mut doc, &Command::SetBoardWidth { board, modules }).is_err());
        }
        assert_eq!(
            (
                doc.boards[0].row_modules,
                doc.board(sub).unwrap().row_modules
            ),
            (24, 13)
        );
    }

    #[test]
    fn a_group_wider_than_a_row_is_cut() {
        let f = face(&doc_with(12));
        assert!(f.slots.iter().all(|s| s.start + s.modules <= 13));
        assert!(f.slots.last().unwrap().row > f.slots[1].row);
        assert_eq!(f.used, 4 + 4 + 12 * 2);
    }

    #[test]
    fn the_surge_arrester_follows_the_head_and_board_devices_their_breaker() {
        let mut doc = doc_with(1);
        doc.surge = true;
        let p = doc.fresh_id();
        let b = doc.fresh_id();
        let mut branch = Branch::new(b, vec![Point::new(p, "light")]);
        branch.device = Some("teleswitch".into());
        branch.buttons = 2;
        doc.circuits[0].branches.push(branch);
        let f = face(&doc);
        let kinds: Vec<SlotKind> = f.slots.iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            vec![
                SlotKind::Differential,
                SlotKind::Surge,
                SlotKind::Differential,
                SlotKind::Breaker,
                SlotKind::Device
            ]
        );
        assert_eq!(f.slots[4].device, "teleswitch");
        assert_eq!(f.slots[4].letter, "A");
        assert_eq!(f.slots[4].target, Target { t: "branch", id: b });
    }

    #[test]
    fn the_surge_arrester_stays_without_a_head_differential() {
        let mut doc = Document::new();
        doc.differentials.clear();
        doc.surge = true;
        let f = face(&doc);
        assert_eq!(f.slots.len(), 1);
        assert_eq!(f.slots[0].kind, SlotKind::Surge);
    }

    #[test]
    fn labels_carry_names_and_differentials_their_number() {
        let mut doc = doc_with(1);
        doc.differentials[1].name = "Étage".into();
        doc.circuits[0].name = "Chambre 2".into();
        let f = face(&doc);
        let got: Vec<(u32, &str)> = f
            .slots
            .iter()
            .map(|s| (s.number, s.name.as_str()))
            .collect();
        assert_eq!(got, vec![(1, ""), (2, "Étage"), (0, "Chambre 2")]);
    }

    #[test]
    fn each_place_says_what_feeds_it() {
        let doc = doc_with(1);
        let (main, head, under) = (
            doc.main_board(),
            doc.differentials[0].id,
            doc.differentials[1].id,
        );
        let f = face(&doc);
        let holders: Vec<(Id, u32, u32)> = f
            .slots
            .iter()
            .map(|s| (s.holder, s.sensitivity_ma, s.section_x10))
            .collect();
        assert_eq!(holders, vec![(main, 300, 0), (head, 30, 0), (under, 0, 25)]);
    }

    #[test]
    fn every_board_device_of_the_catalog_has_a_width() {
        for d in catalog::DEVICES {
            assert!(
                (1..=4).contains(&device_modules(d.key, false))
                    && (1..=4).contains(&device_modules(d.key, true)),
                "{}",
                d.key
            );
        }
    }

    #[test]
    fn a_sub_board_has_its_own_face_after_the_main_one() {
        let mut doc = doc_with(2);
        let feed = doc.circuits[1].id;
        let sub = doc.fresh_id();
        doc.boards.push(Board {
            id: sub,
            name: "Garage".into(),
            feed: Some(feed),
            row_modules: 13,
        });
        let id = doc.fresh_id();
        doc.circuits.push(Circuit::new(id, sub));
        let fs = faces(&doc, &labels::compute(&doc));
        assert_eq!(fs.len(), 2);
        let main_feed = fs[0].slots.iter().find(|s| s.target.id == feed).unwrap();
        assert_eq!(
            (main_feed.kind, main_feed.feeds),
            (SlotKind::Feed, Some(sub))
        );
        assert_eq!(
            (fs[1].name.as_str(), fs[1].fed_by.as_str()),
            ("Garage", "B")
        );
        assert_eq!(fs[1].slots.len(), 1);
        assert_eq!(fs[1].slots[0].letter, "C");
        assert_eq!(fs[0].earth_terminals, 3);
        assert_eq!(fs[1].earth_terminals, 2);
    }

    #[test]
    fn an_empty_board_still_has_one_row() {
        let mut doc = Document::new();
        doc.differentials.clear();
        let f = face(&doc);
        assert_eq!((f.used, f.rows, f.free), (0, 1, 13));
    }
}
