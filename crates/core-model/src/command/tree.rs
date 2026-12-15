use super::{catalog, CoreError, MAX_BRANCHES, MAX_DIFFERENTIAL_DEPTH, MAX_PICKED};
use crate::model::*;

/// A board name as typed: without control characters, trimmed, at most `MAX_BOARD_NAME` characters, not empty.
pub(super) fn board_name(name: &str) -> Result<String, CoreError> {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MAX_BOARD_NAME)
        .collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}

/// A new differential with its default settings, last in `doc.differentials`.
pub(super) fn add_differential(
    doc: &mut Document,
    parent: Option<Id>,
    board: Option<Id>,
) -> Result<(), CoreError> {
    let main = doc.main_board();
    let board = match parent {
        Some(p) => {
            let parent = doc.differential(p).ok_or(CoreError::UnknownDifferential)?;
            if doc.differential_depth(p) >= MAX_DIFFERENTIAL_DEPTH {
                return Err(CoreError::DifferentialTooDeep);
            }
            parent.board
        }
        None => {
            let b = board.unwrap_or(main);
            doc.board(b).ok_or(CoreError::UnknownBoard)?;
            b
        }
    };
    // The head of the main board is the general one (300 mA) unless there is one already; anything
    // else protects final circuits (30 mA).
    let has_300 = doc
        .differentials
        .iter()
        .any(|d| d.parent.is_none() && d.board == main && d.sensitivity_ma > 30);
    let sensitivity_ma = if parent.is_some() || has_300 || board != main {
        30
    } else {
        300
    };
    let id = doc.fresh_id();
    doc.differentials.push(Differential {
        id,
        sensitivity_ma,
        kind: DifferentialType::A,
        rating_a: 40,
        parent,
        board,
        name: String::new(),
    });
    Ok(())
}

/// Where a differential goes in `doc.differentials` to stand at position `at` among its siblings (the heads of
/// `board`, or the differentials under `parent`): before the one now there, or right after the last one.
pub(super) fn differential_slot(
    doc: &Document,
    board: Id,
    parent: Option<Id>,
    at: usize,
) -> Option<usize> {
    let of: Vec<usize> = doc
        .differentials
        .iter()
        .enumerate()
        .filter(|(_, d)| d.board == board && d.parent == parent)
        .map(|(i, _)| i)
        .collect();
    if at > of.len() {
        return None;
    }
    Some(match of.get(at) {
        Some(&i) => i,
        None => of.last().map_or(doc.differentials.len(), |&i| i + 1),
    })
}

/// Where a circuit goes in `doc.circuits` to stand at position `at` among the circuits of `holder`: before the
/// one now there, or right after the last one. `None` when `at` is beyond their number.
pub(super) fn circuit_slot(doc: &Document, holder: Id, at: usize) -> Option<usize> {
    let of: Vec<usize> = doc
        .circuits
        .iter()
        .enumerate()
        .filter(|(_, c)| c.differential == holder)
        .map(|(i, _)| i)
        .collect();
    if at > of.len() {
        return None;
    }
    Some(match of.get(at) {
        Some(&i) => i,
        None => of.last().map_or(doc.circuits.len(), |&i| i + 1),
    })
}

/// A new element of `kind`, under a fresh identifier. `kind` may be a shortcut of the library (`catalog::PRESETS`):
/// the element is then of the shortcut's kind, its options already set.
pub(super) fn new_item(doc: &mut Document, kind: &str) -> Result<Point, CoreError> {
    if let Some(p) = catalog::preset(kind) {
        let id = doc.fresh_id();
        return Ok(Point {
            per_box: p.per_box,
            waterproof: p.waterproof,
            switched: p.switched,
            ..Point::new(id, p.kind)
        });
    }
    catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
    let id = doc.fresh_id();
    Ok(Point::new(id, kind))
}

