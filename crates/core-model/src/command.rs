//! Every mutation of the document is a command. The UI never edits the document itself.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::model::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetNetwork { network: Network },
    /// `parent == None`: a new head differential, right after the meter.
    AddDifferential { parent: Option<Id> },
    SetDifferential { differential: Id, sensitivity_ma: u32, kind: DifferentialType, rating_a: u32 },
    /// Only an empty differential can go, and one must remain.
    RemoveDifferential { differential: Id },
    AddCircuit { differential: Id },
    RenameCircuit { circuit: Id, name: String },
    SetBreaker { circuit: Id, amps: u32 },
    SetSection { circuit: Id, section_x10: u32 },
    SetThreePhase { circuit: Id, on: bool },
    SetCable { circuit: Id, cable: String },
    SetLaying { circuit: Id, laying: String },
    RemoveCircuit { circuit: Id },
    AddPoint { circuit: Id, kind: String },
    SetQuantity { point: Id, quantity: u32 },
    SetSideBySide { point: Id, on: bool },
    SetPerBox { point: Id, per_box: u8 },
    /// `None` removes the switch. Only lights are switched.
    SetControl { point: Id, control: Option<String> },
    SetButtons { point: Id, buttons: u8 },
    /// `None` removes the board device.
    SetDevice { point: Id, device: Option<String> },
    SetSurge { on: bool },
    /// `field` is one of `META_FIELDS`.
    SetMeta { field: String, value: String },
    SetPaper { a3: bool },
    RemovePoint { point: Id },
}

/// Errors carry a stable code; the UI turns it into a translated sentence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum CoreError {
    UnknownDifferential,
    UnknownCircuit,
    UnknownPoint,
    UnknownKind,
    /// A differential can only hang under a head differential (two levels at most).
    DifferentialTooDeep,
    /// The differential still protects circuits or other differentials, or it is the last one.
    DifferentialInUse,
    InvalidValue,
    /// The current offer does not allow more circuits.
    CircuitLimit { max: u32 },
    BadRequest,
    /// The file is not a Unifil project (another JSON file, a picture…).
    NotAProject,
    /// The file was written by a newer version of Unifil.
    FileTooNew,
    /// The file is a Unifil project but its content is invalid or truncated.
    FileDamaged,
    /// The file is larger than `file::MAX_FILE_BYTES`.
    FileTooLarge,
}

pub const BREAKERS_A: [u32; 6] = [10, 16, 20, 25, 32, 40];
pub const SECTIONS_X10: [u32; 5] = [15, 25, 40, 60, 100];
pub const SENSITIVITIES_MA: [u32; 3] = [30, 100, 300];
pub const DIFF_RATINGS_A: [u32; 3] = [25, 40, 63];

