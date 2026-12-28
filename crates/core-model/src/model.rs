//! The single document model. The single-line diagram and the position plan are two views of it.

use serde::{Deserialize, Serialize};

use crate::catalog;

pub type Id = u32;

/// Supply network at the meter.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    /// Single-phase 230 V.
    Mono230,
    /// Two phases of a 3 x 230 V network, no neutral: two live conductors like `Mono230`, written "2 x 230 V"
    /// (format 19).
    Bi230,
    /// Three-phase 3 x 230 V, no neutral.
    Tri230,
    /// Three-phase 3 x 400 V + N.
    Tri400N,
}

impl Network {
    /// Number of poles of the protective devices on this network.
    pub fn poles(self) -> u8 {
        match self {
            Network::Mono230 | Network::Bi230 => 2,
            Network::Tri230 => 3,
            Network::Tri400N => 4,
        }
    }
    pub fn is_three_phase(self) -> bool {
        !matches!(self, Network::Mono230 | Network::Bi230)
    }
    /// Conductors of a three-phase cable, earth included.
    pub fn three_phase_conductors(self) -> u8 {
        match self {
            Network::Tri230 => 4,
            _ => 5,
        }
    }
    /// Voltage as written next to the meter and in the title block. Not a translatable sentence.
    pub fn text(self) -> &'static str {
        match self {
            Network::Mono230 => "1 x 230 V",
            Network::Bi230 => "2 x 230 V",
            Network::Tri230 => "3 x 230 V",
            Network::Tri400N => "3 x 400 V + N",
        }
    }
}

/// Type of a residual current device. AC is excluded (5.3.5.3 a); F is offered for a combined breaker, not
/// named by the text (to be checked).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DifferentialType {
    A,
    B,
    F,
}

/// Tripping curve of a breaker. Livre 1 imposes none; figure 3.1 uses C everywhere.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Curve {
    B,
    #[default]
    C,
    D,
}

/// The residual current function of a combined breaker (RCBO): one device, one circuit. The text treats it as a
/// residual current device (4.4.4.2, 5.3.5.5 e).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rcd {
    pub sensitivity_ma: u32,
    pub kind: DifferentialType,
}

/// A cable of its own for the stretch that leads to one point (a longer run to a remote point, through a junction
/// box). Conductors and protective conductor follow the circuit's cable.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// One of `catalog::CABLES`.
    pub cable: String,
    pub section_x10: u32,
    /// Key of `catalog::LAYINGS`.
    pub laying: String,
    /// The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_conduit: bool,
    /// Typed by hand, for the list of materials; not printed on the diagram (3.1.2.2 b only asks it outside dwellings).
    #[serde(default)]
    pub length_m: Option<u32>,
}

/// Residual current device. `parent == None` means it sits at the head of its board: right after the meter
/// for the main board, right after the feed for a sub-board.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Differential {
    pub id: Id,
    pub sensitivity_ma: u32,
    pub kind: DifferentialType,
    pub rating_a: u32,
    pub parent: Option<Id>,
    /// The board it sits in. Before format 7 there was only one board (`file::upgrade`).
    #[serde(default)]
    pub board: Id,
    /// Free name ("RDC"), written by it on the diagram and in the list of circuits; `MAX_DIFFERENTIAL_NAME`
    /// characters at most, one line. Empty by default, and then not written (format 20).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// Longest name of a differential.
pub const MAX_DIFFERENTIAL_NAME: usize = 40;

/// A name a differential may carry: never a lone capital letter, which would read as the letter of a circuit
/// (3.1.2.1 a; advice of the RGIE expert, 13 December 2026).
pub fn differential_name_ok(name: &str) -> bool {
    let mut chars = name.chars();
    !matches!((chars.next(), chars.next()), (Some(c), None) if c.is_uppercase())
}

/// A distribution board (docs/adr/0010-tableaux.md). The main board comes right after the meter; a sub-board
/// is fed by a circuit of another board, its feed, which then carries no point.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub id: Id,
    /// Free name, written on the diagram and on the plan. Empty for the main board means its default name.
    #[serde(default)]
    pub name: String,
    /// The circuit of another board that feeds this one; `None` for the main board.
    #[serde(default)]
    pub feed: Option<Id>,
    /// Modules on one row of its rail: one of `ROW_WIDTHS`.
    #[serde(default = "default_row_modules")]
    pub row_modules: u32,
}

/// Rows of household enclosures, in modules of 17.5 mm; the first one is what a board has until the user chooses.
pub const ROW_WIDTHS: [u32; 3] = [13, 18, 24];

fn default_row_modules() -> u32 {
    ROW_WIDTHS[0]
}

/// Longest board name.
pub const MAX_BOARD_NAME: usize = 40;

/// What comes in: the cable from the meter to the main board, and what the distribution system operator put
/// there. Only the cable is asked by the RGIE (3.1.2.2 a); the meter and its breaker are outside Livre 1 (1.2.2).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    /// Cable from the meter to the main board: one of `catalog::CABLES`.
    pub cable: String,
    /// Cross-section in tenths of mm².
    pub section_x10: u32,
    /// Key of `catalog::LAYINGS`.
    pub laying: String,
    /// The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_conduit: bool,
    /// Rating of the operator's breaker at the meter, written next to it when known (figure 3.1: "In=32A").
    #[serde(default)]
    pub meter_a: Option<u32>,
    /// Conductors of the cable from the meter, as written ("4X10"); `None` follows the network.
    #[serde(default)]
    pub conductors: Option<u8>,
    /// Fire class of the cable from the meter, written after it (figure 3.1: "XVB 4X10 Cca"): one of
    /// `catalog::FIRE_CLASSES`, `None` when not stated.
    #[serde(default)]
    pub fire_class: Option<String>,
    /// The operator's cable from the street to the meter, when stated.
    #[serde(default)]
    pub street: Option<StreetCable>,
    /// Breaking capacity of the operator's breaker at the meter, in tenths of kA (one of
    /// `command::METER_BREAKING_KA_X10`), when stated. Its poles follow the network.
    #[serde(default)]
    pub meter_breaking_ka_x10: Option<u32>,
    /// Resistance of the earth electrode in tenths of an ohm, as declared by the installer (the approved body
    /// measures it again, 6.4.5.2), written by the earth when stated. No rule reads it yet.
    #[serde(default)]
    pub earth_ohm_x10: Option<u32>,
    /// The earth electrode is shared by several dwellings of a building (5.4.2.1 c, format 25). Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub common_earth: bool,
    /// Where the common disconnector of that shared earth stands, as typed (5.4.2.1 c.2 7°): empty when not stated,
    /// at most `MAX_NOTE_CHARS` characters, always empty without `common_earth`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub common_earth_switch: String,
}

impl Supply {
    /// The operator's part (street cable, breaker, meter) is framed on the diagram once one of its details beyond
    /// the rating is stated; otherwise the meter is drawn alone, as before format 15.
    pub fn operator_drawn(&self) -> bool {
        self.street.is_some() || self.meter_breaking_ka_x10.is_some()
    }
}

/// The distribution system operator's cable from the street to the meter (outside Livre 1, 1.2.2).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreetCable {
    /// One of `catalog::CABLES`.
    pub cable: String,
    /// Cross-section in tenths of mm².
    pub section_x10: u32,
    /// Conductors as written; `None` follows the network.
    #[serde(default)]
    pub conductors: Option<u8>,
    /// Key of `catalog::LAYINGS`.
    pub laying: String,
    /// The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_conduit: bool,
}

impl Default for Supply {
    fn default() -> Self {
        Supply {
            cable: default_cable(),
            section_x10: 100,
            laying: default_laying(),
            in_conduit: false,
            meter_a: None,
            conductors: None,
            fire_class: None,
            street: None,
            meter_breaking_ka_x10: None,
            earth_ohm_x10: None,
            common_earth: false,
            common_earth_switch: String::new(),
        }
    }
}

fn yes() -> bool {
    true
}

fn is_false(b: &bool) -> bool {
    !b
}

fn one() -> u8 {
    1
}

fn default_cable() -> String {
    String::from("XVB")
}

fn default_laying() -> String {
    String::from("embedded")
}

