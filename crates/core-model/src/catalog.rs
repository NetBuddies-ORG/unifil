//! Catalogue of what a point can be. The key is stable (it is stored in files); names and drawings
//! live in the UI. `official` is the symbol id of table 2.23 as listed in `docs/06-symboles-rgie.md`;
//! `None` means the symbol is not in the official table and must be explained in the legend (3.1.2.1 a).

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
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
    /// A control (family E): a switch, a dimmer, a motion detector. It switches the lights and appliances after it
    /// on its branch (`Branch::groups`), takes no number and never counts as a point.
    pub switch: bool,
    /// A source of energy (panels, inverter): never switched by a control of its branch. Cutting it off is the
    /// isolation of a source (5.3.3.1 a.2), not a functional control (5.3.3.2).
    pub source: bool,
}

const fn k(key: &'static str, category: &'static str, official: Option<&'static str>) -> Kind {
    Kind {
        key,
        category,
        official,
        socket: false,
        light: false,
        dedicated: false,
        heating: false,
        high_power: false,
        water: false,
        fixed: false,
        charger: false,
        passive: false,
        switch: false,
        source: false,
    }
}

pub const KINDS: &[Kind] = &[
    Kind {
        socket: true,
        ..k("socket", "sockets", Some("F6"))
    },
    Kind {
        passive: true,
        ..k("data_socket", "sockets", Some("F10"))
    },
    Kind {
        light: true,
        ..k("light", "lighting", Some("G1"))
    },
    Kind {
        light: true,
        ..k("wall_light", "lighting", Some("G2"))
    },
    Kind {
        light: true,
        ..k("fluorescent", "lighting", Some("G3"))
    },
    Kind {
        light: true,
        ..k("fluorescent_triple", "lighting", Some("G4"))
    },
    // An LED strip is one element that counts as one lamp; it is not in table 2.23 (legend).
    Kind {
        light: true,
        ..k("led_strip", "lighting", None)
    },
    Kind {
        light: true,
        ..k("floodlight", "lighting", Some("G5"))
    },
    Kind {
        light: true,
        ..k("floodlight_narrow", "lighting", Some("G6"))
    },
    Kind {
        light: true,
        ..k("floodlight_wide", "lighting", Some("G7"))
    },
    Kind {
        light: true,
        ..k("emergency_light", "lighting", Some("G9"))
    },
    Kind {
        light: true,
        ..k("emergency_block", "lighting", Some("G10"))
    },
    // A spot is a light point (G1) with the word "spot" written by it (`mention`), not a projector (G5 to G7).
    Kind {
        light: true,
        ..k("spot", "lighting", Some("G1"))
    },
    // A beacon lighting a path (format 20): a light point (G1) with the word "balise" written by it (`mention`).
    // It is lighting for the rules (5.3.5.2 b, 4.2.4.3 b; advice of the RGIE expert, 13 December 2026).
    Kind {
        light: true,
        ..k("beacon", "lighting", Some("G1"))
    },
    Kind {
        dedicated: true,
        water: true,
        ..k("washing_machine", "kitchen", Some("G29"))
    },
    Kind {
        dedicated: true,
        water: true,
        ..k("dryer", "kitchen", Some("G30"))
    },
    Kind {
        dedicated: true,
        water: true,
        ..k("dishwasher", "kitchen", Some("G31"))
    },
    Kind {
        dedicated: true,
        fixed: true,
        ..k("oven", "kitchen", Some("G28"))
    },
    Kind {
        dedicated: true,
        fixed: true,
        ..k("cooker", "kitchen", Some("G26"))
    },
    // A hob shares G26 with the cooker ("Cuisinière, taque de cuisson") and is named among the dedicated
    // appliances (5.2.1.2).
    Kind {
        dedicated: true,
        fixed: true,
        ..k("hob", "kitchen", Some("G26"))
    },
    Kind {
        fixed: true,
        ..k("hood", "kitchen", None)
    },
    Kind {
        fixed: true,
        ..k("fridge", "kitchen", Some("G32"))
    },
    Kind {
        fixed: true,
        ..k("microwave", "kitchen", Some("G27"))
    },
    Kind {
        fixed: true,
        ..k("freezer", "kitchen", Some("G33"))
    },
    Kind {
        fixed: true,
        high_power: true,
        ..k("boiler", "heating", Some("G24"))
    },
    Kind {
        fixed: true,
        high_power: true,
        ..k("water_heater", "heating", Some("G23"))
    },
    Kind {
        fixed: true,
        heating: true,
        ..k("heater", "heating", Some("G20"))
    },
    Kind {
        fixed: true,
        heating: true,
        ..k("storage_heater", "heating", Some("G21"))
    },
    Kind {
        fixed: true,
        heating: true,
        ..k("storage_heater_fan", "heating", Some("G22"))
    },
    // Whether a heat pump is "fixed electric heating" in the sense of 5.2.1.2 is not settled (docs/01 §7).
    Kind {
        fixed: true,
        high_power: true,
        ..k("heat_pump", "heating", None)
    },
    Kind {
        dedicated: true,
        charger: true,
        ..k("charger", "energy", Some("G35"))
    },
    Kind {
        source: true,
        ..k("solar_panels", "energy", Some("H2"))
    },
    Kind {
        source: true,
        ..k("inverter", "energy", Some("H4"))
    },
    // A transformer or a power supply (H1): one point of its circuit, which counts for what stands behind it
    // (`Role::Behind`). `fixed`: it counts as one socket in a mixed circuit, like any fixed appliance.
    Kind {
        fixed: true,
        ..k("transformer", "energy", Some("H1"))
    },
    // Not in table 2.23, but 3.1.2.2 a names the battery among the sources (legend).
    Kind {
        source: true,
        ..k("battery", "energy", None)
    },
    // Low current and signalling, in two families: security (alarm and detection) and door calls (bell, intercom,
    // clocks). Never counted among the points of a circuit (passive, decision of the user). Without an official
    // symbol, the legend explains the drawing (3.1.2.1 a); the symbols of ours added on 15 December 2026 sit in a
    // frame of their family (a diamond for security, a rounded box for door calls), never the square of G25.
    Kind {
        passive: true,
        ..k("alarm_panel", "security", None)
    },
    Kind {
        passive: true,
        ..k("alarm_keypad", "security", None)
    },
    Kind {
        passive: true,
        ..k("alarm_detector", "security", None)
    },
    Kind {
        passive: true,
        ..k("opening_contact", "security", None)
    },
    Kind {
        passive: true,
        ..k("smoke_detector", "security", None)
    },
    Kind {
        passive: true,
        ..k("gas_detector", "security", None)
    },
    Kind {
        passive: true,
        ..k("siren", "security", Some("G15"))
    },
    Kind {
        passive: true,
        ..k("horn", "security", Some("G14"))
    },
    Kind {
        passive: true,
        ..k("alarm", "security", None)
    },
    Kind {
        passive: true,
        ..k("intercom", "intercom", None)
    },
    Kind {
        passive: true,
        ..k("video_intercom", "intercom", None)
    },
    Kind {
        passive: true,
        ..k("door_panel", "intercom", None)
    },
    Kind {
        passive: true,
        ..k("camera", "intercom", None)
    },
    // A doorbell push-button is the push-button of table 2.23 (E13). It rings a bell, it switches no light: not a
    // control of its branch (`switch`), unlike the buttons of a teleswitch (`Branch::buttons`).
    Kind {
        passive: true,
        ..k("doorbell_button", "intercom", Some("E13"))
    },
    Kind {
        passive: true,
        ..k("bell", "intercom", Some("G12"))
    },
    Kind {
        passive: true,
        ..k("buzzer", "intercom", Some("G13"))
    },
    // The transformer of a bell (H1). Unlike `transformer`, it is low current, never counted, with no values.
    Kind {
        passive: true,
        ..k("bell_transformer", "intercom", Some("H1"))
    },
    Kind {
        passive: true,
        ..k("door_strike", "intercom", Some("G18"))
    },
    Kind {
        passive: true,
        ..k("speaker", "intercom", None)
    },
    Kind {
        passive: true,
        ..k("tv_socket", "intercom", None)
    },
    Kind {
        passive: true,
        ..k("clock", "intercom", Some("G16"))
    },
    Kind {
        passive: true,
        ..k("master_clock", "intercom", Some("G17"))
    },
    Kind {
        fixed: true,
        ..k("fan", "other", Some("G19"))
    },
    Kind {
        fixed: true,
        high_power: true,
        ..k("motor", "other", Some("G34"))
    },
    Kind {
        fixed: true,
        ..k("pump", "other", None)
    },
    Kind {
        fixed: true,
        ..k("valve", "other", None)
    },
    Kind {
        passive: true,
        ..k("junction_box", "other", Some("B4"))
    },
    Kind {
        fixed: true,
        high_power: true,
        ..k("appliance", "other", Some("G25"))
    },
    // A whirlpool bath: no symbol of its own, the fixed appliance (G25) with its name written by it (`mention`).
    // It uses water, hence behind 30 mA at most (4.2.4.3 b).
    Kind {
        fixed: true,
        high_power: true,
        water: true,
        ..k("whirlpool", "other", Some("G25"))
    },
    // Controls (family E). The key is also the name of the drawing. A two-way switch (E7) is the whole chain:
    // E7, E9 x `Point::intermediates`, E7.
    Kind {
        switch: true,
        ..k("control_switch", "switches", Some("E1"))
    },
    Kind {
        switch: true,
        ..k("control_pull", "switches", Some("E11"))
    },
    Kind {
        switch: true,
        ..k("control_bipolar", "switches", Some("E4"))
    },
    Kind {
        switch: true,
        ..k("control_double", "switches", Some("E6"))
    },
    Kind {
        switch: true,
        ..k("control_two_way", "switches", Some("E7"))
    },
    Kind {
        switch: true,
        ..k("control_dimmer", "switches", Some("E10"))
    },
    // Bipolar dimmer: the marks of E4 and E10 on one stroke, not in table 2.23 (legend; format 20).
    Kind {
        switch: true,
        ..k("control_dimmer_bipolar", "switches", None)
    },
    Kind {
        switch: true,
        ..k("control_detector", "switches", Some("E21"))
    },
    // Motion detectors in the shape of a cone, orientable on the position plan (not in table 2.23: legend, format 27).
    Kind {
        switch: true,
        ..k("control_detector_wide", "switches", None)
    },
    Kind {
        switch: true,
        ..k("control_detector_narrow", "switches", None)
    },
];