/// Applies `cmd` to `doc`. On error the caller must discard `doc` (the engine works on a copy).
pub fn apply(doc: &mut Document, cmd: &Command, max_circuits: Option<u32>) -> Result<(), CoreError> {
    match cmd {
        Command::SetNetwork { network } => {
            doc.network = *network;
            if !network.is_three_phase() {
                doc.circuits.iter_mut().for_each(|c| c.three_phase = false);
            }
        }
        Command::AddDifferential { parent } => {
            if let Some(p) = parent {
                let parent = doc.differential(*p).ok_or(CoreError::UnknownDifferential)?;
                if parent.parent.is_some() {
                    return Err(CoreError::DifferentialTooDeep);
                }
            }
            let has_300 = doc.differentials.iter().any(|d| d.parent.is_none() && d.sensitivity_ma > 30);
            let sensitivity_ma = if parent.is_some() || has_300 { 30 } else { 300 };
            let id = doc.fresh_id();
            doc.differentials.push(Differential { id, sensitivity_ma, kind: DifferentialType::A, rating_a: 40, parent: *parent });
        }
        Command::SetDifferential { differential, sensitivity_ma, kind, rating_a } => {
            if !SENSITIVITIES_MA.contains(sensitivity_ma) || !DIFF_RATINGS_A.contains(rating_a) {
                return Err(CoreError::InvalidValue);
            }
            let d = doc.differentials.iter_mut().find(|d| d.id == *differential).ok_or(CoreError::UnknownDifferential)?;
            d.sensitivity_ma = *sensitivity_ma;
            d.kind = *kind;
            d.rating_a = *rating_a;
        }
        Command::RemoveDifferential { differential } => {
            doc.differential(*differential).ok_or(CoreError::UnknownDifferential)?;
            let used = doc.circuits.iter().any(|c| c.differential == *differential) || doc.differentials.iter().any(|d| d.parent == Some(*differential));
            if used || doc.differentials.len() < 2 {
                return Err(CoreError::DifferentialInUse);
            }
            doc.differentials.retain(|d| d.id != *differential);
        }
        Command::AddCircuit { differential } => {
            doc.differential(*differential).ok_or(CoreError::UnknownDifferential)?;
            if let Some(max) = max_circuits {
                if doc.circuits.len() as u32 >= max {
                    return Err(CoreError::CircuitLimit { max });
                }
            }
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, *differential));
        }
        Command::RenameCircuit { circuit, name } => {
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.name = name.trim().chars().take(60).collect();
        }
        Command::SetBreaker { circuit, amps } => {
            if !BREAKERS_A.contains(amps) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.breaker_a = *amps;
        }
        Command::SetSection { circuit, section_x10 } => {
            if !SECTIONS_X10.contains(section_x10) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.section_x10 = *section_x10;
        }
        Command::SetThreePhase { circuit, on } => {
            if *on && !doc.network.is_three_phase() {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.three_phase = *on;
        }
        Command::SetCable { circuit, cable } => {
            if !catalog::CABLES.contains(&cable.as_str()) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.cable = cable.clone();
        }
        Command::SetLaying { circuit, laying } => {
            catalog::laying(laying).ok_or(CoreError::InvalidValue)?;
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.laying = laying.clone();
        }
        Command::RemoveCircuit { circuit } => {
            let before = doc.circuits.len();
            doc.circuits.retain(|c| c.id != *circuit);
            if doc.circuits.len() == before {
                return Err(CoreError::UnknownCircuit);
            }
        }
        Command::AddPoint { circuit, kind } => {
            let k = catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
            let id = doc.fresh_id();
            let c = doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?;
            let mut p = Point::new(id, kind);
            if k.light {
                p.control = Some(String::from("switch")); // a new light comes with its switch
            }
            c.points.push(p);
        }
        Command::SetQuantity { point, quantity } => {
            if !(1..=8).contains(quantity) {
                return Err(CoreError::InvalidValue);
            }
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.quantity = *quantity;
        }
        Command::SetSideBySide { point, on } => {
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.side_by_side = *on;
        }
        Command::SetPerBox { point, per_box } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            let is_socket = catalog::kind(&p.kind).is_some_and(|k| k.socket);
            if !is_socket || !(1..=4).contains(per_box) {
                return Err(CoreError::InvalidValue);
            }
            p.per_box = *per_box;
        }
        Command::SetControl { point, control } => {
            if let Some(key) = control {
                catalog::control(key).ok_or(CoreError::InvalidValue)?;
            }
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if control.is_some() && !catalog::kind(&p.kind).is_some_and(|k| k.light) {
                return Err(CoreError::InvalidValue);
            }
            p.control = control.clone();
        }
        Command::SetButtons { point, buttons } => {
            if !(1..=6).contains(buttons) {
                return Err(CoreError::InvalidValue);
            }
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.buttons = *buttons;
        }
        Command::SetDevice { point, device } => {
            let dev = match device {
                Some(key) => Some(catalog::device(key).ok_or(CoreError::InvalidValue)?),
                None => None,
            };
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            let light = catalog::kind(&p.kind).is_some_and(|k| k.light);
            if dev.is_some_and(|d| d.light_only) {
                if !light {
                    return Err(CoreError::InvalidValue);
                }
                // A teleswitch or a timer is driven by push-buttons.
                if p.control.as_deref() != Some("pushbutton") {
                    p.control = Some(String::from("pushbutton"));
                    p.buttons = p.buttons.max(2);
                }
            }
            p.device = device.clone();
        }
        Command::SetSurge { on } => doc.surge = *on,
        Command::SetMeta { field, value } => {
            let slot = doc.meta.field_mut(field).ok_or(CoreError::InvalidValue)?;
            *slot = value.trim().chars().take(120).collect();
        }
        Command::SetPaper { a3 } => doc.meta.a3 = *a3,
        Command::RemovePoint { point } => {
            let c = doc.circuits.iter_mut().find(|c| c.points.iter().any(|p| p.id == *point)).ok_or(CoreError::UnknownPoint)?;
            c.points.retain(|p| p.id != *point);
        }
    }
    Ok(())
}
