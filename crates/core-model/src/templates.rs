//! Starting points for a new project ("Commencer à partir d'un modèle"): typical installations whose
//! circuits pass every rule of `rules.rs`, each with an example position plan. Each is built through the
//! same commands as the interface, so a template can never produce a document the commands would refuse.
//! Circuit and room names are text keys (`template.circuit.*`, `template.room.*`), translated with the interface's texts.
//! Contents reviewed against `docs/01-domaine-rgie.md` (see `docs/adr/0005-accueil.md`).
//! Personal templates ("Mes modèles") are saved by the user from a project and kept by the shell; the core
//! only reads them back through `file::read_template` (`docs/adr/0007-modeles-personnels.md`).

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::command::{apply, Command, CoreError};
use crate::dossier::{tr, Texts};
use crate::model::{DifferentialType, Document, Network};

#[path = "templates/plan.rs"]
mod plan;

/// Differentials of a template, built from those of a new document (300 mA head, 30 mA below it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diffs {
    /// 300 mA head, one 30 mA below it.
    Standard,
    /// 300 mA head, two 30 mA below it.
    TwoBelow,
    /// Only the head, 300 mA (an addition to an existing installation).
    HeadOnly,
    /// Only the head, 30 mA type B: a charging point has its own differential (7.22.4.1 b, figure 3.1).
    ChargerHead,
}

/// One circuit of a template. `diff`: 0 the head differential, 1 and 2 those below it.
pub struct C {
    pub name: &'static str,
    pub diff: usize,
    pub breaker: u32,
    pub section_x10: u32,
    pub three_phase: bool,
    /// `None`: embedded (the default).
    pub laying: Option<&'static str>,
    /// (kind, number of points, quantity of each point).
    pub points: &'static [(&'static str, u32, u32)],
}

pub struct Template {
    pub key: &'static str,
    pub network: Network,
    pub diffs: Diffs,
    pub circuits: &'static [C],
    /// The template's content still has to be checked against the RGIE (`docs/01-domaine-rgie.md` §9).
    pub to_verify: bool,
}

/// What the home screen shows of a template.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Info {
    /// A key of `TEMPLATES`, or the shell's id of a personal template.
    pub key: String,
    pub to_verify: bool,
    pub circuits: usize,
    pub points: u32,
    /// Only for a personal template.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal: Option<Personal>,
}

/// What a template holds, drawn as in a project (`Request::ViewTemplate`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "TemplateContent"))]
#[derive(Clone, Debug, Serialize)]
pub struct Content {
    /// The single-line diagram, texts included.
    pub scene: crate::layout::Scene,
    /// The symbol drawings it needs, by name (`symbols::for_document`).
    pub symbols: std::collections::BTreeMap<String, String>,
    /// The first level that has something placed; `null` when none has, as in a personal template.
    pub plan: Option<crate::thumbnail::Drawing>,
    pub rows: Vec<crate::listing::Row>,
}

pub fn content(doc: &Document) -> Content {
    let labels = crate::labels::compute(doc);
    Content {
        scene: crate::layout::unifilaire(doc, &labels),
        symbols: crate::symbols::for_document(doc),
        plan: crate::thumbnail::plan(doc),
        rows: crate::listing::rows(doc, &labels),
    }
}

/// A personal template as the shell keeps it: its id (file name, storage key) and its content.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Stored {
    pub id: String,
    pub file: String,
}

/// What the home screen shows of a personal template besides `Info`.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Personal {
    pub name: String,
    /// Findings of `rules::check` on its installation, title block left aside. Unlike the built-in templates,
    /// a personal template is not reviewed: the home screen says so, and these numbers tell what to correct.
    pub errors: u32,
    pub warnings: u32,
    /// The content could not be read (`None`: it can). Such a template can only be deleted.
    pub error: Option<CoreError>,
}

/// Personal templates read for one listing, far above real use; the others are left out.
pub const MAX_PERSONAL: usize = 200;

const fn c(
    name: &'static str,
    diff: usize,
    breaker: u32,
    section_x10: u32,
    points: &'static [(&'static str, u32, u32)],
) -> C {
    C {
        name,
        diff,
        breaker,
        section_x10,
        three_phase: false,
        laying: None,
        points,
    }
}