/// One element of a branch (`Branch::items`): a socket, a light, an appliance, or a control (switch, detector…)
/// drawn on the branch before the lights and appliances it switches. It exists once; both views draw it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub id: Id,
    /// Key of `catalog::KINDS`.
    pub kind: String,
    /// Identical items sharing the same label (for a socket: identical boxes). Always 1 for a control.
    pub quantity: u32,
    /// Draw the identical items side by side instead of one symbol with "x3".
    #[serde(default)]
    pub side_by_side: bool,
    /// Socket outlets in the same box (1 to 4). Only meaningful for sockets.
    #[serde(default = "one")]
    pub per_box: u8,
    /// Intermediate switches of a `control_two_way` (0 to 4): E7, E9 x n, E7. 0 for anything else.
    #[serde(default)]
    pub intermediates: u8,
    /// Lights on the first output of a `control_double` (1 to 8); the others are on its second output. 1 for
    /// anything else.
    #[serde(default = "one")]
    pub split: u8,
    // Socket options. They only mean something on a socket; every other point keeps the defaults.
    /// Earth contact drawn (F4). A socket drawn without it is reported (5.3.5.2 b).
    #[serde(default = "yes")]
    pub earth: bool,
    /// Child protection (F5).
    #[serde(default = "yes")]
    pub child_safe: bool,
    /// Semi-watertight, watertight or hermetic (F3, letter "h").
    #[serde(default)]
    pub waterproof: bool,
    /// Built-in two-pole switch (F7).
    #[serde(default)]
    pub switched: bool,
    /// Switched by the controls right before it on its branch (an outside socket behind a two-pole switch): it then
    /// belongs to their group (`Branch::groups`) and they carry its label. Off by default, so a socket after a switch
    /// stays unswitched as before format 19. Not part of its drawing (`socket_flags`); not written while off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub controlled: bool,
    /// Voltage in, voltage out (in volts) and rated power of a `transformer` (H1: "Uprim/Usec, Pn"), written under
    /// its symbol; 0 for anything else, and then not written in the file (format 18).
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub volts_in: u16,
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub volts_out: u16,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub power_w: u32,
    /// A short free note, one line of text (`MAX_NOTE_CHARS` at most, no control character, no space at either end):
    /// "lave-linge" written on a socket. Shown beside the symbol on the diagram, on the plan, in the list of circuits
    /// and on paper; never read as anything but text. Empty by default, and then not written (format 18).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Colour and strength of a light, for the 3D visit only (format 32, `docs/adr/0053-vue-3d.md`): never printed,
    /// never read by a rule. Absent, what its kind usually gives; always absent on anything but a light.
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<LampTint>,
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<LampStrength>,
}

/// The colour of a white light: about 2 700 K, 4 000 K or 6 500 K.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LampTint {
    Warm,
    Neutral,
    Cold,
}

/// How much a light gives, compared with what its kind usually does.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LampStrength {
    Weak,
    Strong,
}

fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// Longest note, in characters.
pub const MAX_NOTE_CHARS: usize = 40;
/// Highest voltage written on a transformer, and its highest power: bounds of common sense, not rules.
pub const MAX_VOLTS: u16 = 1_000;
pub const MAX_POWER_W: u32 = 20_000;
/// What a transformer starts with: 230/12 V, 60 W (an LED strip).
pub const DEFAULT_VOLTS_IN: u16 = 230;
pub const DEFAULT_VOLTS_OUT: u16 = 12;
pub const DEFAULT_POWER_W: u32 = 60;

/// The values of a transformer as a command sets them and as a file must hold them.
pub fn transformer_ok(volts_in: u16, volts_out: u16, power_w: u32) -> bool {
    (1..=MAX_VOLTS).contains(&volts_in)
        && (1..=MAX_VOLTS).contains(&volts_out)
        && (1..=MAX_POWER_W).contains(&power_w)
}

impl Point {
    pub fn new(id: Id, kind: &str) -> Self {
        let (volts_in, volts_out, power_w) = if kind == "transformer" {
            (DEFAULT_VOLTS_IN, DEFAULT_VOLTS_OUT, DEFAULT_POWER_W)
        } else {
            (0, 0, 0)
        };
        Point {
            id,
            kind: kind.to_string(),
            quantity: 1,
            side_by_side: false,
            per_box: 1,
            intermediates: 0,
            split: 1,
            earth: true,
            child_safe: true,
            waterproof: false,
            switched: false,
            controlled: false,
            volts_in,
            volts_out,
            power_w,
            note: String::new(),
            tint: None,
            strength: None,
        }
    }

    pub fn is_transformer(&self) -> bool {
        self.kind == "transformer"
    }

    /// What is written under the symbol of a transformer: "230/12 V · 60 W". Not a translatable sentence.
    pub fn transformer_text(&self) -> Option<String> {
        self.is_transformer().then(|| {
            format!(
                "{}/{} V · {} W",
                self.volts_in, self.volts_out, self.power_w
            )
        })
    }

    /// The socket options that are on, as letters in a fixed order: `e` earth, `c` child protection,
    /// `w` waterproof, `s` switch. A new socket is "ec". Names the drawing of the socket (`symbols::name`).
    pub fn socket_flags(&self) -> String {
        [
            (self.earth, 'e'),
            (self.child_safe, 'c'),
            (self.waterproof, 'w'),
            (self.switched, 's'),
        ]
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, l)| *l)
        .collect()
    }

    /// Identical sockets drawn side by side stand on one base: one symbol to place on the plan.
    pub fn grouped(&self) -> bool {
        self.side_by_side
            && self.quantity > 1
            && crate::catalog::kind(&self.kind).is_some_and(|k| k.socket)
    }

    /// Outlets of one symbol of this point on the plan: those of a box, or of the whole group.
    pub fn plan_outlets(&self) -> u8 {
        if self.grouped() {
            self.per_box.saturating_mul(self.quantity.min(8) as u8)
        } else {
            self.per_box
        }
    }

    /// True while the socket options are those of a new point.
    pub fn default_socket_options(&self) -> bool {
        self.earth && self.child_safe && !self.waterproof && !self.switched
    }

    /// A switch, a dimmer, a motion detector…: it switches the lights and appliances after it on its branch (`Branch::groups`).
    pub fn is_control(&self) -> bool {
        catalog::kind(&self.kind).is_some_and(|k| k.switch)
    }

    pub fn is_light(&self) -> bool {
        catalog::kind(&self.kind).is_some_and(|k| k.light)
    }
}

/// What an element is on its branch, from its kind and its place (`Branch::roles`); never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Role {
    /// A switch or another control: no number of its own, it carries the labels of what it switches
    /// (3.1.2.1 a).
    Control,
    /// An appliance right after a socket of its branch: plugged into it. No number of its own, not counted as a
    /// point; it carries the label of its socket.
    Plugged { socket: Id },
    /// Everything else: a numbered point.
    Load,
    /// Anything after a transformer on its branch (a LED strip, a bell, a TV socket…): numbered, drawn and placed
    /// like a point, but not counted by the rules, which count the transformer for one point. A socket there stays a
    /// socket; nothing there is "plugged into" a socket. Controls keep their role.
    Behind,
}

impl Role {
    /// Whether the element takes a number (3.1.2.1 a).
    pub fn numbered(self) -> bool {
        matches!(self, Role::Load | Role::Behind)
    }
}

/// What a control switches on a branch: a run of controls in series, then the run of lights and appliances right
/// after them (`Branch::switchable`). A socket, an appliance plugged into a socket, a passive element or another
/// control ends it. A double switch (E6) puts its first `split` of them on its first output, the others on its second.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Group {
    pub controls: Vec<Id>,
    pub out1: Vec<Id>,
    pub out2: Vec<Id>,
}

impl Group {
    /// What the controls of the group switch, output 1 then output 2.
    pub fn served(&self) -> impl Iterator<Item = &Id> {
        self.out1.iter().chain(self.out2.iter())
    }
}

/// Where a group stands on its branch: its controls are `start..controls_end`, what they switch
/// `controls_end..end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub controls_end: usize,
    pub end: usize,
}

/// Most elements on one branch.
pub const MAX_ITEMS: usize = 8;

/// A line leaving the wire of its circuit, with its elements one after the other, as they are wired: a switch then
/// the light it switches, a socket then the appliance plugged into it (figure 3.1). Never empty.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Branch {
    pub id: Id,
    pub items: Vec<Point>,
    /// The cable of this branch when it is not the circuit's.
    #[serde(default)]
    pub segment: Option<Segment>,
    /// Board device this branch goes through: key of `catalog::DEVICES`, drawn between the circuit and the branch.
    #[serde(default)]
    pub device: Option<String>,
    /// Push-buttons of its teleswitch (`device` is "teleswitch"), 1 to `MAX_BUTTONS`, drawn in parallel by it and
    /// placed one by one on the plan (`Placed::Button`); 0 without a teleswitch (format 17,
    /// `docs/adr/0025-telerupteur-et-boutons-poussoirs.md`).
    #[serde(default)]
    pub buttons: u8,
}

/// Most push-buttons on one teleswitch.
pub const MAX_BUTTONS: u8 = 10;
/// Push-buttons of a teleswitch just put on a branch: a corridor with two entrances.
pub const DEFAULT_BUTTONS: u8 = 2;
/// Push-buttons of a timer just put on a branch: a toilet, one button (format 19).
pub const DEFAULT_TIMER_BUTTONS: u8 = 1;

