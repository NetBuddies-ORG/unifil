//! Catalogue of what a point can be. The key is stable (it is stored in files); names and drawings
//! live in the UI. `official` is the symbol id of table 2.23 as listed in `docs/06-symboles-rgie.md`;
//! `None` means the symbol is not in the official table and must be explained in the legend (3.1.2.1 a).

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Kind {
    pub key: &'static str,
    pub category: &'static str,
    pub official: Option<&'static str>,
    /// Socket outlet: counts towards the eight per circuit, drawn in line with the wire.
    pub socket: bool,
    pub light: bool,
    /// Must be alone on its circuit (5.2.1.2): named in the text, whatever its power.
    pub dedicated: bool,
    /// Fixed electric heating: its circuits carry heating only, one or several heaters (5.2.1.2).
    pub heating: bool,
    /// Often 2600 W or more: then it needs a circuit of its own (5.2.1.2). The power is not in the model,
    /// so sharing a circuit is only a warning.
    pub high_power: bool,
    /// Water-using machine: needs a 30 mA differential (4.2.4.3 b).
    pub water: bool,
    pub fixed: bool,
    /// Vehicle charging point (7.22.4.1 b).
    pub charger: bool,
    /// Not an appliance (junction box, data outlet): never counted on a circuit.
    pub passive: bool,
    /// A control (family E): a switch, a dimmer, a push-button, a motion detector. It switches the lights and appliances after it
    /// on its branch (`Branch::groups`), takes no number and never counts as a point.
    pub switch: bool,
    /// A source of energy (panels, inverter): never switched by a control of its branch. Cutting it off is the
    /// isolation of a source (5.3.3.1 a.2), not a functional control (5.3.3.2).
    pub source: bool,
}

const fn k(key: &'static str, category: &'static str, official: Option<&'static str>) -> Kind {
    Kind { key, category, official, socket: false, light: false, dedicated: false, heating: false, high_power: false, water: false, fixed: false, charger: false, passive: false, switch: false, source: false }
}

pub const KINDS: &[Kind] = &[
    Kind { socket: true, ..k("socket", "sockets", Some("F6")) },
    Kind { passive: true, ..k("data_socket", "sockets", Some("F10")) },
    Kind { light: true, ..k("light", "lighting", Some("G1")) },
    Kind { light: true, ..k("wall_light", "lighting", Some("G2")) },
    Kind { light: true, ..k("fluorescent", "lighting", Some("G3")) },
    // A spot is a light point (G1) with the word "spot" written by it (`mention`), not a projector (G5 to G7).
    Kind { light: true, ..k("spot", "lighting", Some("G1")) },
    Kind { dedicated: true, water: true, ..k("washing_machine", "kitchen", Some("G29")) },
    Kind { dedicated: true, water: true, ..k("dryer", "kitchen", Some("G30")) },
    Kind { dedicated: true, water: true, ..k("dishwasher", "kitchen", Some("G31")) },
    Kind { dedicated: true, fixed: true, ..k("oven", "kitchen", Some("G28")) },
    Kind { dedicated: true, fixed: true, ..k("cooker", "kitchen", Some("G26")) },
    Kind { fixed: true, ..k("hood", "kitchen", None) },
    Kind { fixed: true, ..k("fridge", "kitchen", Some("G32")) },
    Kind { fixed: true, ..k("microwave", "kitchen", Some("G27")) },
    Kind { fixed: true, high_power: true, ..k("boiler", "heating", Some("G24")) },
    Kind { fixed: true, high_power: true, ..k("water_heater", "heating", Some("G23")) },
    Kind { fixed: true, heating: true, ..k("heater", "heating", Some("G20")) },
    // Whether a heat pump is "fixed electric heating" in the sense of 5.2.1.2 is not settled (docs/01 §7).
    Kind { fixed: true, high_power: true, ..k("heat_pump", "heating", None) },
    Kind { dedicated: true, charger: true, ..k("charger", "energy", Some("G35")) },
    Kind { source: true, ..k("solar_panels", "energy", Some("H2")) },
    Kind { source: true, ..k("inverter", "energy", Some("H4")) },
    Kind { fixed: true, ..k("fan", "other", Some("G19")) },
    Kind { fixed: true, high_power: true, ..k("motor", "other", Some("G34")) },
    Kind { passive: true, ..k("junction_box", "other", Some("B4")) },
    Kind { fixed: true, high_power: true, ..k("appliance", "other", Some("G25")) },
    // Controls (family E). The key is also the name of the drawing. A two-way switch (E7) is the whole chain:
    // E7, E9 x `Point::intermediates`, E7.
    Kind { switch: true, ..k("control_switch", "switches", Some("E1")) },
    Kind { switch: true, ..k("control_bipolar", "switches", Some("E4")) },
    Kind { switch: true, ..k("control_double", "switches", Some("E6")) },
    Kind { switch: true, ..k("control_two_way", "switches", Some("E7")) },
    Kind { switch: true, ..k("control_dimmer", "switches", Some("E10")) },
    Kind { switch: true, ..k("control_pushbutton", "switches", Some("E13")) },
    Kind { switch: true, ..k("control_detector", "switches", Some("E21")) },
];