const fn tri(
    name: &'static str,
    diff: usize,
    breaker: u32,
    section_x10: u32,
    points: &'static [(&'static str, u32, u32)],
) -> C {
    C {
        name,
        diff,
        breaker,
        section_x10,
        three_phase: true,
        laying: None,
        points,
    }
}

const fn surface(
    name: &'static str,
    diff: usize,
    breaker: u32,
    section_x10: u32,
    points: &'static [(&'static str, u32, u32)],
) -> C {
    C {
        name,
        diff,
        breaker,
        section_x10,
        three_phase: false,
        laying: Some("surface"),
        points,
    }
}

// Values after the official example (figure 3.1, p. 62): lighting C16 on 1.5 mm², sockets and machines C20
// on 2.5 mm², cooker C25 three-phase on 4 mm², charging point C16 on 2.5 mm² behind its own 30 mA type B.
// They are examples, not requirements. Content proposed by the `expert-rgie` agent on 11 November 2026.
pub const TEMPLATES: &[Template] = &[
    Template {
        key: "house",
        network: Network::Tri400N,
        diffs: Diffs::TwoBelow,
        to_verify: false,
        circuits: &[
            tri("cooker", 0, 25, 40, &[("cooker", 1, 1)]),
            c("oven", 0, 20, 25, &[("oven", 1, 1)]),
            tri("heat_pump", 0, 16, 25, &[("heat_pump", 1, 1)]),
            c(
                "lighting_ground",
                1,
                16,
                15,
                &[
                    ("light", 1, 1),
                    ("light", 1, 2),
                    ("light", 1, 1),
                    ("light", 1, 2),
                    ("wall_light", 1, 1),
                ],
            ),
            c("lighting_upstairs", 1, 16, 15, &[("light", 4, 1)]),
            c("sockets_living", 1, 20, 25, &[("socket", 8, 1)]),
            c(
                "sockets_kitchen",
                1,
                20,
                25,
                &[("socket", 5, 1), ("hood", 1, 1), ("microwave", 1, 1)],
            ),
            c("dishwasher", 1, 20, 25, &[("dishwasher", 1, 1)]),
            c("washing_machine", 1, 20, 25, &[("washing_machine", 1, 1)]),
            c("dryer", 1, 20, 25, &[("dryer", 1, 1)]),
            // On its own circuit: a tripped kitchen circuit leaves the fridge running (good practice, not a rule:
            // 5.2.1.2 does not name it).
            c("fridge", 1, 16, 25, &[("fridge", 1, 1)]),
            c("sockets_upstairs", 2, 20, 25, &[("socket", 8, 1)]),
            c(
                "bathroom",
                2,
                16,
                25,
                &[
                    ("light", 1, 1),
                    ("wall_light", 1, 1),
                    ("socket", 2, 1),
                    ("fan", 1, 1),
                ],
            ),
            c("sockets_utility", 2, 20, 25, &[("socket", 5, 1)]),
        ],
    },
    Template {
        key: "apartment",
        network: Network::Tri400N,
        diffs: Diffs::Standard,
        to_verify: false,
        circuits: &[
            tri("hob", 0, 25, 40, &[("cooker", 1, 1)]),
            c("oven", 0, 20, 25, &[("oven", 1, 1)]),
            // The water heater stands in the bathroom of the plan: 30 mA (7.1.4.3, docs/adr/0044).
            c("boiler", 1, 16, 25, &[("boiler", 1, 1)]),
            c(
                "lighting_living_kitchen",
                1,
                16,
                15,
                &[("light", 1, 1), ("light", 1, 2), ("light", 1, 1)],
            ),
            c(
                "lighting_bedrooms_bathroom",
                1,
                16,
                15,
                &[("light", 3, 1), ("wall_light", 1, 1)],
            ),
            c("sockets_living_bedrooms", 1, 20, 25, &[("socket", 8, 1)]),
            c(
                "sockets_kitchen_bathroom",
                1,
                20,
                25,
                &[("socket", 5, 1), ("hood", 1, 1), ("microwave", 1, 1)],
            ),
            c("washing_machine", 1, 20, 25, &[("washing_machine", 1, 1)]),
            c("dishwasher", 1, 20, 25, &[("dishwasher", 1, 1)]),
            // On its own circuit: a tripped kitchen circuit leaves the fridge running (good practice, not a rule:
            // 5.2.1.2 does not name it).
            c("fridge", 1, 16, 25, &[("fridge", 1, 1)]),
        ],
    },
    Template {
        key: "renovation",
        network: Network::Tri400N,
        diffs: Diffs::Standard,
        to_verify: false,
        circuits: &[
            c(
                "lighting_kitchen",
                1,
                16,
                15,
                &[("light", 1, 2), ("fluorescent", 1, 1)],
            ),
            c(
                "lighting_living",
                1,
                16,
                15,
                &[("light", 1, 2), ("wall_light", 1, 2)],
            ),
            c(
                "sockets_kitchen",
                1,
                20,
                25,
                &[("socket", 5, 1), ("hood", 1, 1), ("microwave", 1, 1)],
            ),
            c("dishwasher", 1, 20, 25, &[("dishwasher", 1, 1)]),
            // On its own circuit: a tripped kitchen circuit leaves the fridge running (good practice, not a rule:
            // 5.2.1.2 does not name it).
            c("fridge", 1, 16, 25, &[("fridge", 1, 1)]),
        ],
    },
    Template {
        key: "annex",
        network: Network::Tri400N,
        diffs: Diffs::Standard,
        to_verify: false,
        circuits: &[
            surface(
                "lighting_garage",
                1,
                16,
                15,
                &[("fluorescent", 1, 2), ("light", 1, 1)],
            ),
            surface("lighting_outdoor", 1, 16, 15, &[("wall_light", 1, 2)]),
            surface("sockets_garage", 1, 20, 25, &[("socket", 4, 1)]),
            // On its own circuit: the model does not know the motor's power, and from 2600 W it needs one (5.2.1.2).
            surface("garage_door", 1, 16, 15, &[("motor", 1, 1)]),
        ],
    },
    Template {
        key: "charger",
        network: Network::Tri400N,
        diffs: Diffs::ChargerHead,
        to_verify: false,
        circuits: &[tri("charger", 0, 16, 25, &[("charger", 1, 1)])],
    },
    // The photovoltaic passages of Livre 1 have not been read yet (`docs/01-domaine-rgie.md` §9, point 3).
    Template {
        key: "solar",
        network: Network::Tri400N,
        diffs: Diffs::HeadOnly,
        to_verify: true,
        circuits: &[tri(
            "inverter",
            0,
            16,
            25,
            &[("inverter", 1, 1), ("solar_panels", 1, 1)],
        )],
    },
];

