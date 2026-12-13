//! Labels are computed, never stored (RGIE Livre 1, 3.1.2.1 a): one letter per circuit,
//! a rank per numbered point (`Circuit::loads`), and the letter alone when the circuit feeds a single point.
//! Controls and plugged appliances take no number: they carry the labels of what they serve.
//! One sequence of letters for the whole installation, board after board (`Document::ordered_circuits`): a
//! letter never repeats from one board to another, and the feed of a sub-board, an elementary circuit (2.6.1),
//! takes a letter like any other. The supply from the meter takes none (docs/01-domaine-rgie.md).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::model::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Labels {
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub circuits: BTreeMap<Id, String>,
    /// Every element of every branch. A numbered point (`Role::Load`) has its own label. A control carries the
    /// labels of the lights it switches, in the order of their numbers, "A2, A3" (3.1.2.1 a speaks of one point;
    /// listing them is a choice of Unifil, to be checked), and none while it switches nothing. An appliance plugged
    /// into a socket carries the label of its socket.
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub points: BTreeMap<Id, String>,
    /// Board names as written; empty for a main board left with its default name (the UI names it).
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub boards: BTreeMap<Id, String>,
    /// The label of the push-buttons of a teleswitch, by branch: every point it drives (`Branch::driven`), in order,
    /// like a switch ("A1, A2"); empty while it drives nothing. Only for branches with a teleswitch.
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub branches: BTreeMap<Id, String>,
}

fn letter(index: usize) -> String {
    let a = b'A';
    if index < 26 {
        ((a + index as u8) as char).to_string()
    } else {
        format!(
            "{}{}",
            (a + (index / 26 - 1) as u8) as char,
            (a + (index % 26) as u8) as char
        )
    }
}

/// The number of each numbered point of the circuit, from 1, in drawing order; controls and plugged appliances
/// take none.
pub fn numbers(c: &Circuit) -> BTreeMap<Id, usize> {
    c.loads().enumerate().map(|(j, p)| (p.id, j + 1)).collect()
}

pub fn compute(doc: &Document) -> Labels {
    let mut out = Labels::default();
    for (i, c) in doc.ordered_circuits().into_iter().enumerate() {
        let l = letter(i);
        let numbers = numbers(c);
        let alone = numbers.len() == 1;
        for (id, n) in &numbers {
            out.points
                .insert(*id, if alone { l.clone() } else { format!("{l}{n}") });
        }
        for b in &c.branches {
            for g in b.groups() {
                let served: Vec<String> = g
                    .served()
                    .filter_map(|id| out.points.get(id).cloned())
                    .collect();
                let text = served.join(", ");
                for id in &g.controls {
                    out.points.insert(*id, text.clone());
                }
            }
            for (p, r) in b.items.iter().zip(b.roles()) {
                if let Role::Plugged { socket } = r {
                    let text = out.points.get(&socket).cloned().unwrap_or_default();
                    out.points.insert(p.id, text);
                }
            }
            if b.has_buttons() {
                let driven: Vec<String> = b
                    .driven()
                    .iter()
                    .filter_map(|id| out.points.get(id).cloned())
                    .collect();
                out.branches.insert(b.id, driven.join(", "));
            }
        }
        out.circuits.insert(c.id, l);
    }
    for b in &doc.boards {
        out.boards.insert(b.id, b.name.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_and_plugged_appliances_take_no_number() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut a = Circuit::new(10, child);
        a.branches.push(Branch::new(
            20,
            vec![Point::new(11, "control_switch"), Point::new(12, "light")],
        ));
        let mut b = Circuit::new(30, child);
        b.branches.push(Branch::new(
            40,
            vec![Point::new(31, "socket"), Point::new(32, "washing_machine")],
        ));
        b.branches.push(Branch::new(
            41,
            vec![
                Point::new(33, "control_double"),
                Point::new(34, "light"),
                Point::new(35, "spot"),
                Point::new(36, "socket"),
            ],
        ));
        doc.circuits.extend([a, b]);
        let l = compute(&doc);
        // A switch and its light: one point, the letter alone.
        assert_eq!((l.points[&11].as_str(), l.points[&12].as_str()), ("A", "A"));
        // The machine on its socket carries the socket's number; a double switch both its lights.
        let got: Vec<&str> = (31..=36).map(|id| l.points[&id].as_str()).collect();
        assert_eq!(got, ["B1", "B1", "B2, B3", "B2", "B3", "B4"]);
        assert_eq!(numbers(&doc.circuits[1]).len(), 4);
    }

    #[test]
    fn a_passive_element_is_numbered_like_any_point_but_never_counted_by_the_rules() {
        // State of 22 November 2026 (data outlet and signalling alike): the number is drawn on the schematic and
        // the plan; only `rules::loads` leaves passive kinds out of the eight points. To settle with the expert.
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut a = Circuit::new(10, child);
        a.branches.push(Branch::new(
            20,
            vec![
                Point::new(11, "socket"),
                Point::new(12, "data_socket"),
                Point::new(13, "bell"),
            ],
        ));
        doc.circuits.push(a);
        let l = compute(&doc);
        assert_eq!(
            (
                l.points[&11].as_str(),
                l.points[&12].as_str(),
                l.points[&13].as_str()
            ),
            ("A1", "A2", "A3")
        );
    }

    #[test]
    fn letters_go_past_z() {
        assert_eq!(letter(0), "A");
        assert_eq!(letter(25), "Z");
        assert_eq!(letter(26), "AA");
        assert_eq!(letter(27), "AB");
    }
}