/// A word written by the symbol of a kind drawn with another kind's symbol: a key of the interface's texts.
pub fn mention(kind: &str) -> Option<&'static str> {
    match kind {
        "spot" => Some("mention.spot"),
        _ => None,
    }
}

/// Symbols a control puts on the plan: a two-way chain has its two two-way switches (`Placed::Point`) and its
/// intermediates (`Placed::Intermediate`).
pub fn control_symbols(kind: &str) -> u32 {
    if kind == "control_two_way" { 2 } else { 1 }
}

/// Device sitting in the board, drawn on the feed of the point it drives.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Device {
    pub key: &'static str,
    pub official: Option<&'static str>,
    /// Only makes sense on a light, and is driven by push-buttons.
    pub light_only: bool,
}

pub const DEVICES: &[Device] = &[
    Device { key: "teleswitch", official: Some("E18"), light_only: true },
    Device { key: "timer", official: Some("E16"), light_only: true },
    Device { key: "contactor", official: None, light_only: false },
    Device { key: "time_switch", official: Some("E17"), light_only: false },
    Device { key: "relay", official: None, light_only: false },
    Device { key: "twilight_switch", official: None, light_only: false },
    Device { key: "load_shedder", official: None, light_only: false },
];

pub const CABLES: &[&str] = &["XVB", "EXVB", "XGB", "VOB", "VVB"];

/// Reaction to fire classes of cables (table 4.6). The real class is the manufacturer's.
pub const FIRE_CLASSES: &[&str] = &["Aca", "B1ca", "B2ca", "Cca", "Dca", "Eca", "Fca"];

/// How a cable is laid (family C). `below`: marks drawn on the other side of the wire.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Laying {
    pub key: &'static str,
    pub official: &'static str,
    pub below: bool,
    /// The cable runs in a conduit (wires such as VOB require it).
    pub conduit: bool,
}

pub const LAYINGS: &[Laying] = &[
    Laying { key: "embedded", official: "C6", below: false, conduit: false },
    Laying { key: "conduit_embedded", official: "C8", below: false, conduit: true },
    Laying { key: "surface", official: "C7", below: true, conduit: false },
    Laying { key: "conduit", official: "C4", below: false, conduit: true },
    Laying { key: "overhead", official: "C3", below: false, conduit: false },
    Laying { key: "buried", official: "C2", below: false, conduit: false },
];

pub fn device(key: &str) -> Option<&'static Device> {
    DEVICES.iter().find(|d| d.key == key)
}

pub fn laying(key: &str) -> Option<&'static Laying> {
    LAYINGS.iter().find(|l| l.key == key)
}

pub fn kind(key: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique() {
        for (i, a) in KINDS.iter().enumerate() {
            assert!(KINDS.iter().skip(i + 1).all(|b| b.key != a.key), "duplicate key {}", a.key);
        }
    }

    #[test]
    fn each_kind_has_one_dedicated_circuit_rule_at_most() {
        for k in KINDS {
            assert!([k.dedicated, k.heating, k.high_power].iter().filter(|&&b| b).count() <= 1, "{}", k.key);
            assert!(!k.passive || !(k.socket || k.light || k.fixed || k.dedicated || k.heating || k.high_power), "{}", k.key);
            assert!(!k.switch || !(k.socket || k.light || k.fixed || k.dedicated || k.heating || k.high_power || k.passive || k.water || k.charger), "{}", k.key);
            assert_eq!(k.switch, k.category == "switches", "{}", k.key);
        }
    }
}
