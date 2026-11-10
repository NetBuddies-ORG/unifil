//! The single document model. The single-line diagram and the position plan are two views of it.

use serde::{Deserialize, Serialize};

pub type Id = u32;

/// Supply network at the meter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    /// Single-phase 230 V.
    Mono230,
    /// Three-phase 3 x 230 V, no neutral.
    Tri230,
    /// Three-phase 3 x 400 V + N.
    Tri400N,
}

impl Network {
    /// Number of poles of the protective devices on this network.
    pub fn poles(self) -> u8 {
        match self {
            Network::Mono230 => 2,
            Network::Tri230 => 3,
            Network::Tri400N => 4,
        }
    }
    pub fn is_three_phase(self) -> bool {
        !matches!(self, Network::Mono230)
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
            Network::Tri230 => "3 x 230 V",
            Network::Tri400N => "3 x 400 V + N",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DifferentialType {
    A,
    B,
}

/// Residual current device. `parent == None` means it sits right after the meter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Differential {
    pub id: Id,
    pub sensitivity_ma: u32,
    pub kind: DifferentialType,
    pub rating_a: u32,
    pub parent: Option<Id>,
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

/// One point exists once; both views draw it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub id: Id,
    /// Key of `catalog::KINDS`.
    pub kind: String,
    /// Identical items sharing the same label (for a socket: identical boxes).
    pub quantity: u32,
    /// Draw the identical items side by side instead of one symbol with "x3".
    #[serde(default)]
    pub side_by_side: bool,
    /// Socket outlets in the same box (1 to 4). Only meaningful for sockets.
    #[serde(default = "one")]
    pub per_box: u8,
    /// What switches this light: key of `catalog::CONTROLS`. The switch carries the label of the point it controls.
    #[serde(default)]
    pub control: Option<String>,
    /// Number of push-buttons when `control` is "pushbutton".
    #[serde(default = "one")]
    pub buttons: u8,
    /// Board device this point goes through: key of `catalog::DEVICES`.
    #[serde(default)]
    pub device: Option<String>,
}

impl Point {
    pub fn new(id: Id, kind: &str) -> Self {
        Point { id, kind: kind.to_string(), quantity: 1, side_by_side: false, per_box: 1, control: None, buttons: 1, device: None }
    }
}

/// A final circuit: one breaker, one cable, its points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Circuit {
    pub id: Id,
    pub name: String,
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
    pub points: Vec<Point>,
}

impl Circuit {
    pub fn new(id: Id, differential: Id) -> Self {
        Circuit { id, name: String::new(), differential, breaker_a: 20, section_x10: 25, three_phase: false, cable: default_cable(), laying: default_laying(), points: vec![] }
    }
}

/// What the title block of every sheet says (3.1.2.1 a). Dates come from the shell: the core has no clock.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub address: String,
    pub client: String,
    pub responsible: String,
    pub quality: String,
    pub vat: String,
    pub organism: String,
    pub number: String,
    pub version: String,
    pub date: String,
    /// Print on A3 instead of A4.
    pub a3: bool,
}

pub const META_FIELDS: [&str; 9] = ["address", "client", "responsible", "quality", "vat", "organism", "number", "version", "date"];

impl Meta {
    pub fn field_mut(&mut self, name: &str) -> Option<&mut String> {
        Some(match name {
            "address" => &mut self.address,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// File format version, bumped on every breaking change of this structure.
    pub format: u32,
    pub next_id: Id,
    #[serde(default)]
    pub meta: Meta,
    pub network: Network,
    /// Surge arrester at the head of the board, wired to earth.
    #[serde(default)]
    pub surge: bool,
    pub differentials: Vec<Differential>,
    pub circuits: Vec<Circuit>,
}

pub const FORMAT_VERSION: u32 = 4;

impl Document {
    /// A new document is never empty: a 300 mA head differential and a 30 mA one below it.
    pub fn new() -> Self {
        let mut doc = Document { format: FORMAT_VERSION, next_id: 1, meta: Meta { version: String::from("1"), ..Meta::default() }, network: Network::Tri400N, surge: false, differentials: vec![], circuits: vec![] };
        let head = doc.fresh_id();
        doc.differentials.push(Differential { id: head, sensitivity_ma: 300, kind: DifferentialType::A, rating_a: 40, parent: None });
        let child = doc.fresh_id();
        doc.differentials.push(Differential { id: child, sensitivity_ma: 30, kind: DifferentialType::A, rating_a: 40, parent: Some(head) });
        doc
    }

    pub fn fresh_id(&mut self) -> Id {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn differential(&self, id: Id) -> Option<&Differential> {
        self.differentials.iter().find(|d| d.id == id)
    }

    pub fn circuit_mut(&mut self, id: Id) -> Option<&mut Circuit> {
        self.circuits.iter_mut().find(|c| c.id == id)
    }

    pub fn point_mut(&mut self, id: Id) -> Option<&mut Point> {
        self.circuits.iter_mut().flat_map(|c| c.points.iter_mut()).find(|p| p.id == id)
    }

    /// Circuits in drawing order: for each head differential, its own circuits, then those of its children.
    pub fn ordered_circuits(&self) -> Vec<&Circuit> {
        let mut out = Vec::with_capacity(self.circuits.len());
        for head in self.differentials.iter().filter(|d| d.parent.is_none()) {
            out.extend(self.circuits.iter().filter(|c| c.differential == head.id));
            for child in self.differentials.iter().filter(|d| d.parent == Some(head.id)) {
                out.extend(self.circuits.iter().filter(|c| c.differential == child.id));
            }
        }
        out
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}
