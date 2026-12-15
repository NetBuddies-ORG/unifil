use super::CoreError;
use crate::catalog;
use crate::model::{Segment, Supply, MAX_NOTE_CHARS};

/// `controlled` (format 19) is not part of the drawing: the switch before the socket says it.
pub const SOCKET_OPTIONS: [&str; 5] = [
    "earth",
    "child_safe",
    "waterproof",
    "switched",
    "controlled",
];
/// Up to 100 A for the feed of a sub-board (table 4.11 goes to 125 A for 35 mm²).
pub const BREAKERS_A: [u32; 10] = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
pub const SECTIONS_X10: [u32; 8] = [15, 25, 40, 60, 100, 160, 250, 350];
/// Cross-sections of the cable from the meter to the main board.
pub const SUPPLY_SECTIONS_X10: [u32; 5] = [60, 100, 160, 250, 350];
/// Ratings of the operator's breaker at the meter.
pub const METER_A: [u32; 5] = [25, 32, 40, 50, 63];
/// Breaking capacities of the operator's breaker, in tenths of kA: at least 6000 A (5.3.5.5 e).
pub const METER_BREAKING_KA_X10: [u32; 2] = [60, 100];
/// Highest resistance of the earth electrode accepted, in tenths of an ohm (999,9 ohms): a bound of common
/// sense, not a rule; the Livre sets none.
pub const MAX_EARTH_OHM_X10: u32 = 9_999;

/// The supply as a command sets it and as a file must hold it: every value from its list.
pub fn supply_ok(s: &Supply) -> bool {
    let cable_ok =
        |cable: &str, section_x10: u32, laying: &str, in_conduit: bool, conductors: Option<u8>| {
            catalog::CABLES.contains(&cable)
                && SUPPLY_SECTIONS_X10.contains(&section_x10)
                && catalog::laying_ok(laying, in_conduit)
                && conductors.is_none_or(|n| CONDUCTORS.contains(&n))
        };
    cable_ok(
        &s.cable,
        s.section_x10,
        &s.laying,
        s.in_conduit,
        s.conductors,
    ) && s.meter_a.is_none_or(|a| METER_A.contains(&a))
        && s.fire_class
            .as_deref()
            .is_none_or(|f| catalog::FIRE_CLASSES.contains(&f))
        && s.street.as_ref().is_none_or(|t| {
            cable_ok(
                &t.cable,
                t.section_x10,
                &t.laying,
                t.in_conduit,
                t.conductors,
            )
        })
        && s.meter_breaking_ka_x10
            .is_none_or(|k| METER_BREAKING_KA_X10.contains(&k))
        && s.earth_ohm_x10
            .is_none_or(|r| (1..=MAX_EARTH_OHM_X10).contains(&r))
        && (s.common_earth || s.common_earth_switch.is_empty())
        && clean_note(&s.common_earth_switch).is_ok_and(|t| t == s.common_earth_switch)
}

pub const MAX_BOARDS: usize = 10;
/// Boards fed one from another below the main board: three levels of sub-boards.
pub const MAX_BOARD_DEPTH: usize = 3;
/// Differentials one under another in a board: a head, one under it, one more under that (format 28; two before).
pub const MAX_DIFFERENTIAL_DEPTH: usize = 3;
/// 10 mA for a wet room device such as a whirlpool bath (format 19).
pub const SENSITIVITIES_MA: [u32; 4] = [10, 30, 100, 300];
/// Sensitivities of the residual current function of a combined breaker.
pub const RCBO_SENSITIVITIES_MA: [u32; 4] = [10, 30, 100, 300];
/// Breaking capacities offered, in tenths of kA: 3 kA at least in a dwelling (5.3.5.5 e), so nothing lower is offered.
pub const BREAKING_KA_X10: [u32; 4] = [30, 45, 60, 100];
/// Conductors of a cable, protective conductor included.
pub const CONDUCTORS: std::ops::RangeInclusive<u8> = 2..=5;
pub const MAX_LENGTH_M: u32 = 1_000;
/// 16 A for a 10 mA device in front of one appliance (format 19). A head differential still needs 40 A (5.3.5.3 a).
pub const DIFF_RATINGS_A: [u32; 4] = [16, 25, 40, 63];

/// Most intermediate switches in one two-way chain.
pub const MAX_INTERMEDIATES: u8 = 4;

/// A length typed by hand: from 1 m to `MAX_LENGTH_M`, or unknown.
pub fn length_ok(length_m: Option<u32>) -> bool {
    length_m.is_none_or(|m| (1..=MAX_LENGTH_M).contains(&m))
}

/// A point's own cable: known type, section and laying, and a sensible length.
pub fn segment_ok(s: &Segment) -> bool {
    catalog::CABLES.contains(&s.cable.as_str())
        && SECTIONS_X10.contains(&s.section_x10)
        && catalog::laying_ok(&s.laying, s.in_conduit)
        && length_ok(s.length_m)
}

/// A note as typed: spaces at either end dropped, at most `MAX_NOTE_CHARS` characters, a single line of text. A
/// control character (a line break, a tab, an escape…) or a line or paragraph separator is refused, never
/// replaced: the note is plain text, never anything else.
pub fn clean_note(note: &str) -> Result<String, CoreError> {
    clean_name(note, MAX_NOTE_CHARS)
}

/// A short free text of one line: spaces at either end dropped, at most `max` characters, no control character.
pub fn clean_name(text: &str, max: usize) -> Result<String, CoreError> {
    let text = text.trim();
    if text.chars().count() > max
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err(CoreError::InvalidValue);
    }
    Ok(text.to_string())
}

/// Most branches on one circuit.
pub const MAX_BRANCHES: usize = 64;
/// Elements chosen together on the diagram and moved or removed by one command (`MoveItems`, `DetachItems`,
/// `RemoveItems`).
pub const MAX_PICKED: usize = 64;
