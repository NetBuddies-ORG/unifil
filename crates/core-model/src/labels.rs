//! Labels are computed, never stored (RGIE Livre 1, 3.1.2.1 a): one letter per circuit,
//! a rank per point, and the letter alone when the circuit feeds a single point.
//! One sequence of letters for the whole installation, board after board (`Document::ordered_circuits`): a
//! letter never repeats from one board to another, and the feed of a sub-board, an elementary circuit (2.6.1),
//! takes a letter like any other. The supply from the meter takes none (docs/01-domaine-rgie.md).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::model::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Labels {
    pub circuits: BTreeMap<Id, String>,
    pub points: BTreeMap<Id, String>,
    /// Board names as written; empty for a main board left with its default name (the UI names it).
    pub boards: BTreeMap<Id, String>,
    /// The label of a light's switch when it also switches other lights of its circuit (`Point::switched_with`):
    /// every point it switches, in the order of their numbers, "A2, A3" (3.1.2.1 a speaks of one point; listing
    /// them is a choice of Unifil, to be checked). Absent when the switch serves its own point only.
    pub controls: BTreeMap<Id, String>,
}

fn letter(index: usize) -> String {
    let a = b'A';
    if index < 26 {
        ((a + index as u8) as char).to_string()
    } else {
        format!("{}{}", (a + (index / 26 - 1) as u8) as char, (a + (index % 26) as u8) as char)
    }
}

pub fn compute(doc: &Document) -> Labels {
    let mut out = Labels::default();
    for (i, c) in doc.ordered_circuits().into_iter().enumerate() {
        let l = letter(i);
        for (j, p) in c.points.iter().enumerate() {
            let label = if c.points.len() == 1 { l.clone() } else { format!("{}{}", l, j + 1) };
            out.points.insert(p.id, label);
        }
        out.circuits.insert(c.id, l);
        for master in c.points.iter().filter(|p| c.points.iter().any(|x| x.switched_with == Some(p.id))) {
            let served: Vec<String> = c.points.iter().filter(|x| x.id == master.id || x.switched_with == Some(master.id)).filter_map(|x| out.points.get(&x.id).cloned()).collect();
            out.controls.insert(master.id, served.join(", "));
        }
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
    fn letters_go_past_z() {
        assert_eq!(letter(0), "A");
        assert_eq!(letter(25), "Z");
        assert_eq!(letter(26), "AA");
        assert_eq!(letter(27), "AB");
    }
}