impl Branch {
    pub fn new(id: Id, items: Vec<Point>) -> Self {
        Branch {
            id,
            items,
            segment: None,
            device: None,
            buttons: 0,
        }
    }

    /// Whether its board device is a teleswitch, which always has push-buttons.
    pub fn has_teleswitch(&self) -> bool {
        self.device.as_deref() == Some("teleswitch")
    }

    /// Whether its board device is a timer, which may have push-buttons (format 19; none before, still allowed).
    pub fn has_timer(&self) -> bool {
        self.device.as_deref() == Some("timer")
    }

    /// Whether its board device can carry push-buttons (`buttons`): a teleswitch or a timer.
    pub fn has_buttons(&self) -> bool {
        self.has_teleswitch() || self.has_timer()
    }

    /// The push-buttons its board device accepts: 1 to `MAX_BUTTONS` on a teleswitch, 0 to `MAX_BUTTONS` on a
    /// timer (a format 18 timer has none), none on anything else.
    pub fn buttons_ok(&self, buttons: u8) -> bool {
        if self.has_teleswitch() {
            (1..=MAX_BUTTONS).contains(&buttons)
        } else if self.has_timer() {
            buttons <= MAX_BUTTONS
        } else {
            buttons == 0
        }
    }

    /// What its board device (a teleswitch, a timer) drives: everything on it that a switch could switch, in order.
    pub fn driven(&self) -> Vec<Id> {
        let roles = self.roles();
        (0..self.items.len())
            .filter(|&i| self.switchable(roles[i], i))
            .map(|i| self.items[i].id)
            .collect()
    }

    /// The role of each element, in order.
    pub fn roles(&self) -> Vec<Role> {
        let mut out: Vec<Role> = Vec::with_capacity(self.items.len());
        let mut behind = false;
        for (i, p) in self.items.iter().enumerate() {
            let k = catalog::kind(&p.kind);
            let role = if k.is_some_and(|k| k.switch) {
                Role::Control
            } else if behind {
                Role::Behind
            } else if i > 0
                && k.is_some_and(|k| !k.socket && !k.light && !k.passive)
                && out[i - 1] == Role::Load
                && self.items[i - 1].kind == "socket"
            {
                Role::Plugged {
                    socket: self.items[i - 1].id,
                }
            } else {
                Role::Load
            };
            out.push(role);
            behind |= p.is_transformer();
        }
        out
    }

    /// Whether the element at `i` is switched by the controls before it, given the roles of the branch: a light, or
    /// a fixed appliance "like a light" (a hood after its switch), never a socket, an appliance plugged into a socket,
    /// a passive element, a control or a source of energy (panels, inverter: their isolation is 5.3.3.1 a.2, advice of
    /// the RGIE expert, 20 November 2026).
    /// Something on the branch that a control (or a teleswitch, a timer) could switch.
    pub fn has_switchable(&self) -> bool {
        let roles = self.roles();
        (0..self.items.len()).any(|i| self.switchable(roles[i], i))
    }

    fn switchable(&self, role: Role, i: usize) -> bool {
        role.numbered()
            && catalog::kind(&self.items[i].kind)
                .is_some_and(|k| k.light || !(k.socket || k.passive || k.switch || k.source))
    }

    /// Whether the element at `i` joins the group of the controls before it: what `switchable` says, and a socket
    /// marked `controlled` (format 19). A board device (teleswitch, timer) still drives only what is `switchable`.
    fn controllable(&self, role: Role, i: usize) -> bool {
        self.switchable(role, i)
            || role == Role::Load
                && self.items[i].controlled
                && catalog::kind(&self.items[i].kind).is_some_and(|k| k.socket)
    }

    /// Where each group stands on the branch, in order. A control followed by nothing it can switch makes a group
    /// that switches nothing.
    pub fn spans(&self) -> Vec<Span> {
        let roles = self.roles();
        let n = self.items.len();
        let mut out = Vec::new();
        let mut i = 0;
        while i < n {
            if roles[i] != Role::Control {
                i += 1;
                continue;
            }
            let start = i;
            while i < n && roles[i] == Role::Control {
                i += 1;
            }
            let controls_end = i;
            while i < n && self.controllable(roles[i], i) {
                i += 1;
            }
            out.push(Span {
                start,
                controls_end,
                end: i,
            });
        }
        out
    }

    /// The groups switched together, in order (`spans`).
    pub fn groups(&self) -> Vec<Group> {
        self.spans()
            .into_iter()
            .map(|sp| {
                let controls = &self.items[sp.start..sp.controls_end];
                let mut served: Vec<Id> = self.items[sp.controls_end..sp.end]
                    .iter()
                    .map(|p| p.id)
                    .collect();
                let split = controls
                    .iter()
                    .find(|p| p.kind == "control_double")
                    .map(|p| p.split.max(1) as usize);
                let out2 = match split {
                    Some(k) if k < served.len() => served.split_off(k),
                    _ => vec![],
                };
                Group {
                    controls: controls.iter().map(|p| p.id).collect(),
                    out1: served,
                    out2,
                }
            })
            .collect()
    }

    /// The group whose controls or switched elements include `point`.
    pub fn group_of(&self, point: Id) -> Option<Group> {
        self.groups()
            .into_iter()
            .find(|g| g.controls.contains(&point) || g.served().any(|l| *l == point))
    }

    /// The span of the group led by the control `point`: its controls in series and what they switch.
    pub fn span_of_control(&self, point: Id) -> Option<Span> {
        let i = self.items.iter().position(|p| p.id == point)?;
        self.spans()
            .into_iter()
            .find(|sp| (sp.start..sp.controls_end).contains(&i))
    }

    /// What a switch put at position `at` would switch (the elements of this branch, in order), without changing it:
    /// shown while a switch is about to be added or dropped there. `at` beyond the end counts as the end.
    pub fn would_control(&self, at: usize) -> Vec<Id> {
        // Same answer as inserting a switch and asking `group_of`, without copying the branch: before `at` nothing
        // changes; the element at `at` follows a switch, so it is no longer plugged into a socket; those after keep
        // their role.
        let roles = self.roles();
        let n = self.items.len();
        let mut j = at.min(n);
        while j < n && roles[j] == Role::Control {
            j += 1;
        }
        let mut out = Vec::new();
        while j < n {
            let role = if j == at && matches!(roles[j], Role::Plugged { .. }) {
                Role::Load
            } else {
                roles[j]
            };
            if !self.controllable(role, j) {
                break;
            }
            out.push(self.items[j].id);
            j += 1;
        }
        out
    }

    /// The elements that take a number, in order: their rank is their number (3.1.2.1 a).
    pub fn loads(&self) -> impl Iterator<Item = &Point> {
        self.items
            .iter()
            .zip(self.roles())
            .filter(|(_, r)| r.numbered())
            .map(|(p, _)| p)
    }

    /// The numbered elements that the rules count as points: `loads` without what stands behind a transformer.
    pub fn counted(&self) -> impl Iterator<Item = &Point> {
        self.items
            .iter()
            .zip(self.roles())
            .filter(|(_, r)| *r == Role::Load)
            .map(|(p, _)| p)
    }
}

/// A circuit: one breaker, one cable, its branches. A circuit that feeds a sub-board (`Board::feed`) has none.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Circuit {
    pub id: Id,
    pub name: String,
    /// What it hangs on: a differential, or a sub-board when it sits right on the sub-board's feed (a sub-board
    /// is covered by the differentials upstream, 4.2.4.3 b). Never the main board: nothing comes before the
    /// head differential there.
    pub differential: Id,
    pub breaker_a: u32,
    /// Conductor cross-section in tenths of mm² (15 = 1.5 mm²), to avoid floats in the model.
    pub section_x10: u32,
    pub three_phase: bool,
    /// Cable type: one of `catalog::CABLES`.
    #[serde(default = "default_cable")]
    pub cable: String,
    /// How the cable is laid: key of `catalog::LAYINGS` (symbols of family C).
    #[serde(default = "default_laying")]
    pub laying: String,
    /// The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_conduit: bool,
    #[serde(default)]
    pub curve: Curve,
    /// Breaking capacity in tenths of kA (30 = 3 kA, the minimum in a dwelling, 5.3.5.5 e).
    #[serde(default = "default_breaking")]
    pub breaking_ka_x10: u32,
    /// The breaker also has a residual current function (RCBO).
    #[serde(default)]
    pub rcd: Option<Rcd>,
    /// Conductors of the cable, protective conductor included (C12); `None` follows the network.
    #[serde(default)]
    pub conductors: Option<u8>,
    /// The cable has a protective conductor (5.4.3.6: always, in a dwelling, except towards switches).
    #[serde(default = "yes")]
    pub protective: bool,
    /// Reaction to fire class (table 4.6): one of `catalog::FIRE_CLASSES`; `None` when not stated.
    #[serde(default)]
    pub fire_class: Option<String>,
    /// What the conduit is made of ("ICTA"), written before the cable: a key of `catalog::CONDUITS`. Only with a
    /// cable in a conduit (`in_conduit`); `None` when not stated, and then not written (format 20).
    #[cfg_attr(test, ts(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conduit: Option<String>,
    /// Typed by hand, for the list of materials; not printed on the diagram.
    #[serde(default)]
    pub length_m: Option<u32>,
    /// Part whose construction started before 1/10/1981: carries the mention "partie ancienne" on the diagram
    /// (3.1.2.1 a, format 22). Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub old_part: bool,
    /// The lines leaving its wire, in order (format 16; before, each point was a branch of its own).
    pub branches: Vec<Branch>,
}

