//! Calculation aid: the longest cable a circuit breaker still protects against a short circuit at its far end
//! (docs/adr/0051-aide-longueur-maximale-protegee.md).
//!
//! This is an aid shown on screen, never a validation rule: the RGIE (Livre 1, 5.3.5.5 h, p. 171-173) gives the
//! formula `I = 0,8·U / (ρ·L/S)` but none of its inputs. Every hypothesis below is therefore shown to the user
//! next to the result, and nothing here is printed in the dossier.
//!
//! - `U` = 230 V: line to neutral, or between lines on a 3x230 network; the same for every network of a dwelling.
//! - `ρ` = 1.5 × the resistivity of copper at 20 °C, as 5.3.5.5 h asks: 1.5 × 0.018 = 0.027 Ω·mm²/m (à vérifier:
//!   guides often use 0.0225, about 20 % more length).
//! - `L` = the developed length of the conductors, taken as the way there and back: twice the cable length
//!   (à vérifier: the text does not say, in French or in Dutch).
//! - `Ia` = the current that trips the breaker instantly, taken at the top of the band of its curve
//!   (EN 60898-1): 5 × In for B, 10 × In for C, 20 × In for D (à vérifier: the real value is the device's).
//!
//! Only the circuit's own cable is counted: the cable of its own that leads to one point (`Segment`) is not.

use serde::Serialize;

use crate::model::{Circuit, Curve, Document, Id};

/// Voltage of the formula, in volts.
pub const VOLTAGE_V: f64 = 230.0;
/// Resistivity used, in Ω·mm²/m: 1.5 × copper at 20 °C (5.3.5.5 h).
pub const RESISTIVITY: f64 = 0.027;
/// Data and bus cables carry no power circuit: no calculation for them.
const NO_POWER: &[&str] = &["UTP", "KNX", "RF"];

/// Multiple of the rating that trips a breaker instantly, top of the band of its curve (EN 60898-1).
pub fn trip_multiple(curve: Curve) -> u32 {
    match curve {
        Curve::B => 5,
        Curve::C => 10,
        Curve::D => 20,
    }
}

/// The result for one circuit, recomputed with every view and never saved.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProtectedLength {
    pub circuit: Id,
    /// Longest cable, in whole metres (rounded down), that keeps the minimum short-circuit current at the far
    /// end above `Ia`.
    pub max_m: u32,
    /// `Ia` used, in amperes.
    pub trip_a: u32,
    /// The length typed for the circuit is longer than `max_m`. `false` when no length is typed.
    pub over: bool,
}

/// The aid for one circuit, or `None` when it cannot be computed (no rating, no section, a data cable).
pub fn protected_length(c: &Circuit) -> Option<ProtectedLength> {
    if c.breaker_a == 0 || c.section_x10 == 0 || NO_POWER.contains(&c.cable.as_str()) {
        return None;
    }
    let trip_a = c.breaker_a * trip_multiple(c.curve);
    let section = f64::from(c.section_x10) / 10.0;
    // I = 0,8·U·S / (ρ·2L) ≥ Ia  ⇔  L ≤ 0,8·U·S / (2·ρ·Ia)
    let max = 0.8 * VOLTAGE_V * section / (2.0 * RESISTIVITY * f64::from(trip_a));
    let max_m = max.floor() as u32;
    let over = c.length_m.is_some_and(|l| l > max_m);
    Some(ProtectedLength {
        circuit: c.id,
        max_m,
        trip_a,
        over,
    })
}

/// The aid for every circuit of the document that has one, in the order of the document.
pub fn protected_lengths(doc: &Document) -> Vec<ProtectedLength> {
    doc.circuits.iter().filter_map(protected_length).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circuit(breaker_a: u32, section_x10: u32, curve: Curve, length_m: Option<u32>) -> Circuit {
        let mut c = Circuit::new(1, 1);
        c.breaker_a = breaker_a;
        c.section_x10 = section_x10;
        c.curve = curve;
        c.length_m = length_m;
        c
    }

    #[test]
    fn a_c16_on_1_5_mm2_is_protected_up_to_31_m() {
        // 0,8 × 230 × 1,5 / (2 × 0,027 × 160) = 31,9 m
        let r = protected_length(&circuit(16, 15, Curve::C, None)).unwrap();
        assert_eq!((r.max_m, r.trip_a, r.over), (31, 160, false));
    }

    #[test]
    fn a_c20_on_2_5_mm2_is_protected_up_to_42_m() {
        // 0,8 × 230 × 2,5 / (2 × 0,027 × 200) = 42,6 m
        assert_eq!(
            protected_length(&circuit(20, 25, Curve::C, None))
                .unwrap()
                .max_m,
            42
        );
    }

    #[test]
    fn curve_b_allows_twice_the_length_of_curve_c_and_d_half() {
        let c = protected_length(&circuit(16, 25, Curve::C, None))
            .unwrap()
            .max_m;
        let b = protected_length(&circuit(16, 25, Curve::B, None))
            .unwrap()
            .max_m;
        let d = protected_length(&circuit(16, 25, Curve::D, None))
            .unwrap()
            .max_m;
        assert!(b >= 2 * c && b <= 2 * c + 1, "B {b}, C {c}");
        assert!(d * 2 <= c && d * 2 + 1 >= c, "D {d}, C {c}");
    }

    #[test]
    fn a_typed_length_beyond_the_limit_is_flagged_and_one_within_is_not() {
        assert!(
            protected_length(&circuit(16, 15, Curve::C, Some(40)))
                .unwrap()
                .over
        );
        assert!(
            !protected_length(&circuit(16, 15, Curve::C, Some(31)))
                .unwrap()
                .over
        );
        assert!(
            !protected_length(&circuit(16, 15, Curve::C, None))
                .unwrap()
                .over
        );
    }

    #[test]
    fn data_cables_and_missing_values_have_no_aid() {
        let mut c = circuit(16, 15, Curve::C, Some(10));
        c.cable = "UTP".into();
        assert_eq!(protected_length(&c), None);
        assert_eq!(protected_length(&circuit(0, 15, Curve::C, None)), None);
        assert_eq!(protected_length(&circuit(16, 0, Curve::C, None)), None);
    }

    #[test]
    fn no_template_or_demo_circuit_is_over_its_protected_length() {
        // The demonstration ("example") is built from its file like the others.
        for t in crate::templates::TEMPLATES.iter().map(|t| t.key) {
            let mut doc = Document::new();
            crate::templates::build(&mut doc, t, &crate::dossier::Texts::new())
                .unwrap_or_else(|e| panic!("{t}: {e:?}"));
            for r in protected_lengths(&doc) {
                assert!(
                    !r.over,
                    "{t} : circuit {} au-delà de {} m",
                    r.circuit, r.max_m
                );
            }
        }
    }
}