/// The families of low current and signalling: never counted on a circuit.
pub const SIGNAL: &[&str] = &["security", "intercom"];

/// A shortcut of the library: a kind with some options already set ("Prise étanche" is a socket with its
/// waterproof option). Never stored: a command that adds an element of `key` adds an element of `kind` with these
/// options, in one step that one undo takes back. The key is never one of `KINDS`.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Preset {
    pub key: &'static str,
    pub kind: &'static str,
    /// Socket outlets in the same box (F2).
    pub per_box: u8,
    /// Watertight socket (F3, letter "h").
    pub waterproof: bool,
    /// Socket with a built-in two-pole switch (F7).
    pub switched: bool,
}

const fn socket(key: &'static str, per_box: u8, waterproof: bool, switched: bool) -> Preset {
    Preset {
        key,
        kind: "socket",
        per_box,
        waterproof,
        switched,
    }
}

pub const PRESETS: &[Preset] = &[
    socket("socket_double", 2, false, false),
    socket("socket_triple", 3, false, false),
    socket("socket_waterproof", 1, true, false),
    socket("socket_switched", 1, false, true),
];

pub fn preset(key: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.key == key)
}

/// The kind an element added as `key` is: `key` itself for a kind, the kind of a shortcut.
pub fn kind_or_preset(key: &str) -> Option<&'static Kind> {
    kind(key).or_else(|| preset(key).and_then(|p| kind(p.kind)))
}

