//! The mark of the free offer (docs/adr/0008-licence.md): « Non valable pour le contrôle », written by the core in
//! the language of the dossier and drawn as strokes repeated over every sheet.
//!
//! The text never comes from the interface (`Request::Texts`), which could otherwise blank it. It is drawn as lines,
//! like the diagram, not as a text object of its own: removing it takes more than deleting one layer. A determined
//! person can still edit a PDF made on their own computer; this only makes it a chore (ADR 0008, « Limites assumées »).

use crate::dossier::Texts;

/// The mention and the name of the free offer, by language of the interface (`app.locale`). French by default.
/// NL and DE wording to be validated with `docs/04-ux.md` once those dictionaries exist.
pub fn mention(texts: &Texts) -> (&'static str, &'static str) {
    let locale = texts.get("app.locale").map(String::as_str).unwrap_or("fr");
    match locale.get(..2) {
        Some("nl") => ("Niet geldig voor de keuring", "Gratis versie"),
        Some("de") => ("Nicht gültig für die Prüfung", "Kostenlose Version"),
        _ => ("Non valable pour le contrôle", "Version gratuite"),
    }
}

/// Polylines of one capital letter on a 4 x 6 grid, y down, baseline at 6. `None` for a character the mark does not
/// draw (it keeps its place).
fn glyph(c: char) -> Option<&'static [&'static [(f32, f32)]]> {
    const O: &[(f32, f32)] = &[(1., 0.), (3., 0.), (4., 1.), (4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 1.), (1., 0.)];
    const P: &[(f32, f32)] = &[(0., 6.), (0., 0.), (3., 0.), (4., 1.), (4., 2.), (3., 3.), (0., 3.)];
    const U: &[(f32, f32)] = &[(0., 0.), (0., 5.), (1., 6.), (3., 6.), (4., 5.), (4., 0.)];
    const E: &[(f32, f32)] = &[(4., 0.), (0., 0.), (0., 6.), (4., 6.)];
    const E_BAR: &[(f32, f32)] = &[(0., 3.), (3., 3.)];
    Some(match c {
        'A' => &[&[(0., 6.), (2., 0.), (4., 6.)], &[(1., 4.), (3., 4.)]],
        'B' => &[&[(0., 6.), (0., 0.), (3., 0.), (4., 1.), (4., 2.), (3., 3.), (0., 3.)], &[(3., 3.), (4., 4.), (4., 5.), (3., 6.), (0., 6.)]],
        'C' => &[&[(4., 1.), (3., 0.), (1., 0.), (0., 1.), (0., 5.), (1., 6.), (3., 6.), (4., 5.)]],
        'D' => &[&[(0., 0.), (0., 6.), (3., 6.), (4., 5.), (4., 1.), (3., 0.), (0., 0.)]],
        'E' => &[E, E_BAR],
        'É' => &[E, E_BAR, &[(1.5, -1.), (2.5, -2.)]],
        'F' => &[&[(4., 0.), (0., 0.), (0., 6.)], E_BAR],
        'G' => &[&[(4., 1.), (3., 0.), (1., 0.), (0., 1.), (0., 5.), (1., 6.), (3., 6.), (4., 5.), (4., 3.), (2., 3.)]],
        'H' => &[&[(0., 0.), (0., 6.)], &[(4., 0.), (4., 6.)], &[(0., 3.), (4., 3.)]],
        'I' => &[&[(2., 0.), (2., 6.)], &[(1., 0.), (3., 0.)], &[(1., 6.), (3., 6.)]],
        'J' => &[&[(4., 0.), (4., 5.), (3., 6.), (1., 6.), (0., 5.)]],
        'K' => &[&[(0., 0.), (0., 6.)], &[(4., 0.), (0., 4.)], &[(1., 3.), (4., 6.)]],
        'L' => &[&[(0., 0.), (0., 6.), (4., 6.)]],
        'M' => &[&[(0., 6.), (0., 0.), (2., 3.), (4., 0.), (4., 6.)]],
        'N' => &[&[(0., 6.), (0., 0.), (4., 6.), (4., 0.)]],
        'O' => &[O],
        'Ô' => &[O, &[(1., -1.), (2., -2.), (3., -1.)]],
        'Ö' => &[O, &[(1., -1.6), (1., -1.)], &[(3., -1.6), (3., -1.)]],
        'P' => &[P],
        'Q' => &[O, &[(2., 4.), (4., 6.)]],
        'R' => &[P, &[(2., 3.), (4., 6.)]],
        'S' => &[&[(4., 1.), (3., 0.), (1., 0.), (0., 1.), (0., 2.), (1., 3.), (3., 3.), (4., 4.), (4., 5.), (3., 6.), (1., 6.), (0., 5.)]],
        'T' => &[&[(0., 0.), (4., 0.)], &[(2., 0.), (2., 6.)]],
        'U' => &[U],
        'Ü' => &[U, &[(1., -1.6), (1., -1.)], &[(3., -1.6), (3., -1.)]],
        'V' => &[&[(0., 0.), (2., 6.), (4., 0.)]],
        'W' => &[&[(0., 0.), (1., 6.), (2., 3.), (3., 6.), (4., 0.)]],
        'X' => &[&[(0., 0.), (4., 6.)], &[(4., 0.), (0., 6.)]],
        'Y' => &[&[(0., 0.), (2., 3.), (4., 0.)], &[(2., 3.), (2., 6.)]],
        'Z' => &[&[(0., 0.), (4., 0.), (0., 6.), (4., 6.)]],
        '-' => &[&[(1., 3.), (3., 3.)]],
        _ => return None,
    })
}