fn default_breaking() -> u32 {
    30
}

impl Circuit {
    pub fn new(id: Id, differential: Id) -> Self {
        Circuit {
            id,
            name: String::new(),
            differential,
            breaker_a: 20,
            section_x10: 25,
            three_phase: false,
            cable: default_cable(),
            laying: default_laying(),
            in_conduit: false,
            curve: Curve::C,
            breaking_ka_x10: default_breaking(),
            rcd: None,
            conductors: None,
            protective: true,
            fire_class: None,
            conduit: None,
            length_m: None,
            old_part: false,
            branches: vec![],
        }
    }

    /// The smallest cross-section on the way to any point: the breaker protects the whole run (4.4.1.4).
    pub fn smallest_section(&self) -> u32 {
        self.branches
            .iter()
            .filter_map(|b| b.segment.as_ref())
            .map(|s| s.section_x10)
            .fold(self.section_x10, u32::min)
    }

    /// Every element of every branch, in drawing order.
    pub fn items(&self) -> impl Iterator<Item = &Point> {
        self.branches.iter().flat_map(|b| b.items.iter())
    }

    /// The elements that take a number (`Role::numbered`), in order: their rank is their number (3.1.2.1 a).
    pub fn loads(&self) -> impl Iterator<Item = &Point> {
        self.branches
            .iter()
            .flat_map(|b| b.loads().collect::<Vec<_>>())
    }

    /// The numbered elements that the rules count as points (`Branch::counted`).
    pub fn counted(&self) -> impl Iterator<Item = &Point> {
        self.branches
            .iter()
            .flat_map(|b| b.counted().collect::<Vec<_>>())
    }

    /// The elements of an appliance plugged into a socket (`Role::Plugged`), with their socket.
    pub fn plugged(&self) -> Vec<(&Point, Id)> {
        let mut out = Vec::new();
        for b in &self.branches {
            for (p, r) in b.items.iter().zip(b.roles()) {
                if let Role::Plugged { socket } = r {
                    out.push((p, socket));
                }
            }
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.branches.is_empty()
    }

    /// The branch holding `point`.
    pub fn branch_of(&self, point: Id) -> Option<&Branch> {
        self.branches
            .iter()
            .find(|b| b.items.iter().any(|p| p.id == point))
    }

    /// The residual current function of its own breaker, at 30 mA or less.
    pub fn own_30ma(&self) -> bool {
        self.rcd.is_some_and(|r| r.sensitivity_ma <= 30)
    }
}

/// Company logo printed in the title block (format 22): JPEG kept beside the document (`Engine.pictures`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Logo {
    pub picture: String,
    pub width_px: u32,
    pub height_px: u32,
}

/// What the title block of every sheet says (3.1.2.1 a). Dates come from the shell: the core has no clock.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    /// The address of the installation as one free line: what formats 4 to 10 wrote. `file::upgrade` shares it
    /// out between the fields below and empties it; it is never written again.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// The address of the installation, field by field (format 11).
    #[serde(default)]
    pub street: String,
    /// House number, box included ("12 bte 3").
    #[serde(default)]
    pub house: String,
    #[serde(default)]
    pub postcode: String,
    #[serde(default)]
    pub city: String,
    /// Optional: an installation under the RGIE is in Belgium.
    #[serde(default)]
    pub country: String,
    pub client: String,
    /// Where the client lives, when it is not where the installation is. Optional: no rule asks for it.
    #[serde(default)]
    pub client_street: String,
    #[serde(default)]
    pub client_house: String,
    #[serde(default)]
    pub client_postcode: String,
    #[serde(default)]
    pub client_city: String,
    #[serde(default)]
    pub client_country: String,
    pub responsible: String,
    pub quality: String,
    pub vat: String,
    /// The address of the person responsible for the work, taken from the profile. Optional as well.
    #[serde(default)]
    pub responsible_street: String,
    #[serde(default)]
    pub responsible_house: String,
    #[serde(default)]
    pub responsible_postcode: String,
    #[serde(default)]
    pub responsible_city: String,
    #[serde(default)]
    pub responsible_country: String,
    pub organism: String,
    pub number: String,
    pub version: String,
    pub date: String,
    /// Print on A3 instead of A4.
    pub a3: bool,
    /// Sensitivities written in milliamperes ("Δ300mA") instead of amperes ("Δ0,3A"), on the diagram and the
    /// sheets (format 21). Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub milliamps: bool,
    /// Company logo printed in the title block (format 22). JPEG kept beside the document.
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Logo>,
    /// The front of the boards, asked for apart from the labels before 28 December 2026: read from older files, never
    /// set again. Read by `board_sheets`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dossier_boards: bool,
    /// Print the front of each board as labels at their true size (format 22). Read by `board_sheets`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dossier_labels: bool,
    /// Print the position plan of each level on two sheets, lighting and the rest (format 24,
    /// `plan::on_sheets`). Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dossier_split_lights: bool,
    /// End the dossier with pictures of the 3D view, by day and by night (format 33, `album`,
    /// `docs/adr/0054-images-3d-dans-le-dossier.md`). Only this choice is kept, never a picture. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dossier_pictures: bool,
    /// Size of the symbols on the position plan, on the screen and on paper (format 23). Written only when not
    /// the usual one.
    #[serde(default, skip_serializing_if = "SymbolSize::is_normal")]
    pub symbol_size: SymbolSize,
}

/// Size of the symbols on the position plan: three steps, chosen for the whole project (one dossier, one legend).
/// Symbols are not to scale; a small dwelling or a crowded level reads better with another step.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolSize {
    Small,
    #[default]
    Normal,
    Large,
}

impl SymbolSize {
    pub fn is_normal(&self) -> bool {
        *self == SymbolSize::Normal
    }

    /// Side of a symbol's box on the printed sheet, in millimetres of paper: the screen shows the plan as it
    /// will be printed, so this also fixes its size on the screen (format 24,
    /// `docs/adr/0040-plan-a-l-echelle-du-papier.md`). The usual size is 5 mm since 14 December 2026 (it was 7):
    /// a saved project takes the new steps as it opens, nothing in its file changes.
    pub fn paper_mm(self) -> f32 {
        match self {
            SymbolSize::Small => 3.0,
            SymbolSize::Normal => 5.0,
            SymbolSize::Large => 7.0,
        }
    }

    /// Side of a symbol's box on the plan, in centimetres, by which the distances to a wall are counted
    /// (`plan::mount`) and the drawing framed (`plan::bounds_with`); the symbol is drawn at `paper_mm`.
    pub fn cm(self) -> i32 {
        match self {
            SymbolSize::Small => 45,
            SymbolSize::Normal => 60,
            SymbolSize::Large => 80,
        }
    }
}

pub const META_FIELDS: [&str; 23] = [
    "street",
    "house",
    "postcode",
    "city",
    "country",
    "client",
    "client_street",
    "client_house",
    "client_postcode",
    "client_city",
    "client_country",
    "responsible",
    "quality",
    "vat",
    "responsible_street",
    "responsible_house",
    "responsible_postcode",
    "responsible_city",
    "responsible_country",
    "organism",
    "number",
    "version",
    "date",
];

/// The parts of the address of the installation, among `META_FIELDS`.
pub const ADDRESS_FIELDS: [&str; 5] = ["street", "house", "postcode", "city", "country"];
/// The parts of the address of the client.
pub const CLIENT_ADDRESS_FIELDS: [&str; 5] = [
    "client_street",
    "client_house",
    "client_postcode",
    "client_city",
    "client_country",
];

/// An address on one line: "Rue de l'Exemple 12, 4000 Liège", then the country if it is given.
pub fn one_line(street: &str, house: &str, postcode: &str, city: &str, country: &str) -> String {
    join(
        &[
            join(&[street, house], " ").as_str(),
            join(&[postcode, city], " ").as_str(),
            country,
        ],
        ", ",
    )
}