/// A word written by the symbol of a kind drawn with another kind's symbol: a key of the interface's texts.
pub fn mention(kind: &str) -> Option<&'static str> {
    match kind {
        "spot" => Some("mention.spot"),
        "beacon" => Some("mention.beacon"),
        "whirlpool" => Some("mention.whirlpool"),
        _ => None,
    }
}

/// Symbols a control puts on the plan: a two-way chain has its two two-way switches (`Placed::Point`) and its
/// intermediates (`Placed::Intermediate`).
pub fn control_symbols(kind: &str) -> u32 {
    if kind == "control_two_way" {
        2
    } else {
        1
    }
}

/// Device sitting in the board, drawn on the feed of the point it drives.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Device {
    pub key: &'static str,
    pub official: Option<&'static str>,
    /// Drives lights (and what a switch could switch) on its branch: a teleswitch, which has push-buttons
    /// (`Branch::buttons`), or a timer.
    pub light_only: bool,
}

pub const DEVICES: &[Device] = &[
    Device {
        key: "teleswitch",
        official: Some("E18"),
        light_only: true,
    },
    Device {
        key: "timer",
        official: Some("E16"),
        light_only: true,
    },
    Device {
        key: "contactor",
        official: None,
        light_only: false,
    },
    Device {
        key: "time_switch",
        official: Some("E17"),
        light_only: false,
    },
    Device {
        key: "relay",
        official: None,
        light_only: false,
    },
    Device {
        key: "twilight_switch",
        official: None,
        light_only: false,
    },
    Device {
        key: "load_shedder",
        official: None,
        light_only: false,
    },
];