/// Appliances that a template plugs into a single socket of their own, on their branch: one point, the socket and
/// the appliance behind it (demande de l'utilisateur du 14 décembre 2026, like the demonstration project).
pub const PLUGGED: &[&str] = &[
    "oven",
    "dishwasher",
    "washing_machine",
    "dryer",
    "hood",
    "fridge",
    "microwave",
];

/// The example project: the demonstration project of the web, with its fictitious title block (demande de
/// l'utilisateur du 15 décembre 2026, `docs/adr/0036-projet-de-demonstration.md`). One example, everywhere.
pub const EXAMPLE: &str = "example";

/// The demonstration project, as the web opens it.
pub const DEMO: &str = include_str!("../../../ui/src/lib/demo/demo.unifil");

fn template(key: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.key == key)
}

/// Fills a new document with a template's circuits and example position plan. The example is the demonstration
/// project, read like any file; only the date of the new document is kept.
pub fn build(doc: &mut Document, key: &str, texts: &Texts) -> Result<(), CoreError> {
    if key == EXAMPLE {
        let date = std::mem::take(&mut doc.meta.date);
        *doc = crate::file::read(DEMO)?;
        if !date.is_empty() {
            doc.meta.date = date;
        }
        return Ok(());
    }
    let t = template(key).ok_or(CoreError::InvalidValue)?;
    let run = |doc: &mut Document, cmd: Command| apply(doc, &cmd);
    let head = doc
        .differentials
        .iter()
        .find(|d| d.parent.is_none())
        .map(|d| d.id)
        .ok_or(CoreError::UnknownDifferential)?;
    let child = doc
        .differentials
        .iter()
        .find(|d| d.parent.is_some())
        .map(|d| d.id)
        .ok_or(CoreError::UnknownDifferential)?;
    run(doc, Command::SetNetwork { network: t.network })?;
    let mut diffs = vec![head, child];
    match t.diffs {
        Diffs::Standard => {}
        Diffs::TwoBelow => {
            run(
                doc,
                Command::AddDifferential {
                    parent: Some(head),
                    board: None,
                },
            )?;
            diffs.push(
                doc.differentials
                    .last()
                    .map(|d| d.id)
                    .ok_or(CoreError::UnknownDifferential)?,
            );
        }
        Diffs::HeadOnly | Diffs::ChargerHead => {
            run(
                doc,
                Command::RemoveDifferential {
                    differential: child,
                },
            )?;
            diffs.truncate(1);
            if t.diffs == Diffs::ChargerHead {
                run(
                    doc,
                    Command::SetDifferential {
                        differential: head,
                        sensitivity_ma: 30,
                        kind: DifferentialType::B,
                        rating_a: 40,
                    },
                )?;
            }
        }
    }
    for circuit in t.circuits {
        let diff = *diffs
            .get(circuit.diff)
            .ok_or(CoreError::UnknownDifferential)?;
        run(doc, Command::AddCircuit { differential: diff })?;
        let id = doc
            .circuits
            .last()
            .map(|c| c.id)
            .ok_or(CoreError::UnknownCircuit)?;
        run(
            doc,
            Command::RenameCircuit {
                circuit: id,
                name: tr(texts, &format!("template.circuit.{}", circuit.name), &[]),
            },
        )?;
        run(
            doc,
            Command::SetBreaker {
                circuit: id,
                amps: circuit.breaker,
            },
        )?;
        run(
            doc,
            Command::SetSection {
                circuit: id,
                section_x10: circuit.section_x10,
            },
        )?;
        if circuit.three_phase {
            run(
                doc,
                Command::SetThreePhase {
                    circuit: id,
                    on: true,
                },
            )?;
        }
        if let Some(laying) = circuit.laying {
            run(
                doc,
                Command::SetLaying {
                    circuit: id,
                    laying: laying.into(),
                },
            )?;
        }
        for (kind, n, quantity) in circuit.points {
            for _ in 0..*n {
                // Each point on a branch of its own; a light with its switch before it, a plugged appliance with its socket.
                run(
                    doc,
                    Command::AddBranch {
                        circuit: id,
                        kind: (*kind).into(),
                    },
                )?;
                let branch = doc
                    .circuits
                    .last()
                    .and_then(|c| c.branches.last())
                    .map(|b| b.id)
                    .ok_or(CoreError::UnknownBranch)?;
                let point = doc
                    .branch(branch)
                    .and_then(|b| b.items.last())
                    .map(|p| p.id)
                    .ok_or(CoreError::UnknownPoint)?;
                if PLUGGED.contains(kind) {
                    run(
                        doc,
                        Command::InsertItem {
                            branch,
                            kind: "socket".into(),
                            at: 0,
                        },
                    )?;
                }
                if catalog::kind(kind).is_some_and(|k| k.light) {
                    run(
                        doc,
                        Command::InsertItem {
                            branch,
                            kind: "control_switch".into(),
                            at: 0,
                        },
                    )?;
                }
                if *quantity > 1 {
                    run(
                        doc,
                        Command::SetQuantity {
                            point,
                            quantity: *quantity,
                        },
                    )?;
                }
            }
        }
    }
    plan::build(doc, t.key, texts)?;
    Ok(())
}