impl Meta {
    /// Whether the dossier prints the front of the boards as labels to cut out: either of the two former choices.
    pub fn board_sheets(&self) -> bool {
        self.dossier_boards || self.dossier_labels
    }

    /// First line of the address as written on an envelope: "Rue de l'Exemple 12".
    pub fn street_line(&self) -> String {
        join(&[self.street.as_str(), self.house.as_str()], " ")
    }

    /// Second line: "4000 Liège", then the country if it is given.
    pub fn city_line(&self) -> String {
        join(
            &[
                join(&[self.postcode.as_str(), self.city.as_str()], " ").as_str(),
                self.country.as_str(),
            ],
            ", ",
        )
    }

    /// The whole address on one line, to name a project (file name, PDF title, recent projects). Computed,
    /// never stored.
    pub fn address_line(&self) -> String {
        join(
            &[self.street_line().as_str(), self.city_line().as_str()],
            ", ",
        )
    }

    /// The address of the client on one line; empty when it is where the installation is.
    pub fn client_address_line(&self) -> String {
        let line = one_line(
            &self.client_street,
            &self.client_house,
            &self.client_postcode,
            &self.client_city,
            &self.client_country,
        );
        if line == self.address_line() {
            String::new()
        } else {
            line
        }
    }

    /// The address of the person responsible for the work on one line.
    pub fn responsible_address_line(&self) -> String {
        one_line(
            &self.responsible_street,
            &self.responsible_house,
            &self.responsible_postcode,
            &self.responsible_city,
            &self.responsible_country,
        )
    }

    /// Shares out an address written on one line (formats 4 to 10). When it reads as "street number, postcode
    /// locality[, country]" with a Belgian postcode (four digits), each part goes to its field; otherwise the
    /// whole text goes to `street`, for the user to share out. No word is ever dropped.
    pub fn split_address(&mut self, line: &str) {
        // Words, with each comma as a word of its own.
        let spaced = line.replace(',', " , ");
        let words: Vec<&str> = spaced.split_whitespace().collect();
        let is_postcode = |w: &str| w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit());
        let has_word = |ws: &[&str]| ws.iter().any(|w| *w != ",");
        // The last four-digit word with a street before it and a locality after it.
        let Some(at) = (0..words.len())
            .rev()
            .find(|&i| is_postcode(words[i]) && has_word(&words[..i]) && has_word(&words[i + 1..]))
        else {
            self.street = line.split_whitespace().collect::<Vec<_>>().join(" ");
            return;
        };
        let left: Vec<&str> = words[..at].iter().copied().filter(|w| *w != ",").collect();
        // The number is the last word of the street part when it begins with a digit; "12 bte 3" is one number.
        // "Rue du 11 Novembre" has none.
        let digit = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
        let boxed = |w: &str| {
            ["bte", "bte.", "boîte", "boite", "bus", "box", "b"]
                .contains(&w.to_lowercase().as_str())
        };
        let mut start = left.len();
        if left.len() > 1 && digit(left[left.len() - 1]) {
            start = left.len() - 1;
            if start >= 3 && boxed(left[start - 1]) && digit(left[start - 2]) {
                start -= 2;
            }
        }
        self.street = left[..start].join(" ");
        self.house = left[start..].join(" ");
        self.postcode = words[at].to_string();
        // The locality runs to the next comma; what follows is the country.
        let right: Vec<&str> = words[at + 1..]
            .iter()
            .copied()
            .skip_while(|w| *w == ",")
            .collect();
        let end = right.iter().position(|w| *w == ",").unwrap_or(right.len());
        self.city = right[..end].join(" ");
        self.country = right[end..]
            .iter()
            .copied()
            .filter(|w| *w != ",")
            .collect::<Vec<_>>()
            .join(" ");
    }

    pub fn field_mut(&mut self, name: &str) -> Option<&mut String> {
        Some(match name {
            "street" => &mut self.street,
            "house" => &mut self.house,
            "postcode" => &mut self.postcode,
            "city" => &mut self.city,
            "country" => &mut self.country,
            "client_street" => &mut self.client_street,
            "client_house" => &mut self.client_house,
            "client_postcode" => &mut self.client_postcode,
            "client_city" => &mut self.client_city,
            "client_country" => &mut self.client_country,
            "responsible_street" => &mut self.responsible_street,
            "responsible_house" => &mut self.responsible_house,
            "responsible_postcode" => &mut self.responsible_postcode,
            "responsible_city" => &mut self.responsible_city,
            "responsible_country" => &mut self.responsible_country,
            "client" => &mut self.client,
            "responsible" => &mut self.responsible,
            "quality" => &mut self.quality,
            "vat" => &mut self.vat,
            "organism" => &mut self.organism,
            "number" => &mut self.number,
            "version" => &mut self.version,
            "date" => &mut self.date,
            _ => return None,
        })
    }
}

/// The parts that are not empty, joined by `sep`.
fn join(parts: &[&str], sep: &str) -> String {
    parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(sep)
}

/// The position plan measures in whole centimetres, from 0 to this bound (100 m) on both axes.
pub const PLAN_MAX_CM: i32 = 10_000;

/// What a wall is, which gives its thickness on the plan (format 14, `docs/adr/0019-murs-exterieurs-et-cloisons.md`).
/// Older files have no type: their walls are partitions.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallKind {
    /// An outside wall, 20 cm (30 cm before format 30).
    Exterior,
    /// An inside wall, 10 cm.
    #[default]
    Partition,
}

impl WallKind {
    /// Thickness as drawn, in centimetres. Only a landmark: nothing is checked against it.
    pub fn thickness_cm(self) -> i32 {
        match self {
            WallKind::Exterior => 20,
            WallKind::Partition => 10,
        }
    }
}

/// A wall of the position plan, drawn segment by segment. Its ends are on its axis.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    pub id: Id,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    #[serde(default)]
    pub kind: WallKind,
}

/// The name of a room, written on the plan where the user put it. Walls do not have to close around it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Room {
    pub id: Id,
    pub name: String,
    pub x: i32,
    pub y: i32,
}

/// What a symbol of the plan stands for. Nothing of the point is copied: the plan only says where it is.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Placed {
    /// A distribution board. Before format 7 it named no board: `file::upgrade` gives it the main one.
    Board {
        #[serde(default)]
        board: Id,
    },
    /// One of the identical items of a point.
    Point { point: Id },
    /// One of the intermediate switches (E9) of a two-way chain (`control_two_way`): its two two-way switches are
    /// `Point` (format 16; before, every switch of a light was `Control { point }` of that light).
    Intermediate { point: Id },
    /// One of the push-buttons (E13) of the teleswitch of a branch (format 17; before, a push-button was an element
    /// of the branch, `Point`).
    Button { branch: Id },
}

/// A symbol on the plan; `x`, `y` is its centre.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub id: Id,
    pub what: Placed,
    pub x: i32,
    pub y: i32,
    /// Degrees, clockwise, around its centre (0 to 359): a symbol against a wall turns its back to it.
    #[serde(default)]
    pub angle: u16,
    /// Where its label was moved to, from the centre of the symbol, in centimetres (format 24); absent, the
    /// label takes its usual place (`plan::label_place`). Never further than `plan::LABEL_REACH_CM`.
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<[i32; 2]>,
    /// Height above the finished floor, in centimetres, when it was set by hand (format 30); absent, the symbol is
    /// at the usual height of its kind (`plan::height`). Only for what hangs on a wall, for the 3D view.
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<i32>,
    /// The user said it is on purpose behind a wardrobe or a door (format 30, `reach.rs`): the plan stops marking it,
    /// until the symbol moves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden_ok: bool,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpeningKind {
    Door,
    DoubleDoor,
    SlidingDoor,
    Window,
    BayWindow,
    Garage,
}

/// An opening along a wall (door, double door, sliding door, window, bay window or garage door): a stretch of
/// its wall, so it follows the wall wherever it goes.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub id: Id,
    pub wall: Id,
    pub kind: OpeningKind,
    /// Distance from the start of the wall to the near edge of the opening, in centimetres.
    pub at: i32,
    pub width_cm: i32,
    /// Bit 0 (door, sliding door or bay window): hinged/sliding at the other edge ("inverser"); bit 1 (door,
    /// double door or garage door): opening on the other side of the wall ("retourner"). A window has neither.
    #[serde(default)]
    pub flip: u8,
}

/// The shape of a flight of stairs (format 12). Older files have straight stairs only.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StairShape {
    #[default]
    Straight,
    /// Two straight flights at a right angle, with a square landing between them.
    Quarter,
    /// Two straight flights at a right angle, turning on three winders instead of a landing (format 29).
    Winder,
    /// Steps around a post, in a circle of `width_cm` across.
    Spiral,
}

