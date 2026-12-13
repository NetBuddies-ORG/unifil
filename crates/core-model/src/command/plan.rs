use super::CoreError;
use crate::model::{Document, Floor, Furniture, Id, PlanImage, Room, Stair, Zone};
use crate::plan;

/// Moves every wall end sitting at `from` to `to`. Refused when no wall ends there, when `to` is outside the
/// plan or when a wall would become shorter than the minimum.
pub(super) fn move_corner(
    f: &mut Floor,
    from: (i32, i32),
    to: (i32, i32),
) -> Result<(), CoreError> {
    if !plan::in_plan(to.0, to.1) {
        return Err(CoreError::InvalidValue);
    }
    let mut moved = false;
    for w in &mut f.walls {
        if (w.x1, w.y1) == from {
            (w.x1, w.y1) = to;
            moved = true;
        }
        if (w.x2, w.y2) == from {
            (w.x2, w.y2) = to;
            moved = true;
        }
    }
    if !moved {
        return Err(CoreError::UnknownPlanItem);
    }
    if f.walls
        .iter()
        .any(|w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) < plan::MIN_WALL_CM as u32)
    {
        return Err(CoreError::InvalidValue);
    }
    Ok(())
}

/// Moves the end `from` of `wall` to `to` and carries along what is joined beyond it: a wall that leaves a moved
/// corner in another direction than the move is carried whole (its far corner moves too, and so on); a wall that
/// runs along the move only stretches, and stops the push. The start of the corrected wall never moves.
/// Only walls joined end to end follow: a wall that ends in the middle of another one stays where it is.
pub(super) fn push_walls(
    f: &mut Floor,
    wall: Id,
    start: (i32, i32),
    from: (i32, i32),
    to: (i32, i32),
) -> Result<(), CoreError> {
    let d = ((to.0 - from.0) as i64, (to.1 - from.1) as i64);
    let mut moving = vec![from];
    let mut next = 0;
    while next < moving.len() {
        let p = moving[next];
        next += 1;
        for w in f.walls.iter().filter(|w| w.id != wall) {
            let other = if (w.x1, w.y1) == p {
                (w.x2, w.y2)
            } else if (w.x2, w.y2) == p {
                (w.x1, w.y1)
            } else {
                continue;
            };
            let dir = ((other.0 - p.0) as i64, (other.1 - p.1) as i64);
            // Along the move, within about three degrees: the wall stretches.
            let cross = (dir.0 * d.1 - dir.1 * d.0).abs() as f64;
            let along =
                cross <= 0.05 * (dir.0 as f64).hypot(dir.1 as f64) * (d.0 as f64).hypot(d.1 as f64);
            if !along && other != start && !moving.contains(&other) {
                moving.push(other);
            }
        }
    }
    let shift = |x: &mut i32, y: &mut i32| {
        if moving.contains(&(*x, *y)) {
            *x += d.0 as i32;
            *y += d.1 as i32;
        }
    };
    for w in &mut f.walls {
        shift(&mut w.x1, &mut w.y1);
        shift(&mut w.x2, &mut w.y2);
    }
    let ok = f.walls.iter().all(|w| {
        plan::in_plan(w.x1, w.y1)
            && plan::in_plan(w.x2, w.y2)
            && plan::length_cm(w.x1, w.y1, w.x2, w.y2) >= plan::MIN_WALL_CM as u32
    });
    if ok {
        Ok(())
    } else {
        Err(CoreError::InvalidValue)
    }
}

pub(super) fn floor_mut(doc: &mut Document, id: Id) -> Result<&mut Floor, CoreError> {
    doc.floors
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn stair_mut(doc: &mut Document, id: Id) -> Result<&mut Stair, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.stairs.iter_mut())
        .find(|s| s.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn image_mut(doc: &mut Document, id: Id) -> Result<&mut PlanImage, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.images.iter_mut())
        .find(|i| i.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn zone_mut(doc: &mut Document, id: Id) -> Result<&mut Zone, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.zones.iter_mut())
        .find(|z| z.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn furniture_mut(doc: &mut Document, id: Id) -> Result<&mut Furniture, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.furniture.iter_mut())
        .find(|m| m.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn room_mut(doc: &mut Document, id: Id) -> Result<&mut Room, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.rooms.iter_mut())
        .find(|r| r.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

pub(super) fn room_name(name: &str) -> Result<String, CoreError> {
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}