pub const CABLES: &[&str] = &[
    "XVB", "EXVB", "XGB", "VOB", "VOBst", "VVB", "H07V-U", "H07V-R", "H07V-K", "PREFLEX", "SVV",
    "UTP", "KNX", "RF",
];

/// Reaction to fire classes of cables (table 4.6). The real class is the manufacturer's.
pub const FIRE_CLASSES: &[&str] = &["Aca", "B1ca", "B2ca", "Cca", "Dca", "Eca", "Fca"];

/// How a cable is laid (family C). `below`: marks drawn on the other side of the wire. Whether it runs in a conduit
/// is a choice of its own (`Circuit::in_conduit`, format 21), offered when `conduit` says how to draw it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Laying {
    pub key: &'static str,
    pub official: &'static str,
    pub below: bool,
    /// The marks of this laying in a conduit; `None`: never in a conduit (overhead).
    pub conduit: Option<ConduitMark>,
}

/// The marks of a laying in a conduit. Only "embedded in a conduit" has a symbol of its own (C8); the others are the
/// laying's marks with the circle of C4 beside them, a combination of ours explained in the legend (3.1.2.1 a).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ConduitMark {
    /// Drawn as `laying_{key}`.
    pub key: &'static str,
    /// The symbol of table 2.23, `None` for a combination of ours.
    pub official: Option<&'static str>,
}

pub const LAYINGS: &[Laying] = &[
    Laying {
        key: "embedded",
        official: "C6",
        below: false,
        conduit: Some(ConduitMark {
            key: "conduit_embedded",
            official: Some("C8"),
        }),
    },
    Laying {
        key: "surface",
        official: "C7",
        below: true,
        conduit: Some(ConduitMark {
            key: "conduit_surface",
            official: None,
        }),
    },
    Laying {
        key: "overhead",
        official: "C3",
        below: false,
        conduit: None,
    },
    Laying {
        key: "buried",
        official: "C2",
        below: false,
        conduit: Some(ConduitMark {
            key: "conduit_buried",
            official: None,
        }),
    },
];

/// Layings of format 20 and before that carried the conduit, read again as a laying and a conduit (`migrate::to_21`).
pub const OLD_CONDUIT_LAYINGS: &[(&str, &str)] =
    &[("conduit_embedded", "embedded"), ("conduit", "surface")];

