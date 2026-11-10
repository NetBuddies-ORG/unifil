//! Labels are computed, never stored (RGIE Livre 1, 3.1.2.1 a): one letter per circuit,
//! a rank per point, and the letter alone when the circuit feeds a single point.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::model::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Labels {
    pub circuits: BTreeMap<Id, String>,
    pub points: BTreeMap<Id, String>,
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