/// Grid units from one letter to the next.
const ADVANCE: f32 = 6.0;

/// `text` in capitals, its baseline starting at (x, y), turned by `angle` degrees (clockwise, y down), each grid unit
/// `unit` long. One polyline per stroke.
pub fn strokes(text: &str, x: f32, y: f32, unit: f32, angle: f32) -> Vec<Vec<[f32; 2]>> {
    let (s, c) = angle.to_radians().sin_cos();
    let mut out = Vec::new();
    for (i, ch) in text.to_uppercase().chars().enumerate() {
        let Some(lines) = glyph(ch) else { continue };
        let left = i as f32 * ADVANCE;
        for line in lines {
            out.push(line.iter().map(|&(gx, gy)| {
                let (u, v) = ((left + gx) * unit, (gy - 6.0) * unit);
                [x + u * c - v * s, y + u * s + v * c]
            }).collect());
        }
    }
    out
}

/// Length of `text` drawn by `strokes`, in grid units.
pub fn width(text: &str) -> f32 {
    text.chars().count() as f32 * ADVANCE
}

/// The mention repeated diagonally over the area (x0, y0)–(x1, y1), in staggered rows: whole mentions only, so that
/// none is cut by the frame. One entry per mention.
pub fn mosaic(text: &str, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Vec<Vec<[f32; 2]>>> {
    const UNIT: f32 = 2.4;
    const ANGLE: f32 = -24.0;
    let length = width(text) * UNIT;
    let (s, c) = ANGLE.to_radians().sin_cos();
    let inside = |p: &[f32; 2]| p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1;
    let mut out = Vec::new();
    // Rows along the direction of the text, spaced across it; the grid is wide enough to cover the turned area.
    let (step_along, step_across) = (length + 60.0, 130.0);
    let span = (x1 - x0).hypot(y1 - y0);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let rows = (span / step_across).ceil() as i32;
    let cols = (span / step_along).ceil() as i32;
    for r in -rows..=rows {
        let shift = if r % 2 == 0 { 0.0 } else { step_along / 2.0 };
        for k in -cols..=cols {
            let (a, b) = (k as f32 * step_along + shift - length / 2.0, r as f32 * step_across);
            let (x, y) = (cx + a * c - b * s, cy + a * s + b * c);
            let lines = strokes(text, x, y, UNIT, ANGLE);
            if !lines.is_empty() && lines.iter().flatten().all(inside) {
                out.push(lines);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_every_mention_is_drawn() {
        for locale in ["fr-BE", "nl-BE", "de-BE"] {
            let texts: Texts = [("app.locale".to_string(), locale.to_string())].into_iter().collect();
            let (mention, offer) = mention(&texts);
            for ch in format!("{mention} {offer}").to_uppercase().chars().filter(|c| *c != ' ') {
                assert!(glyph(ch).is_some(), "{locale}: {ch}");
            }
        }
        assert_eq!(mention(&Texts::new()).0, "Non valable pour le contrôle");
    }

    #[test]
    fn the_mosaic_covers_the_area_without_leaving_it() {
        let marks = mosaic("NON VALABLE POUR LE CONTRÔLE", 22.0, 22.0, 1101.0, 646.0);
        assert!(marks.len() >= 4, "{} mentions", marks.len());
        assert!(marks.iter().flatten().flatten().all(|p| p[0] >= 22.0 && p[0] <= 1101.0 && p[1] >= 22.0 && p[1] <= 646.0));
        // Spread over the sheet, not piled in one corner.
        let xs: Vec<f32> = marks.iter().map(|m| m[0][0][0]).collect();
        let spread = xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread > 400.0);
    }

    #[test]
    fn a_letter_is_turned_around_its_start() {
        let flat = strokes("L", 100.0, 200.0, 1.0, 0.0);
        assert_eq!(flat, vec![vec![[100.0, 194.0], [100.0, 200.0], [104.0, 200.0]]]);
        assert!(strokes("  ", 0.0, 0.0, 1.0, 0.0).is_empty());
    }
}