/// What is drawn on a cable: the key of its marks (`laying_{key}`) and whether they are of table 2.23.
pub fn laying_marks(laying: &str, in_conduit: bool) -> Option<(&'static str, bool)> {
    let l = self::laying(laying)?;
    match l.conduit.filter(|_| in_conduit) {
        Some(m) => Some((m.key, m.official.is_some())),
        None => Some((l.key, true)),
    }
}

/// A laying, and whether a conduit is possible with it: what a document may hold.
pub fn laying_ok(laying: &str, in_conduit: bool) -> bool {
    self::laying(laying).is_some_and(|l| !in_conduit || l.conduit.is_some())
}

/// What a cable's conduit is made of (format 20), written before the cable ("ICTA - XVB 3G2,5 Cca"). The Livre 1
/// does not note it (3.1.2.2 a asks only the laying, C4 / C8): an extra piece of information, with no rule. `text`
/// is printed as is in every language; "RIG" is explained in the legend (`legend_key`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Conduit {
    pub key: &'static str,
    pub text: &'static str,
    pub legend_key: Option<&'static str>,
}

pub const CONDUITS: &[Conduit] = &[
    Conduit {
        key: "icta",
        text: "ICTA",
        legend_key: None,
    },
    Conduit {
        key: "rigid",
        text: "RIG",
        legend_key: Some("conduit_rigid"),
    },
];

pub fn conduit(key: &str) -> Option<&'static Conduit> {
    CONDUITS.iter().find(|c| c.key == key)
}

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
            assert!(
                KINDS.iter().skip(i + 1).all(|b| b.key != a.key),
                "duplicate key {}",
                a.key
            );
        }
    }

    #[test]
    fn kinds_without_an_official_symbol_are_the_ones_of_the_legend() {
        let none: Vec<&str> = KINDS
            .iter()
            .filter(|k| k.official.is_none())
            .map(|k| k.key)
            .collect();
        for key in [
            "led_strip",
            "control_dimmer_bipolar",
            "control_detector_wide",
            "control_detector_narrow",
            "battery",
            "tv_socket",
            "speaker",
            "intercom",
            "smoke_detector",
            "alarm",
            "alarm_panel",
            "alarm_keypad",
            "alarm_detector",
            "opening_contact",
            "gas_detector",
            "video_intercom",
            "door_panel",
            "camera",
            "pump",
            "valve",
            "hood",
            "heat_pump",
        ] {
            assert!(none.contains(&key), "{key}");
        }
        let signal: Vec<&Kind> = KINDS
            .iter()
            .filter(|k| SIGNAL.contains(&k.category))
            .collect();
        assert!(signal.len() >= 22);
        assert!(
            signal.iter().all(|k| k.passive),
            "signalling is never counted"
        );
    }

    #[test]
    fn presets_are_options_of_a_kind_never_a_kind() {
        for p in PRESETS {
            assert!(kind(p.key).is_none(), "{}", p.key);
            assert!(kind(p.kind).is_some_and(|k| k.socket), "{}", p.key);
            assert!((1..=4).contains(&p.per_box), "{}", p.key);
            assert_eq!(kind_or_preset(p.key).map(|k| k.key), Some(p.kind));
        }
        for (i, a) in PRESETS.iter().enumerate() {
            assert!(PRESETS[i + 1..].iter().all(|b| b.key != a.key), "{}", a.key);
        }
    }

    #[test]
    fn each_kind_has_one_dedicated_circuit_rule_at_most() {
        for k in KINDS {
            assert!(
                [k.dedicated, k.heating, k.high_power]
                    .iter()
                    .filter(|&&b| b)
                    .count()
                    <= 1,
                "{}",
                k.key
            );
            assert!(
                !k.passive
                    || !(k.socket
                        || k.light
                        || k.fixed
                        || k.dedicated
                        || k.heating
                        || k.high_power),
                "{}",
                k.key
            );
            assert!(
                !k.switch
                    || !(k.socket
                        || k.light
                        || k.fixed
                        || k.dedicated
                        || k.heating
                        || k.high_power
                        || k.passive
                        || k.water
                        || k.charger),
                "{}",
                k.key
            );
            assert_eq!(k.switch, k.category == "switches", "{}", k.key);
        }
    }
}