/// A new branch holding one element of `kind`, at position `at` of the circuit (`at` already checked).
pub(super) fn add_branch(
    doc: &mut Document,
    circuit: Id,
    kind: &str,
    at: usize,
) -> Result<(), CoreError> {
    // The feed of a sub-board carries the board, nothing else.
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    if doc
        .circuit(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .len()
        >= MAX_BRANCHES
    {
        return Err(CoreError::CircuitFull);
    }
    let p = new_item(doc, kind)?;
    let id = doc.fresh_id();
    doc.circuit_mut(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .insert(at, Branch::new(id, vec![p]));
    Ok(())
}

/// A new element of `kind` at position `at` of the branch (`at` already checked).
pub(super) fn add_item(
    doc: &mut Document,
    branch: Id,
    kind: &str,
    at: usize,
) -> Result<(), CoreError> {
    if doc
        .branch(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .len()
        >= MAX_ITEMS
    {
        return Err(CoreError::BranchFull);
    }
    let p = new_item(doc, kind)?;
    doc.branch_mut(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .insert(at, p);
    Ok(())
}

/// The run of elements that `point` moves with: itself alone, or (`group`) the group the control `point` leads.
/// Answers its branch and its place on it, `start..end`.
pub(super) fn run_of(
    doc: &Document,
    point: Id,
    group: bool,
) -> Result<(Id, usize, usize), CoreError> {
    let b = doc.branch_of(point).ok_or(CoreError::UnknownPoint)?;
    if !group {
        let j = b
            .items
            .iter()
            .position(|p| p.id == point)
            .ok_or(CoreError::UnknownPoint)?;
        return Ok((b.id, j, j + 1));
    }
    let sp = b.span_of_control(point).ok_or(CoreError::InvalidValue)?;
    Ok((b.id, sp.start, sp.end))
}

/// Takes `start..end` out of the branch; the branch goes when it is left empty.
pub(super) fn take_run(
    doc: &mut Document,
    branch: Id,
    start: usize,
    end: usize,
) -> Result<Vec<Point>, CoreError> {
    let c = doc
        .circuits
        .iter_mut()
        .find(|c| c.branches.iter().any(|b| b.id == branch))
        .ok_or(CoreError::UnknownBranch)?;
    let j = c
        .branches
        .iter()
        .position(|b| b.id == branch)
        .ok_or(CoreError::UnknownBranch)?;
    let run: Vec<Point> = c.branches[j].items.drain(start..end).collect();
    if c.branches[j].items.is_empty() {
        c.branches.remove(j);
    }
    Ok(run)
}

/// Moves the run of `point` (`run_of`) into `branch`, before the element now at `at`. Dropped onto itself, nothing
/// moves. A branch left empty goes.
pub(super) fn move_run(
    doc: &mut Document,
    point: Id,
    group: bool,
    branch: Id,
    mut at: usize,
) -> Result<(), CoreError> {
    let (from, start, end) = run_of(doc, point, group)?;
    let target = doc.branch(branch).ok_or(CoreError::UnknownBranch)?;
    if at > target.items.len() {
        return Err(CoreError::InvalidValue);
    }
    if from == branch {
        if (start..=end).contains(&at) {
            return Ok(());
        }
        if at > end {
            at -= end - start;
        }
    } else if target.items.len() + (end - start) > MAX_ITEMS {
        return Err(CoreError::BranchFull);
    }
    let run = take_run(doc, from, start, end)?;
    // Another branch emptied by `take_run` is never `branch`: it still exists.
    doc.branch_mut(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .splice(at..at, run);
    Ok(())
}

/// Takes the run of `point` out of its branch into a new branch at position `at` of `circuit`. A branch left empty
/// goes; the places after it in the same circuit move up.
pub(super) fn detach_run(
    doc: &mut Document,
    point: Id,
    group: bool,
    circuit: Id,
    mut at: usize,
) -> Result<(), CoreError> {
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    let (from, start, end) = run_of(doc, point, group)?;
    let c = doc.circuit(circuit).ok_or(CoreError::UnknownCircuit)?;
    if at > c.branches.len() {
        return Err(CoreError::InvalidValue);
    }
    let here = c.branches.iter().position(|b| b.id == from);
    let emptied = here.is_some_and(|j| start == 0 && end == c.branches[j].items.len());
    if emptied && here.is_some_and(|j| j < at) {
        at -= 1;
    }
    if c.branches.len() - usize::from(emptied) >= MAX_BRANCHES {
        return Err(CoreError::CircuitFull);
    }
    let run = take_run(doc, from, start, end)?;
    let id = doc.fresh_id();
    doc.circuit_mut(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .insert(at, Branch::new(id, run));
    Ok(())
}

/// Takes the element out of its branch; the branch goes when it is left empty.
pub(super) fn take_item(doc: &mut Document, point: Id) -> Result<Point, CoreError> {
    let c = doc
        .circuits
        .iter_mut()
        .find(|c| c.items().any(|p| p.id == point))
        .ok_or(CoreError::UnknownPoint)?;
    let j = c
        .branches
        .iter()
        .position(|b| b.items.iter().any(|p| p.id == point))
        .ok_or(CoreError::UnknownPoint)?;
    let k = c.branches[j]
        .items
        .iter()
        .position(|p| p.id == point)
        .ok_or(CoreError::UnknownPoint)?;
    let p = c.branches[j].items.remove(k);
    if c.branches[j].items.is_empty() {
        c.branches.remove(j);
    }
    Ok(p)
}

/// New identifiers for a copied branch and its elements.
pub(super) fn renew_ids(doc: &mut Document, b: &mut Branch) {
    b.id = doc.fresh_id();
    for p in &mut b.items {
        p.id = doc.fresh_id();
    }
}

/// The elements that the chosen `points` move with, in the order the diagram reads them (`ordered_circuits`):
/// each one, or for a control the group it leads (`run_of`). Each once; at least one, at most `MAX_PICKED`.
pub(super) fn picked_runs(
    doc: &Document,
    points: &[Id],
    groups: bool,
) -> Result<Vec<Id>, CoreError> {
    if points.is_empty() || points.len() > MAX_PICKED {
        return Err(CoreError::InvalidValue);
    }
    let mut take: Vec<Id> = Vec::new();
    for &point in points {
        let control = doc
            .point(point)
            .ok_or(CoreError::UnknownPoint)?
            .is_control();
        let (b, start, end) = run_of(doc, point, groups && control)?;
        let b = doc.branch(b).ok_or(CoreError::UnknownBranch)?;
        take.extend(b.items[start..end].iter().map(|p| p.id));
    }
    Ok(doc
        .ordered_circuits()
        .into_iter()
        .flat_map(|c| c.items().map(|p| p.id))
        .filter(|id| take.contains(id))
        .collect())
}

/// Takes the elements `ids` out of their branches, in the order of `ids`. Branches left empty stay until
/// `drop_empty`, so that places counted before still hold.
fn take_points(doc: &mut Document, ids: &[Id]) -> Vec<Point> {
    let mut got: Vec<Point> = Vec::with_capacity(ids.len());
    for b in doc.circuits.iter_mut().flat_map(|c| c.branches.iter_mut()) {
        if !b.items.iter().any(|p| ids.contains(&p.id)) {
            continue;
        }
        let (taken, kept): (Vec<Point>, Vec<Point>) = std::mem::take(&mut b.items)
            .into_iter()
            .partition(|p| ids.contains(&p.id));
        b.items = kept;
        got.extend(taken);
    }
    got.sort_by_key(|p| ids.iter().position(|i| *i == p.id));
    got
}

/// Branches left empty go.
fn drop_empty(doc: &mut Document) {
    for c in &mut doc.circuits {
        c.branches.retain(|b| !b.items.is_empty());
    }
}

/// Moves the chosen elements (`picked_runs`, controls with their group) into `branch`, side by side before the
/// element now at `at`, in the order the diagram reads them. All or nothing; branches left empty go.
pub(super) fn move_picked(
    doc: &mut Document,
    points: &[Id],
    branch: Id,
    at: usize,
) -> Result<(), CoreError> {
    let ids = picked_runs(doc, points, true)?;
    let target = doc.branch(branch).ok_or(CoreError::UnknownBranch)?;
    if at > target.items.len() {
        return Err(CoreError::InvalidValue);
    }
    let before = target.items[..at]
        .iter()
        .filter(|p| ids.contains(&p.id))
        .count();
    let staying = target.items.iter().filter(|p| !ids.contains(&p.id)).count();
    if staying + ids.len() > MAX_ITEMS {
        return Err(CoreError::BranchFull);
    }
    let run = take_points(doc, &ids);
    let at = at - before;
    doc.branch_mut(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .splice(at..at, run);
    drop_empty(doc);
    Ok(())
}

/// Takes the chosen elements (`picked_runs`) into one new branch at position `at` of `circuit`, in the order the
/// diagram reads them. All or nothing; branches left empty go, and the places after them move up.
pub(super) fn detach_picked(
    doc: &mut Document,
    points: &[Id],
    circuit: Id,
    at: usize,
) -> Result<(), CoreError> {
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    let ids = picked_runs(doc, points, true)?;
    if ids.len() > MAX_ITEMS {
        return Err(CoreError::BranchFull);
    }
    if at
        > doc
            .circuit(circuit)
            .ok_or(CoreError::UnknownCircuit)?
            .branches
            .len()
    {
        return Err(CoreError::InvalidValue);
    }
    let run = take_points(doc, &ids);
    let id = doc.fresh_id();
    doc.circuit_mut(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .insert(at, Branch::new(id, run));
    drop_empty(doc);
    if doc
        .circuit(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .len()
        > MAX_BRANCHES
    {
        return Err(CoreError::CircuitFull);
    }
    Ok(())
}

/// Removes the chosen elements, each alone (a control without its group); branches left empty go.
pub(super) fn remove_picked(doc: &mut Document, points: &[Id]) -> Result<(), CoreError> {
    let ids = picked_runs(doc, points, false)?;
    take_points(doc, &ids);
    drop_empty(doc);
    Ok(())
}