/// The built-in templates, then the personal ones in the order the shell gave them.
pub fn infos(personal: &[Stored]) -> Vec<Info> {
    let points = |doc: &Document| doc.circuits.iter().map(|c| c.loads().count() as u32).sum();
    // The example first, then the templates.
    let keys =
        std::iter::once((EXAMPLE, false)).chain(TEMPLATES.iter().map(|t| (t.key, t.to_verify)));
    let builtin = keys.map(|(key, to_verify)| {
        let mut doc = Document::new();
        let _ = build(&mut doc, key, &Texts::new());
        Info {
            key: key.to_string(),
            to_verify,
            circuits: doc.circuits.len(),
            points: points(&doc),
            personal: None,
        }
    });
    let personal =
        personal
            .iter()
            .take(MAX_PERSONAL)
            .map(|s| match crate::file::read_template(&s.file) {
                Ok((name, doc)) => {
                    let findings: Vec<_> = crate::rules::check(&doc)
                        .into_iter()
                        .filter(|f| !crate::rules::of_the_dossier(f.code))
                        .collect();
                    let errors = findings
                        .iter()
                        .filter(|f| f.severity == crate::rules::Severity::Error)
                        .count() as u32;
                    Info {
                        key: s.id.clone(),
                        to_verify: false,
                        circuits: doc.circuits.len(),
                        points: points(&doc),
                        personal: Some(Personal {
                            name,
                            errors,
                            warnings: findings.len() as u32 - errors,
                            error: None,
                        }),
                    }
                }
                Err(e) => Info {
                    key: s.id.clone(),
                    to_verify: false,
                    circuits: 0,
                    points: 0,
                    personal: Some(Personal {
                        name: String::new(),
                        errors: 0,
                        warnings: 0,
                        error: Some(e),
                    }),
                },
            });
    builtin.chain(personal).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Role;
    use crate::rules::check;

    /// One point per branch where nothing switches them (demande de l'utilisateur du 14 décembre 2026): a box of
    /// sockets, a socket with the appliance plugged into it, a heater (behind its junction box), never several in a
    /// row. A control may still switch several lights on its branch.
    #[test]
    fn templates_and_the_demonstration_chain_no_points_on_a_branch() {
        let texts = Texts::new();
        let mut docs: Vec<(String, Document)> = TEMPLATES
            .iter()
            .map(|t| {
                let mut doc = Document::new();
                build(&mut doc, t.key, &texts).unwrap();
                (t.key.to_string(), doc)
            })
            .collect();
        docs.push((
            "demo".into(),
            crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap(),
        ));
        for (key, doc) in &docs {
            for c in &doc.circuits {
                for b in &c.branches {
                    let roles = b.roles();
                    if roles.contains(&Role::Control) {
                        continue;
                    }
                    let loads = b
                        .items
                        .iter()
                        .zip(&roles)
                        .filter(|(p, r)| {
                            **r == Role::Load
                                && !crate::catalog::kind(&p.kind).is_some_and(|k| k.passive)
                        })
                        .count();
                    assert!(
                        loads <= 1,
                        "{key}: {} has {loads} points on one branch",
                        c.name
                    );
                }
            }
            for c in &doc.circuits {
                for b in &c.branches {
                    for (i, p) in b.items.iter().enumerate() {
                        if key != "demo" && PLUGGED.contains(&p.kind.as_str()) {
                            assert!(
                                matches!(b.roles()[i], Role::Plugged { .. }),
                                "{key}: {} not plugged",
                                p.kind
                            );
                        }
                    }
                }
            }
        }
    }

    /// The fridge has a circuit of its own, and in the demonstration the freezer too (demande de l'utilisateur du
    /// 15 décembre 2026): good practice, not a rule of 5.2.1.2.
    #[test]
    fn the_fridge_and_the_freezer_each_have_a_circuit_of_their_own() {
        let texts = Texts::new();
        let mut docs: Vec<(String, Document)> = TEMPLATES
            .iter()
            .map(|t| {
                let mut doc = Document::new();
                build(&mut doc, t.key, &texts).unwrap();
                (t.key.to_string(), doc)
            })
            .collect();
        let demo = crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        docs.push(("demo".into(), demo));
        for (key, doc) in &docs {
            for c in &doc.circuits {
                let kinds: Vec<&str> = c
                    .branches
                    .iter()
                    .flat_map(|b| &b.items)
                    .filter(|p| p.kind != "socket")
                    .map(|p| p.kind.as_str())
                    .collect();
                for cold in ["fridge", "freezer"] {
                    if kinds.contains(&cold) {
                        assert_eq!(kinds, [cold], "{key}: {}", c.name);
                    }
                }
            }
        }
        let (_, demo) = docs.last().unwrap();
        assert!(demo
            .circuits
            .iter()
            .flat_map(|c| &c.branches)
            .flat_map(|b| &b.items)
            .any(|p| p.kind == "fridge" && p.note.contains("américain")));
    }

    #[test]
    fn every_template_builds_and_breaks_no_rule() {
        // The example is the demonstration file, checked by `the_web_demonstration_project_opens_and_names_no_one`.
        for t in TEMPLATES.iter().map(|t| t.key) {
            let mut doc = Document::new();
            doc.meta.date = String::from("2026-11-11");
            build(&mut doc, t, &Texts::new()).unwrap_or_else(|e| panic!("{t}: {e:?}"));
            assert!(!doc.circuits.is_empty(), "{t}");
            // Warnings too: a starting point should not show "à vérifier" before the user has drawn anything.
            let findings: Vec<_> = check(&doc)
                .into_iter()
                .filter(|f| !crate::rules::of_the_dossier(f.code))
                .collect();
            assert!(findings.is_empty(), "{t}: {findings:?}");
            assert!(
                !check(&doc).iter().any(|f| f.code == "points_to_place"),
                "{t}: every symbol should be placed on the example plan"
            );
            assert_eq!(crate::plan::remaining(&doc), 0, "{t}");
            assert!(crate::file::validate(&doc).is_ok(), "{t}");
        }
    }

    #[test]
    fn the_example_is_the_demonstration_project_with_the_date_of_the_day() {
        let demo = crate::file::read(DEMO).unwrap();
        let mut doc = Document::new();
        doc.meta.date = String::from("2026-12-15");
        build(&mut doc, EXAMPLE, &Texts::new()).unwrap();
        assert_eq!(doc.meta.date, "2026-12-15");
        doc.meta.date = demo.meta.date.clone();
        assert_eq!(doc, demo);
        // No date given: the demonstration's own.
        let mut undated = Document::new();
        build(&mut undated, EXAMPLE, &Texts::new()).unwrap();
        assert_eq!(undated, demo);
    }

    #[test]
    fn every_template_has_a_readable_example_plan_and_prints_in_the_dossier() {
        let mut texts = Texts::new();
        for (k, v) in [
            ("floor.default", "Rez-de-chaussée"),
            ("floor.preset.upstairs", "Étage"),
            ("template.room.living", "Séjour"),
            ("template.room.kitchen", "Cuisine"),
            ("template.room.hall", "Hall"),
            ("template.room.utility", "Buanderie"),
            ("template.room.garage", "Garage"),
            ("template.room.landing", "Palier"),
            ("template.room.bathroom", "Salle de bain"),
            ("template.room.bedroom1", "Chambre 1"),
            ("template.room.bedroom2", "Chambre 2"),
            ("template.room.bedroom3", "Chambre 3"),
            ("template.room.technical", "Local technique"),
            ("template.room.roof", "Toiture"),
            ("dossier.plan", "Plan de position"),
            ("dossier.scale", "Échelle 1 : {n}"),
        ] {
            texts.insert(k.into(), v.into());
        }
        // The example is placed by hand (the demonstration file): its labels are checked by
        // `the_demonstration_plan_has_no_labels_on_one_another`, not by the spacing of these drawn plans.
        for key in TEMPLATES.iter().map(|t| t.key) {
            let mut doc = Document::new();
            doc.meta.date = String::from("2026-12-13");
            build(&mut doc, key, &texts).unwrap_or_else(|e| panic!("{key}: {e:?}"));
            let expected_floors = if key == "house" { 2 } else { 1 };
            assert_eq!(doc.floors.len(), expected_floors, "{key}");
            for floor in &doc.floors {
                assert!(!floor.walls.is_empty(), "{key}: walls");
                assert!(!floor.rooms.is_empty(), "{key}: rooms");
                assert!(!floor.openings.is_empty(), "{key}: openings");
                assert!(!floor.placements.is_empty(), "{key}: placements");
                for r in &floor.rooms {
                    assert!(
                        !r.name.starts_with("template.room."),
                        "{key}: untranslated room key {}",
                        r.name
                    );
                }
                // Every piece of furniture stays inside the level's wall outline.
                let wx0 = floor.walls.iter().flat_map(|w| [w.x1, w.x2]).min().unwrap() as f32;
                let wx1 = floor.walls.iter().flat_map(|w| [w.x1, w.x2]).max().unwrap() as f32;
                let wy0 = floor.walls.iter().flat_map(|w| [w.y1, w.y2]).min().unwrap() as f32;
                let wy1 = floor.walls.iter().flat_map(|w| [w.y1, w.y2]).max().unwrap() as f32;
                for m in crate::plan::furniture_views(floor) {
                    for [x, y] in m.outline {
                        assert!(
                            x >= wx0 && x <= wx1 && y >= wy0 && y <= wy1,
                            "{key} floor '{}': furniture {} corner ({x:.1},{y:.1}) outside walls ({wx0}..{wx1}, {wy0}..{wy1})",
                            floor.name,
                            m.kind
                        );
                    }
                }
                // Keep symbols clearly separated so labels never pile up on screen or on paper.
                for (i, a) in floor.placements.iter().enumerate() {
                    for b in &floor.placements[i + 1..] {
                        let d = ((a.x - b.x) as f64).hypot((a.y - b.y) as f64);
                        assert!(
                            d >= 45.0,
                            "{key} floor '{}': placements {:?} at ({},{}) and {:?} at ({},{}) overlap ({d:.1} cm)",
                            floor.name,
                            a.what,
                            a.x,
                            a.y,
                            b.what,
                            b.x,
                            b.y
                        );
                    }
                }
            }
            if expected_floors == 2 {
                assert_eq!(doc.floors[1].name, "Étage");
            }
            // The dossier includes one plan sheet per level and writes a valid PDF.
            let labels = crate::labels::compute(&doc);
            let pages = crate::layout::printed(&doc, &labels);
            let rows = crate::listing::rows(&doc, &labels);
            let sheets = crate::dossier::sheets(&doc, &pages, &rows, &texts);
            let plan_sheets = sheets
                .iter()
                .filter(|s| {
                    s.items.iter().any(|i| {
                        matches!(i, crate::dossier::Item::Text { text, .. } if text.starts_with("Plan de position"))
                    })
                })
                .count();
            assert_eq!(
                plan_sheets, expected_floors,
                "{key}: plan sheets in dossier"
            );
            let pdf = crate::pdf::document(
                &sheets,
                &pages,
                &texts,
                false,
                key,
                &std::collections::BTreeMap::new(),
            );
            assert!(pdf.starts_with("%PDF-1.4"), "{key}: pdf");
        }
    }

    #[test]
    fn personal_templates_follow_the_built_in_ones_with_their_findings() {
        let mut doc = Document::new();
        build(&mut doc, "renovation", &Texts::new()).unwrap();
        let good = crate::file::write_template(&doc, "Cuisine Dupont").unwrap();
        doc.circuits[0].breaker_a = 32; // above table 4.11 for 1.5 mm²: an error to correct
        let wrong = crate::file::write_template(&doc, "À revoir").unwrap();
        let stored = [
            Stored {
                id: "a".into(),
                file: good,
            },
            Stored {
                id: "b".into(),
                file: wrong,
            },
            Stored {
                id: "c".into(),
                file: "{}".into(),
            },
        ];
        let list = infos(&stored);
        // The example, the templates, then the personal ones.
        let n = TEMPLATES.len() + 1;
        assert_eq!(list.len(), n + 3);
        assert_eq!(list[0].key, EXAMPLE);
        assert!(list[..n].iter().all(|i| i.personal.is_none()));
        let [a, b, c] = [&list[n], &list[n + 1], &list[n + 2]];
        let pa = a.personal.as_ref().unwrap();
        assert_eq!(
            (a.key.as_str(), pa.name.as_str(), pa.errors, a.circuits),
            ("a", "Cuisine Dupont", 0, doc.circuits.len())
        );
        assert!(b.personal.as_ref().unwrap().errors > 0);
        let pc = c.personal.as_ref().unwrap();
        assert_eq!(
            (pc.error.clone(), c.circuits),
            (Some(CoreError::NotAProject), 0)
        );
    }
}