/// A flight of stairs; `x`, `y` is the centre of what it covers. At angle 0 the arrow (going up) leaves towards
/// the top of the plan.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stair {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    /// Width of a flight; the diameter of a spiral staircase.
    pub width_cm: i32,
    /// Length of the (first) flight; unused by a spiral staircase.
    pub length_cm: i32,
    /// Degrees, clockwise (0 to 359).
    #[serde(default)]
    pub angle: u16,
    #[serde(default)]
    pub shape: StairShape,
    /// Length of the second flight of a staircase that turns (quarter or winder), after the turn; 0 for the
    /// other shapes.
    #[serde(default)]
    pub length2_cm: i32,
    /// Turns the other way: a staircase that turns goes left instead of right, a spiral one counter-clockwise.
    #[serde(default)]
    pub mirror: bool,
}

/// A piece of furniture or a sanitary fitting, drawn on the plan to find one's way (format 12). Nothing of the
/// installation: an electrical appliance is a point, never a piece of furniture (`plan::FURNITURE`).
/// `x`, `y` is its centre; at angle 0 its back is towards the top of the plan.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Furniture {
    pub id: Id,
    /// A key of `plan::FURNITURE`.
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub depth_cm: i32,
    /// Degrees, clockwise (0 to 359).
    #[serde(default)]
    pub angle: u16,
    /// Height of its centre above the finished floor, in centimetres, when it was set by hand (format 31); absent, the
    /// usual one (`plan::furniture_height`). Only for a television, for the 3D view.
    #[cfg_attr(test, ts(optional = nullable))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<i32>,
}

/// A picture laid on the plan (format 20, `docs/adr/0031-images-et-zones-du-plan.md`): a photo of a detail, a
/// sketch. Unlike the background it is printed. The picture itself is kept beside the document, by its key; it is
/// a JPEG, the only kind the dossier writes.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanImage {
    pub id: Id,
    pub picture: String,
    /// Size of the picture, in pixels, as checked when it was imported.
    pub width_px: u32,
    pub height_px: u32,
    /// Its centre on the plan, in centimetres.
    pub x: i32,
    pub y: i32,
    /// Its width on the plan; its height follows the picture (`height_cm`).
    pub width_cm: i32,
    /// Degrees, clockwise (0 to 359).
    pub angle: u16,
    /// Drawn the other way round, left to right.
    pub mirror: bool,
}

impl PlanImage {
    pub fn height_cm(&self) -> i32 {
        ((self.width_cm as i64 * self.height_px as i64) / self.width_px.max(1) as i64).max(1) as i32
    }
}

/// A coloured zone of the plan (format 20): a rectangle filled with a light, half-transparent colour, to mark an
/// area (a volume of a bathroom, a terrace). Printed under the symbols.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub id: Id,
    /// Its centre, in centimetres.
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub depth_cm: i32,
    /// Degrees, clockwise (0 to 359).
    pub angle: u16,
    /// A key of `plan::ZONE_COLORS`.
    pub color: String,
}

/// A picture put under a level to trace over (format 13, `docs/adr/0018-fond-de-plan.md`). The picture itself is
/// kept beside the document (`picture::Pictures`), by `picture`, its key. Only shown on the screen, never printed.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Background {
    pub picture: String,
    /// Size of the picture, in pixels, as checked when it was imported.
    pub width_px: u32,
    pub height_px: u32,
    /// Where the centre of the picture is on the plan, in centimetres.
    pub x: f64,
    pub y: f64,
    /// Centimetres of the dwelling per pixel of the picture.
    pub scale: f64,
    /// Degrees, clockwise, from -180 to 180: a photo is rarely quite straight.
    pub angle: f64,
}

/// One level of the dwelling. The list goes from the bottom of the house to its top; a level never named is
/// shown as the ground floor.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Floor {
    pub id: Id,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub walls: Vec<Wall>,
    #[serde(default)]
    pub rooms: Vec<Room>,
    #[serde(default)]
    pub placements: Vec<Placement>,
    #[serde(default)]
    pub openings: Vec<Opening>,
    #[serde(default)]
    pub stairs: Vec<Stair>,
    #[serde(default)]
    pub furniture: Vec<Furniture>,
    #[cfg_attr(test, ts(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Background>,
    /// Pictures laid on the plan and printed (format 20); not written while there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<PlanImage>,
    /// Coloured zones (format 20); not written while there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<Zone>,
}

impl Floor {
    /// Every picture the level shows, with the size it was imported at: its background, then the pictures laid
    /// on it (format 20).
    pub fn pictures(&self) -> Vec<(&str, u32, u32)> {
        self.background
            .iter()
            .map(|b| (b.picture.as_str(), b.width_px, b.height_px))
            .chain(
                self.images
                    .iter()
                    .map(|i| (i.picture.as_str(), i.width_px, i.height_px)),
            )
            .collect()
    }

    pub fn new(id: Id) -> Self {
        Floor {
            id,
            name: String::new(),
            walls: vec![],
            rooms: vec![],
            placements: vec![],
            openings: vec![],
            stairs: vec![],
            furniture: vec![],
            background: None,
            images: vec![],
            zones: vec![],
        }
    }
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// File format version, bumped on every breaking change of this structure.
    pub format: u32,
    pub next_id: Id,
    #[serde(default)]
    pub meta: Meta,
    pub network: Network,
    #[serde(default)]
    pub supply: Supply,
    /// Surge arrester at the head of the board, wired to earth.
    #[serde(default)]
    pub surge: bool,
    /// The main board first, then the sub-boards. Never empty once the document is loaded (`file::upgrade`).
    #[serde(default)]
    pub boards: Vec<Board>,
    pub differentials: Vec<Differential>,
    pub circuits: Vec<Circuit>,
    /// The position plan, level by level. Never empty once the document is loaded (`file::upgrade`).
    #[serde(default)]
    pub floors: Vec<Floor>,
}

/// 33 (24 December 2026): pictures of the 3D view at the end of the dossier (`Meta::dossier_pictures`). A format 32
/// file opens as it was, without them.
/// 32 (24 December 2026): the colour and the strength of a light in the 3D visit (`Point::tint`, `Point::strength`).
/// A format 31 file opens as it was: every light as its kind usually is.
/// 31 (24 December 2026): the width of the rows of a board (`Board::row_modules`); a television and its unit among the
/// furniture, with a height of its own for the television (`Furniture::height_cm`). A format 30 file opens as it was:
/// rows of 13 modules, neither of these two.
/// 30 (23 December 2026): sockets drawn side by side are one symbol on the position plan (`Point::grouped`), and an
/// outside wall is 20 cm thick instead of 30. In a format 29 file, what hangs on an outside wall moves 5 cm to stay
/// against it, and side-by-side sockets already placed one by one go back to the "x4" writing, so none is lost.
/// A symbol on a wall may have a height of its own (`Placement::height_cm`) and be hidden on purpose
/// (`Placement::hidden_ok`); a format 29 file has neither.
/// 29 (15 December 2026): a staircase turning on winders (`StairShape::Winder`), and stairs of any size a
/// drawing needs: a flight from 10 cm, 20 cm wide, a spiral 50 cm across (`plan::stair_ok`). A format 28 file
/// opens as it was.
/// 28 (15 December 2026): three levels of differentials in a board (`MAX_DIFFERENTIAL_DEPTH`), such as a 10 mA under
/// a 30 mA under the 300 mA head. A format 27 file opens as it was: it has two levels at most.
/// 27 (15 December 2026): orientable cone motion detectors with a wide or narrow beam (`control_detector_wide`,
/// `control_detector_narrow`). A format 26 file opens as it was.
/// 26 (15 December 2026): double doors, sliding doors and bay windows (`OpeningKind::DoubleDoor`, `SlidingDoor`,
/// `BayWindow`). A format 25 file opens as it was; its existing doors and windows take the refined drawing.
/// 25 (15 December 2026): a shared earth electrode and where its disconnector stands (`Supply::common_earth`,
/// `Supply::common_earth_switch`). A format 24 file opens as it was, with an earth of its own.
/// 24 (13 December 2026): the symbols of the position plan keep one size on paper (`SymbolSize::paper_mm`), the
/// screen shows the plan as printed, a label may be moved by hand (`Placement::label`), and the dossier may print
/// lighting apart (`Meta::dossier_split_lights`). A format 23 file opens as it was.
/// 23 (13 December 2026): the size of the symbols on the position plan (`Meta::symbol_size`). A format 22 file
/// opens as it was, with the usual size; symbols hung on a wall keep their distance to it.
/// 22 (13 December 2026): mention "partie ancienne" on a circuit (`Circuit::old_part`, RGIE 3.1.2.1 a),
/// company logo in the title block (`Meta::logo`), DIN board front sheets and 1:1 rail labels in the dossier
/// (`Meta::dossier_boards`, `Meta::dossier_labels`), and extended cable catalogue (`catalog::CABLES`). A format
/// 21 file opens as it was.
/// 21 (13 December 2026): a cable in a conduit is a choice of its own (`in_conduit` on a circuit, a stretch, the
/// supply and the street cable), whatever its laying; the layings "conduit_embedded" and "conduit" are gone. A
/// format 20 file opens with them read as "embedded" and "surface" in a conduit (`migrate::to_21`). Sensitivities
/// may be written in milliamperes (`Meta::milliamps`).
/// 20 (13 December 2026): the name of a differential (`Differential::name`), the material of a cable's conduit
/// (`Circuit::conduit`), a waterproof light (`Point::waterproof` on a light), the bipolar dimmer
/// (`control_dimmer_bipolar`), the signal lamp (`signal_light`), and pictures and coloured zones laid on the plan
/// (`Floor::images`, `Floor::zones`). A format 19 file opens as it was (`migrate::to_20`).
/// 19 (30 November 2026): the 2 x 230 V network (`Network::Bi230`), residual current devices of 10 mA and 16 A, the
/// pull-cord switch (`control_pull`, E11), the hob (`hob`) and the whirlpool bath (`whirlpool`), push-buttons on a
/// timer (`Branch::buttons`, 0 allowed) and a socket switched by the controls before it (`Point::controlled`). A format
/// 18 file opens as it was (`migrate::to_19`); `docs/adr/0028-minuterie-et-prise-commandee.md`.
/// 18 (22 November 2026): the transformer (`transformer`, with `Point::volts_in`, `volts_out`, `power_w`; what stands
/// behind it is not counted, `Role::Behind`) and a free note on each element (`Point::note`). A format 17 file
/// opens as it was: no note, no transformer (`migrate::to_18`).
/// 17 (22 November 2026): the push-buttons of a teleswitch are a number on its branch (`Branch::buttons`), drawn in
/// parallel by it and placed one by one (`Placed::Button`); the push-button is no longer an element of a branch. A
/// format 16 file opens with each push-button element turned into buttons of the teleswitch of its branch
/// (`migrate::to_17`).
/// 16 (17 November 2026): a circuit is a list of branches (`Circuit::branches`), each a list of elements drawn one
/// after the other (`Branch::items`); a switch is an element of its own, before the lights it switches
/// (`Branch::groups`); the spot (`spot`); the cable and the board device of a branch (`Branch::segment`, `device`);
/// the intermediates of a two-way chain placed apart (`Placed::Intermediate`). A format 15 file opens with each point
/// on a branch of its own, its switch before it (`file::migrate`); a light switched with another one joins its
/// branch.
/// 15 (13 November 2026): the whole supply (`Supply::street`, `meter_breaking_ka_x10`, `conductors`, `fire_class`,
/// `earth_ohm_x10`). A format 14 file opens as it was: nothing of it stated, the meter drawn alone.
/// 14 (12 November 2026): outside walls and partitions (`Wall::kind`, 30 and 10 cm). A format 13 file opens with
/// partitions only.
/// 13 (12 November 2026): a picture under a level to trace over (`Floor::background`, and the pictures beside the
/// document in the file). A format 12 file opens as it was: no picture.
/// 12 (12 November 2026): quarter-turn and spiral stairs (`Stair::shape`, `length2_cm`, `mirror`) and furniture
/// on the plan (`Floor::furniture`). A format 11 file opens as it was: straight stairs, no furniture.
/// 11 (11 November 2026): the address of the installation in separate fields. A format 10 file opens with its
/// one-line address shared out between them (`file::upgrade`).
/// 10 (11 November 2026): doors, windows, garage doors and stairs on the plan (`Floor::openings`,
/// `Floor::stairs`) and the angle of a symbol (`Placement::angle`). A format 9 file opens as it was: no opening,
/// no stairs, every symbol upright.
/// 9 (11 November 2026): a light switched by the switch of another light (`Point::switched_with`) and the number
/// of intermediate switches of a two-way chain (`Point::intermediates`). A format 8 file opens as it was: every
/// light has its own switch, a chain has one intermediate.
/// 8 (11 November 2026): protection and cable details of a circuit (curve, breaking capacity, residual current
/// function, conductors, protective conductor, fire class, length) and a cable of its own for a point
/// (`Point::segment`). A format 7 file opens as it was: curve C, 3 kA, conductors after the network, with a
/// protective conductor, class not stated.
/// 7 (11 November 2026): boards and supply (`boards`, `Differential::board`, `supply`, `Placed::Board` names
/// its board). A format 6 file opens as it was: one main board holding everything, the default supply cable.
/// 6 (11 November 2026): the position plan (`floors`). A format 5 file opens as it was, with one empty
/// level: every point is still to place.
/// 5 (11 November 2026): socket options on a point. A format 4 file opens as it was: its sockets get the
/// default options (earth and child protection), which is how they were drawn.
pub const FORMAT_VERSION: u32 = 33;

/// A differential, or a sub-board's feed: what a circuit hangs on, and what a differential sits under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Upstream<'a> {
    Differential(&'a Differential),
    Board(&'a Board),
}

impl Document {
    /// Poles of a circuit's breaker, the same in every view: two on a single-phase circuit (a line and the neutral,
    /// or two phases), all the live conductors on a three-phase one. Written "2P", never "1P+N": in a household
    /// single-phase circuit both live conductors are protected (RGIE 4.4.4.2, p. 119).
    pub fn breaker_poles(&self, c: &Circuit) -> u8 {
        if c.three_phase {
            self.network.poles()
        } else {
            2
        }
    }

    /// A new document is never empty: the main board with a 300 mA head differential and a 30 mA one below
    /// it, and one level for the position plan.
    pub fn new() -> Self {
        let mut doc = Document {
            format: FORMAT_VERSION,
            next_id: 1,
            meta: Meta {
                version: String::from("1"),
                ..Meta::default()
            },
            network: Network::Tri400N,
            supply: Supply::default(),
            surge: false,
            boards: vec![],
            differentials: vec![],
            circuits: vec![],
            floors: vec![],
        };
        let main = doc.fresh_id();
        doc.boards.push(Board {
            id: main,
            name: String::new(),
            feed: None,
            row_modules: ROW_WIDTHS[0],
        });
        let head = doc.fresh_id();
        doc.differentials.push(Differential {
            id: head,
            sensitivity_ma: 300,
            kind: DifferentialType::A,
            rating_a: 40,
            parent: None,
            board: main,
            name: String::new(),
        });
        let child = doc.fresh_id();
        doc.differentials.push(Differential {
            id: child,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 40,
            parent: Some(head),
            board: main,
            name: String::new(),
        });
        let floor = doc.fresh_id();
        doc.floors.push(Floor::new(floor));
        doc
    }

    pub fn fresh_id(&mut self) -> Id {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Every picture the document references (level backgrounds, images laid on plans, and the title-block logo).
    pub fn pictures(&self) -> Vec<(&str, u32, u32)> {
        self.floors
            .iter()
            .flat_map(|f| f.pictures())
            .chain(
                self.meta
                    .logo
                    .as_ref()
                    .map(|l| (l.picture.as_str(), l.width_px, l.height_px)),
            )
            .collect()
    }

    /// The main board: the first one, fed by the meter.
    pub fn main_board(&self) -> Id {
        self.boards.first().map_or(0, |b| b.id)
    }

    pub fn board(&self, id: Id) -> Option<&Board> {
        self.boards.iter().find(|b| b.id == id)
    }

    /// The sub-board a circuit feeds, if any.
    pub fn fed_board(&self, circuit: Id) -> Option<&Board> {
        self.boards.iter().find(|b| b.feed == Some(circuit))
    }

    pub fn differential(&self, id: Id) -> Option<&Differential> {
        self.differentials.iter().find(|d| d.id == id)
    }

    /// Level of a differential in its board: 1 for a head, 2 under a head, 3 under that. Bounded so that a damaged
    /// document cannot loop (more than the differentials there are: a loop).
    pub fn differential_depth(&self, id: Id) -> usize {
        let mut depth = 0;
        let mut at = self.differential(id);
        while let Some(d) = at {
            depth += 1;
            if depth > self.differentials.len() {
                break;
            }
            at = d.parent.and_then(|p| self.differential(p));
        }
        depth
    }

    /// Whether the differential `id` hangs, at any level, under the differential `above` (never under itself).
    pub fn is_under(&self, id: Id, above: Id) -> bool {
        let mut at = self.differential(id).and_then(|d| d.parent);
        let mut steps = 0;
        while let Some(p) = at {
            if p == above {
                return true;
            }
            steps += 1;
            if steps > self.differentials.len() {
                break;
            }
            at = self.differential(p).and_then(|d| d.parent);
        }
        false
    }

    /// How many levels of differentials hang under `id`: 0 when none.
    pub fn levels_below(&self, id: Id) -> usize {
        let base = self.differential_depth(id);
        self.differentials
            .iter()
            .filter(|d| self.is_under(d.id, id))
            .map(|d| self.differential_depth(d.id).saturating_sub(base))
            .max()
            .unwrap_or(0)
    }

    pub fn circuit(&self, id: Id) -> Option<&Circuit> {
        self.circuits.iter().find(|c| c.id == id)
    }

    pub fn circuit_mut(&mut self, id: Id) -> Option<&mut Circuit> {
        self.circuits.iter_mut().find(|c| c.id == id)
    }

    pub fn point(&self, id: Id) -> Option<&Point> {
        self.circuits
            .iter()
            .flat_map(|c| c.items())
            .find(|p| p.id == id)
    }

    pub fn point_mut(&mut self, id: Id) -> Option<&mut Point> {
        self.circuits
            .iter_mut()
            .flat_map(|c| c.branches.iter_mut())
            .flat_map(|b| b.items.iter_mut())
            .find(|p| p.id == id)
    }

    pub fn branch(&self, id: Id) -> Option<&Branch> {
        self.circuits
            .iter()
            .flat_map(|c| c.branches.iter())
            .find(|b| b.id == id)
    }

    pub fn branch_mut(&mut self, id: Id) -> Option<&mut Branch> {
        self.circuits
            .iter_mut()
            .flat_map(|c| c.branches.iter_mut())
            .find(|b| b.id == id)
    }

    /// The circuit holding the branch `id`.
    pub fn circuit_of_branch(&self, id: Id) -> Option<&Circuit> {
        self.circuits
            .iter()
            .find(|c| c.branches.iter().any(|b| b.id == id))
    }

    /// The branch holding the point `id`.
    pub fn branch_of(&self, point: Id) -> Option<&Branch> {
        self.circuits.iter().find_map(|c| c.branch_of(point))
    }

    /// What a circuit hangs on: a differential, or a sub-board.
    pub fn holder(&self, id: Id) -> Option<Upstream<'_>> {
        self.differential(id)
            .map(Upstream::Differential)
            .or_else(|| {
                self.board(id)
                    .filter(|b| b.feed.is_some())
                    .map(Upstream::Board)
            })
    }

    /// The board a circuit sits in.
    pub fn board_of(&self, c: &Circuit) -> Option<Id> {
        match self.holder(c.differential)? {
            Upstream::Differential(d) => Some(d.board),
            Upstream::Board(b) => Some(b.id),
        }
    }

    /// The differentials a circuit goes through on its way back to the meter, the nearest first, across the
    /// boards that feed its own. The path is bounded so that a damaged document cannot loop.
    pub fn upstream(&self, c: &Circuit) -> Vec<&Differential> {
        let mut out = Vec::new();
        let mut at = Some(c.differential);
        let mut steps = 0;
        while let Some(id) = at {
            steps += 1;
            if steps > 64 {
                break;
            }
            at = match self.holder(id) {
                Some(Upstream::Differential(d)) => {
                    out.push(d);
                    match d.parent {
                        Some(p) => Some(p),
                        None => self
                            .board(d.board)
                            .and_then(|b| b.feed)
                            .and_then(|f| self.circuit(f))
                            .map(|f| f.differential),
                    }
                }
                Some(Upstream::Board(b)) => {
                    b.feed.and_then(|f| self.circuit(f)).map(|f| f.differential)
                }
                None => None,
            };
        }
        out
    }

    /// The feed of the board `board` sits in, and so on up to the main board: how many boards come before it.
    pub fn board_depth(&self, board: Id) -> usize {
        let mut depth = 0;
        let mut at = self.board(board);
        while let Some(b) = at {
            let Some(feed) = b.feed.and_then(|f| self.circuit(f)) else {
                break;
            };
            depth += 1;
            if depth > 64 {
                break;
            }
            at = self.board_of(feed).and_then(|id| self.board(id));
        }
        depth
    }

    /// Boards in drawing order: the main board, then each sub-board after the board that feeds it, in the order
    /// of its feed, depth first.
    pub fn ordered_boards(&self) -> Vec<&Board> {
        let mut out = Vec::with_capacity(self.boards.len());
        if let Some(main) = self.boards.first() {
            self.visit_board(main, &mut out);
        }
        out
    }

    fn visit_board<'a>(&'a self, board: &'a Board, out: &mut Vec<&'a Board>) {
        if out.iter().any(|b| b.id == board.id) || out.len() > self.boards.len() {
            return;
        }
        out.push(board);
        for c in self.board_circuits(board.id) {
            if let Some(sub) = self.fed_board(c.id) {
                self.visit_board(sub, out);
            }
        }
    }

    /// What carries circuits on one board, in drawing order: the board itself for those right on a sub-board's
    /// feed, then each head differential followed by those under it, depth first.
    pub fn board_holders(&self, board: Id) -> Vec<Id> {
        let mut out = vec![board];
        for head in self
            .differentials
            .iter()
            .filter(|d| d.parent.is_none() && d.board == board)
        {
            self.visit_differential(head.id, &mut out);
        }
        out
    }

    fn visit_differential(&self, id: Id, out: &mut Vec<Id>) {
        if out.contains(&id) {
            return;
        }
        out.push(id);
        for d in self.differentials.iter().filter(|d| d.parent == Some(id)) {
            self.visit_differential(d.id, out);
        }
    }

    /// The circuits of one board in drawing order: holder after holder (`board_holders`).
    pub fn board_circuits(&self, board: Id) -> Vec<&Circuit> {
        self.board_holders(board)
            .into_iter()
            .flat_map(|h| self.circuits.iter().filter(move |c| c.differential == h))
            .collect()
    }

    /// Circuits in drawing order, board after board (`ordered_boards`). Feeds of sub-boards included.
    pub fn ordered_circuits(&self) -> Vec<&Circuit> {
        self.ordered_boards()
            .into_iter()
            .flat_map(|b| self.board_circuits(b.id))
            .collect()
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
impl Circuit {
    /// Every element, in order (tests).
    pub fn points(&self) -> Vec<&Point> {
        self.items().collect()
    }

    /// Puts `p` alone on a new branch (tests): the branch takes an identifier far from those of the document.
    pub fn push_alone(&mut self, p: Point) {
        let id = p.id + 500_000;
        self.branches.push(Branch::new(id, vec![p]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_controls_a_hood_but_never_a_source_of_energy() {
        // Advice of the RGIE expert (20 November 2026): panels and an inverter are isolated (5.3.3.1 a.2), not switched.
        let served = |kinds: &[&str]| {
            let b = Branch::new(
                100,
                kinds
                    .iter()
                    .enumerate()
                    .map(|(i, k)| Point::new(i as Id + 1, k))
                    .collect(),
            );
            b.groups()
                .into_iter()
                .flat_map(|g| g.served().copied().collect::<Vec<_>>())
                .collect::<Vec<Id>>()
        };
        assert_eq!(served(&["control_switch", "light", "hood"]), [2, 3]);
        assert_eq!(
            served(&["control_switch", "solar_panels"]),
            Vec::<Id>::new()
        );
        assert_eq!(
            served(&["control_switch", "light", "inverter", "hood"]),
            [2],
            "a source ends the group"
        );
    }

    #[test]
    fn what_a_switch_would_control_is_what_it_controls_once_inserted() {
        // Every branch of up to four elements of these kinds, every place on it.
        let kinds = [
            "control_switch",
            "control_double",
            "light",
            "hood",
            "socket",
            "oven",
            "junction_box",
            "transformer",
        ];
        let mut checked = 0;
        for len in 0..=4u32 {
            for code in 0..kinds.len().pow(len) {
                let mut c = code;
                let items: Vec<Point> = (0..len)
                    .map(|i| {
                        let k = kinds[c % kinds.len()];
                        c /= kinds.len();
                        Point::new(i + 1, k)
                    })
                    .collect();
                let b = Branch::new(100, items);
                for at in 0..=b.items.len() {
                    let mut inserted = b.clone();
                    inserted.items.insert(at, Point::new(0, "control_switch"));
                    let expected: Vec<Id> = inserted
                        .group_of(0)
                        .map(|g| g.served().copied().collect())
                        .unwrap_or_default();
                    assert_eq!(
                        b.would_control(at),
                        expected,
                        "{:?} at {at}",
                        b.items.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>()
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 10_000);
    }
}
