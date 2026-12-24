use super::*;
use crate::{file, labels, layout, rules};

type DocumentEdit = Box<dyn Fn(&mut Document)>;

fn run(doc: &mut Document, cmd: Command) {
    apply(doc, &cmd).unwrap_or_else(|e| panic!("{cmd:?}: {e:?}"));
}

/// The 30 mA differential of the main board of a new document.
fn child(doc: &Document) -> Id {
    doc.differentials[1].id
}

fn child_of_new() -> Id {
    child(&Document::new())
}

fn circuit(doc: &mut Document, holder: Id, kind: Option<&str>) -> Id {
    run(
        doc,
        Command::AddCircuit {
            differential: holder,
        },
    );
    let id = doc.circuits.last().unwrap().id;
    if let Some(kind) = kind {
        run(
            doc,
            Command::AddBranch {
                circuit: id,
                kind: kind.into(),
            },
        );
    }
    id
}

/// A feed on `holder` and the sub-board it feeds.
fn sub_board(doc: &mut Document, holder: Id, name: &str) -> (Id, Id) {
    let feed = circuit(doc, holder, None);
    run(
        doc,
        Command::SetSection {
            circuit: feed,
            section_x10: 100,
        },
    );
    run(
        doc,
        Command::SetBreaker {
            circuit: feed,
            amps: 40,
        },
    );
    run(
        doc,
        Command::AddBoard {
            circuit: feed,
            name: name.into(),
        },
    );
    (feed, doc.boards.last().unwrap().id)
}

/// The branch holding `point`.
fn branch(doc: &Document, point: Id) -> Id {
    doc.branch_of(point).unwrap().id
}

/// The branches of circuit `c`, each as the identifiers of its elements.
fn shape(doc: &Document, c: Id) -> Vec<Vec<Id>> {
    doc.circuit(c)
        .unwrap()
        .branches
        .iter()
        .map(|b| b.items.iter().map(|p| p.id).collect())
        .collect()
}

fn codes(doc: &Document) -> Vec<&'static str> {
    rules::check(doc)
        .into_iter()
        .filter(|f| !rules::of_the_dossier(f.code))
        .map(|f| f.code)
        .collect()
}

#[test]
fn a_feed_carries_its_board_and_nothing_else() {
    let mut doc = Document::new();
    let d = child(&doc);
    let busy = circuit(&mut doc, d, Some("socket"));
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddBoard {
                circuit: busy,
                name: "Garage".into()
            }
        ),
        Err(CoreError::BoardInUse)
    );
    let (feed, board) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: feed,
                kind: "socket".into()
            }
        ),
        Err(CoreError::BoardInUse)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddBoard {
                circuit: feed,
                name: "Atelier".into()
            }
        ),
        Err(CoreError::BoardInUse)
    );
    assert_eq!(
        apply(&mut doc, &Command::RemoveCircuit { circuit: feed }),
        Err(CoreError::BoardInUse)
    );
    let other = circuit(&mut doc, d, None);
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddBoard {
                circuit: other,
                name: "garage".into()
            }
        ),
        Err(CoreError::InvalidValue),
        "names are told apart"
    );
    // A circuit hangs right on the sub-board's feed; the sub-board can only go once empty.
    let c = circuit(&mut doc, board, Some("socket"));
    assert_eq!(doc.board_of(doc.circuit(c).unwrap()), Some(board));
    assert_eq!(
        apply(&mut doc, &Command::RemoveBoard { board }),
        Err(CoreError::BoardInUse)
    );
    run(&mut doc, Command::RemoveCircuit { circuit: c });
    run(&mut doc, Command::RemoveBoard { board });
    assert!(doc.fed_board(feed).is_none());
    let main = doc.main_board();
    assert_eq!(
        apply(&mut doc, &Command::RemoveBoard { board: main }),
        Err(CoreError::BoardInUse)
    );
    assert_eq!(
        apply(&mut doc, &Command::AddCircuit { differential: main }),
        Err(CoreError::UnknownDifferential),
        "nothing before the general differential"
    );
}

#[test]
fn boards_nest_three_levels_deep_at_most() {
    let mut doc = Document::new();
    let (_, b1) = sub_board(&mut doc, child_of_new(), "TD1");
    let (_, b2) = sub_board(&mut doc, b1, "TD2");
    let (_, b3) = sub_board(&mut doc, b2, "TD3");
    let feed = circuit(&mut doc, b3, None);
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddBoard {
                circuit: feed,
                name: "TD4".into()
            }
        ),
        Err(CoreError::TooManyBoards)
    );
    assert_eq!(doc.board_depth(b3), 3);
}

#[test]
fn one_sequence_of_letters_for_the_whole_installation() {
    let mut doc = Document::new();
    let d = child(&doc);
    let a = circuit(&mut doc, d, Some("socket"));
    let (feed, board) = sub_board(&mut doc, d, "Garage");
    let c = circuit(&mut doc, d, Some("light"));
    let in_sub = circuit(&mut doc, board, Some("socket"));
    let l = labels::compute(&doc);
    // Main board first, in drawing order (the feed takes a letter), then the sub-board.
    let letters: Vec<&str> = [a, feed, c, in_sub]
        .iter()
        .map(|id| l.circuits[id].as_str())
        .collect();
    assert_eq!(letters, ["A", "B", "C", "D"]);
    assert_eq!(l.boards[&board], "Garage");
}

#[test]
fn a_reference_house_with_four_sub_boards_on_three_levels() {
    // The structure of the real plan studied in docs/07-releve-trikker.md, section 8.
    let mut doc = Document::new();
    run(
        &mut doc,
        Command::SetNetwork {
            network: Network::Tri230,
        },
    );
    let d = child(&doc);
    circuit(&mut doc, d, Some("socket"));
    let (_, garage) = sub_board(&mut doc, d, "Garage");
    let (_, attic) = sub_board(&mut doc, d, "Grenier");
    let (_, workshop) = sub_board(&mut doc, garage, "Atelier");
    let (_, pool) = sub_board(&mut doc, workshop, "Piscine");
    for b in [garage, attic, workshop, pool] {
        circuit(&mut doc, b, Some("socket"));
    }
    let order: Vec<&str> = doc
        .ordered_boards()
        .iter()
        .map(|b| b.name.as_str())
        .collect();
    assert_eq!(
        order,
        ["", "Garage", "Atelier", "Piscine", "Grenier"],
        "depth first, in the order of the feeds"
    );
    file::validate(&doc).unwrap();
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    // Each board on a sheet of its own.
    assert_eq!(layout::sheets(&doc).len(), 5);
}

#[test]
fn a_sub_board_is_covered_by_the_differentials_upstream() {
    let mut doc = Document::new();
    let (head, d) = (doc.differentials[0].id, child(&doc));
    let (_, behind_30) = sub_board(&mut doc, d, "Garage");
    circuit(&mut doc, behind_30, Some("socket"));
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    // Behind the 300 mA alone, sockets need a 30 mA in the sub-board.
    let (_, behind_300) = sub_board(&mut doc, head, "Grenier");
    let bare = circuit(&mut doc, behind_300, Some("socket"));
    assert!(rules::check(&doc)
        .iter()
        .any(|f| f.code == "needs_30ma" && f.circuit == Some(bare)));
    run(&mut doc, Command::RemoveCircuit { circuit: bare });
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: Some(behind_300),
        },
    );
    let sub_30 = doc.differentials.last().unwrap();
    assert_eq!((sub_30.sensitivity_ma, sub_30.board), (30, behind_300));
    let sub_30 = sub_30.id;
    // A low rating at the head of a sub-board is not the head of the installation (5.3.5.3 a).
    run(
        &mut doc,
        Command::SetDifferential {
            differential: sub_30,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 25,
        },
    );
    circuit(&mut doc, sub_30, Some("socket"));
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
}

/// A house of a real project: the 300 mA head, a sub-board for the floor with a 30 mA at its head, and under it
/// a sub-board for the bathroom with a 10 mA at its head. Three levels of residual current devices, through
/// sub-boards.
#[test]
fn three_levels_of_differentials_go_through_sub_boards() {
    let mut doc = Document::new();
    let head = doc.differentials[0].id;
    let (_, floor) = sub_board(&mut doc, head, "Étage");
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: Some(floor),
        },
    );
    let d30 = doc.differentials.last().unwrap().id;
    circuit(&mut doc, d30, Some("socket"));
    let (_, bath) = sub_board(&mut doc, d30, "Salle de bain");
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: Some(bath),
        },
    );
    let d10 = doc.differentials.last().unwrap().id;
    run(
        &mut doc,
        Command::SetDifferential {
            differential: d10,
            sensitivity_ma: 10,
            kind: DifferentialType::A,
            rating_a: 40,
        },
    );
    let bath_sockets = circuit(&mut doc, d10, Some("socket"));
    let ups: Vec<u32> = doc
        .upstream(doc.circuit(bath_sockets).unwrap())
        .iter()
        .map(|d| d.sensitivity_ma)
        .collect();
    assert_eq!(ups, vec![10, 30, 300]);
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
}

#[test]
fn a_differential_takes_a_name_but_never_a_lone_capital() {
    let mut doc = Document::new();
    let d = child(&doc);
    run(
        &mut doc,
        Command::RenameDifferential {
            differential: d,
            name: "  RDC ".into(),
        },
    );
    assert_eq!(doc.differential(d).unwrap().name, "RDC");
    for bad in ["B", "x".repeat(41).as_str(), "RDC\nétage"] {
        assert_eq!(
            apply(
                &mut doc,
                &Command::RenameDifferential {
                    differential: d,
                    name: bad.into()
                }
            ),
            Err(CoreError::InvalidValue),
            "{bad}"
        );
    }
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    assert!(scene.texts.iter().any(|t| t.text == "RDC"), "written by it");
    let back = file::read(&file::write(&doc)).unwrap();
    assert_eq!(back.differential(d).unwrap().name, "RDC");
    run(
        &mut doc,
        Command::RenameDifferential {
            differential: d,
            name: String::new(),
        },
    );
    assert!(
        serde_json::to_value(doc.differential(d).unwrap())
            .unwrap()
            .get("name")
            .is_none(),
        "not written while empty"
    );
}

#[test]
fn a_conduit_material_needs_a_cable_in_a_conduit_and_goes_before_the_cable() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("socket"));
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetConduit {
                circuit: c,
                conduit: Some("icta".into())
            }
        ),
        Err(CoreError::InvalidValue),
        "embedded, not in a conduit"
    );
    run(
        &mut doc,
        Command::SetInConduit {
            circuit: c,
            on: true,
        },
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetConduit {
                circuit: c,
                conduit: Some("pvc".into())
            }
        ),
        Err(CoreError::InvalidValue)
    );
    run(
        &mut doc,
        Command::SetConduit {
            circuit: c,
            conduit: Some("icta".into()),
        },
    );
    run(
        &mut doc,
        Command::SetFireClass {
            circuit: c,
            fire_class: Some("Cca".into()),
        },
    );
    assert_eq!(
        layout::cable_text(&doc, doc.circuit(c).unwrap()),
        "ICTA - XVB 3G2,5 Cca"
    );
    run(
        &mut doc,
        Command::SetConduit {
            circuit: c,
            conduit: Some("rigid".into()),
        },
    );
    assert!(
        layout::unifilaire(&doc, &labels::compute(&doc))
            .legend
            .contains(&"conduit_rigid".to_string()),
        "RIG explained"
    );
    run(
        &mut doc,
        Command::SetInConduit {
            circuit: c,
            on: false,
        },
    );
    assert_eq!(
        doc.circuit(c).unwrap().conduit,
        None,
        "out of a conduit, no material"
    );
}

#[test]
fn any_laying_but_overhead_can_be_in_a_conduit() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("socket"));
    for laying in ["embedded", "surface", "buried"] {
        run(
            &mut doc,
            Command::SetLaying {
                circuit: c,
                laying: laying.into(),
            },
        );
        run(
            &mut doc,
            Command::SetInConduit {
                circuit: c,
                on: true,
            },
        );
        let got = doc.circuit(c).unwrap();
        assert_eq!(
            (got.laying.as_str(), got.in_conduit),
            (laying, true),
            "the laying stays, the conduit is added"
        );
        // Only C8 is of table 2.23; the laying's marks with the circle of C4 are explained in the legend.
        let legend = layout::unifilaire(&doc, &labels::compute(&doc)).legend;
        assert_eq!(
            legend.iter().any(|k| k.starts_with("laying_")),
            laying != "embedded",
            "{laying}"
        );
    }
    run(
        &mut doc,
        Command::SetConduit {
            circuit: c,
            conduit: Some("rigid".into()),
        },
    );
    // Overhead: never in a conduit; choosing it takes the conduit and its material away.
    run(
        &mut doc,
        Command::SetLaying {
            circuit: c,
            laying: "overhead".into(),
        },
    );
    let got = doc.circuit(c).unwrap();
    assert_eq!((got.in_conduit, got.conduit.as_deref()), (false, None));
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetInConduit {
                circuit: c,
                on: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert!(!segment_ok(&Segment {
        in_conduit: true,
        laying: "overhead".into(),
        ..segment("XVB", 25)
    }));
    assert!(segment_ok(&Segment {
        in_conduit: true,
        laying: "buried".into(),
        ..segment("XVB", 25)
    }));
}

#[test]
fn a_light_takes_a_colour_and_a_strength_that_change_nothing_on_paper() {
    use crate::model::{LampStrength, LampTint};
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("spot"));
    let s = circuit(&mut doc, child_of_new(), Some("socket"));
    let p = doc.circuit(c).unwrap().points()[0].id;
    let socket = doc.circuit(s).unwrap().points()[0].id;
    let set = |point, tint, strength| Command::SetLamp {
        point,
        tint,
        strength,
    };
    let before = doc.clone();
    let scene =
        |d: &Document| serde_json::to_string(&layout::unifilaire(d, &labels::compute(d))).unwrap();
    run(
        &mut doc,
        set(p, Some(LampTint::Neutral), Some(LampStrength::Strong)),
    );
    let now = doc.point(p).unwrap();
    assert_eq!(
        (now.tint, now.strength),
        (Some(LampTint::Neutral), Some(LampStrength::Strong))
    );
    assert_eq!(scene(&doc), scene(&before));
    assert_eq!(
        crate::rules::check(&doc).len(),
        crate::rules::check(&before).len()
    );
    run(&mut doc, set(p, None, None));
    assert_eq!(doc, before);
    assert_eq!(
        apply(&mut doc, &set(socket, Some(LampTint::Warm), None)),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn a_light_can_be_waterproof_and_is_then_explained_in_the_legend() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("spot"));
    let p = doc.circuit(c).unwrap().points()[0].id;
    run(
        &mut doc,
        Command::SetSocketOption {
            point: p,
            option: "waterproof".into(),
            on: true,
        },
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSocketOption {
                point: p,
                option: "earth".into(),
                on: false
            }
        ),
        Err(CoreError::InvalidValue),
        "only waterproof"
    );
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    assert!(scene
        .symbols
        .iter()
        .any(|s| s.kind == "spot" && s.opts == "w"));
    assert!(scene.legend.contains(&"spot:w".to_string()));
    assert!(crate::symbols::for_document(&doc)
        .get("spot:w")
        .is_some_and(|d| d.contains(">h</text>")));
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // A switch cannot be waterproof.
    let s = circuit(&mut doc, child_of_new(), Some("control_switch"));
    let sw = doc.circuit(s).unwrap().branches[0].items[0].id;
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSocketOption {
                point: sw,
                option: "waterproof".into(),
                on: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn the_bipolar_dimmer_and_the_beacon_are_in_the_catalogue() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("beacon"));
    let b = doc.circuit(c).unwrap().branches[0].id;
    run(
        &mut doc,
        Command::InsertItem {
            branch: b,
            kind: "control_dimmer_bipolar".into(),
            at: 0,
        },
    );
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    assert!(scene.legend.contains(&"control_dimmer_bipolar".to_string()));
    assert!(
        !scene.legend.contains(&"beacon".to_string()),
        "a light point (G1) with its word"
    );
    assert!(scene.texts.iter().any(|t| t.key == Some("mention.beacon")));
    assert!(
        !codes(&doc).contains(&"light_without_switch"),
        "{:?}",
        codes(&doc)
    );
}

#[test]
fn eight_final_circuits_per_30ma_count_those_of_sub_boards() {
    let build = |in_sub: usize, own_30: bool| {
        let mut doc = Document::new();
        let d = child(&doc);
        for _ in 0..5 {
            circuit(&mut doc, d, Some("socket"));
        }
        let (_, board) = sub_board(&mut doc, d, "Garage");
        let holder = if own_30 {
            run(
                &mut doc,
                Command::AddDifferential {
                    parent: None,
                    board: Some(board),
                },
            );
            doc.differentials.last().unwrap().id
        } else {
            board
        };
        for _ in 0..in_sub {
            circuit(&mut doc, holder, Some("socket"));
        }
        rules::check(&doc)
            .into_iter()
            .filter(|f| f.differential == Some(d))
            .map(|f| (f.code, f.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        build(3, false),
        [],
        "5 + 3: the feed is not a final circuit"
    );
    assert_eq!(build(4, false), [("too_many_circuits", 9)]);
    assert_eq!(
        build(6, true),
        [("too_many_circuits_downstream", 11)],
        "an open question: a warning"
    );
}

#[test]
fn a_feed_is_checked_against_its_cable_and_the_board_against_its_feed() {
    let mut doc = Document::new();
    let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
    run(
        &mut doc,
        Command::SetSection {
            circuit: feed,
            section_x10: 60,
        },
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: feed,
            amps: 50,
        },
    );
    assert!(rules::check(&doc)
        .iter()
        .any(|f| f.code == "breaker_too_high" && f.circuit == Some(feed) && f.limit == 40));
    run(
        &mut doc,
        Command::SetSection {
            circuit: feed,
            section_x10: 160,
        },
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: feed,
            amps: 80,
        },
    );
    assert!(
        !codes(&doc).contains(&"breaker_too_high"),
        "16 mm², 80 A: the limit"
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: feed,
            amps: 25,
        },
    );
    let c = circuit(&mut doc, board, Some("socket"));
    run(
        &mut doc,
        Command::SetSection {
            circuit: c,
            section_x10: 60,
        },
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: c,
            amps: 32,
        },
    );
    let advice = rules::check(&doc)
        .into_iter()
        .find(|f| f.code == "breaker_above_feed")
        .unwrap();
    assert_eq!(
        (advice.severity, advice.value, advice.limit, advice.verified),
        (rules::Severity::Warning, 32, 25, false)
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: c,
            amps: 25,
        },
    );
    assert!(
        !codes(&doc).contains(&"breaker_above_feed"),
        "equal ratings: nothing to say"
    );
}

#[test]
fn a_charging_point_keeps_its_30ma_to_itself_across_boards() {
    let mut doc = Document::new();
    let d = child(&doc);
    let (_, board) = sub_board(&mut doc, d, "Garage");
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: Some(board),
        },
    );
    let own = doc.differentials.last().unwrap().id;
    run(
        &mut doc,
        Command::SetDifferential {
            differential: own,
            sensitivity_ma: 30,
            kind: DifferentialType::B,
            rating_a: 40,
        },
    );
    let charger = circuit(&mut doc, own, Some("charger"));
    circuit(&mut doc, d, Some("socket"));
    assert!(
        !codes(&doc).contains(&"charger_own_differential"),
        "its own 30 mA in the sub-board"
    );
    // Right on the feed, its nearest 30 mA is the main board's, which protects another circuit.
    run(&mut doc, Command::RemoveCircuit { circuit: charger });
    circuit(&mut doc, board, Some("charger"));
    assert!(codes(&doc).contains(&"charger_own_differential"));
}

#[test]
fn printed_sheets_send_from_the_feed_to_its_board_and_back() {
    let mut doc = Document::new();
    let d = child(&doc);
    circuit(&mut doc, d, Some("socket"));
    let (feed, board) = sub_board(&mut doc, d, "Garage");
    circuit(&mut doc, board, Some("socket"));
    let l = labels::compute(&doc);
    let pages = layout::printed(&doc, &l);
    assert_eq!(pages.len(), 2);
    let refs = |p: &layout::Scene| {
        p.texts
            .iter()
            .filter_map(|t| t.page_ref.clone())
            .collect::<Vec<_>>()
    };
    assert!(refs(&pages[0])
        .iter()
        .any(|r| r.key == Some("ref.board") && r.page == 2 && r.detail == "Garage"));
    assert!(refs(&pages[1])
        .iter()
        .any(|r| r.key == Some("ref.feed") && r.page == 1 && r.detail == l.circuits[&feed]));
    assert!(
        pages[1].symbols.iter().all(|s| s.kind != "meter"),
        "the meter is on the main board's sheet"
    );
    // While editing, both boards follow each other, each with its "+" on its supply line.
    let scene = layout::unifilaire(&doc, &l);
    assert!(scene
        .plus
        .iter()
        .any(|p| p.target.t == "board" && p.target.id == board && p.y == 30.0));
    assert!(scene.plus.iter().any(|p| p.target.t == "meter"));
}

#[test]
fn the_supply_cable_is_written_and_checked() {
    let mut doc = Document::new();
    assert_eq!(layout::supply_text(&doc), "XVB 4X10");
    let supply = Supply {
        cable: "EXVB".into(),
        section_x10: 160,
        laying: "surface".into(),
        meter_a: Some(40),
        ..Supply::default()
    };
    run(
        &mut doc,
        Command::SetSupply {
            supply: supply.clone(),
        },
    );
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    assert!(
        scene.texts.iter().any(|t| t.text == "EXVB 4X16")
            && scene.texts.iter().any(|t| t.text == "In=40A")
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSupply {
                supply: Supply {
                    section_x10: 15,
                    ..supply
                }
            }
        ),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn the_whole_supply_is_set_at_once_and_checked() {
    let mut doc = Document::new();
    let full = Supply {
        conductors: Some(4),
        fire_class: Some("Cca".into()),
        street: Some(StreetCable {
            cable: "EXVB".into(),
            section_x10: 100,
            conductors: Some(4),
            laying: "buried".into(),
            in_conduit: false,
        }),
        meter_breaking_ka_x10: Some(100),
        meter_a: Some(40),
        earth_ohm_x10: Some(304),
        ..Supply::default()
    };
    run(
        &mut doc,
        Command::SetSupply {
            supply: full.clone(),
        },
    );
    assert_eq!(doc.supply, full);
    let bad = [
        Supply {
            conductors: Some(7),
            ..full.clone()
        },
        Supply {
            fire_class: Some("Xca".into()),
            ..full.clone()
        },
        Supply {
            street: Some(StreetCable {
                cable: "ABC".into(),
                ..full.street.clone().unwrap()
            }),
            ..full.clone()
        },
        Supply {
            street: Some(StreetCable {
                laying: "nowhere".into(),
                ..full.street.clone().unwrap()
            }),
            ..full.clone()
        },
        Supply {
            street: Some(StreetCable {
                section_x10: 15,
                ..full.street.clone().unwrap()
            }),
            ..full.clone()
        },
        Supply {
            laying: "overhead".into(),
            in_conduit: true,
            ..full.clone()
        },
        Supply {
            meter_breaking_ka_x10: Some(45),
            ..full.clone()
        },
        Supply {
            earth_ohm_x10: Some(0),
            ..full.clone()
        },
        Supply {
            earth_ohm_x10: Some(MAX_EARTH_OHM_X10 + 1),
            ..full.clone()
        },
    ];
    for b in bad {
        assert_eq!(
            apply(&mut doc, &Command::SetSupply { supply: b.clone() }),
            Err(CoreError::InvalidValue),
            "{b:?}"
        );
    }
    assert_eq!(doc.supply, full, "a refused value changes nothing");
}

#[test]
fn a_board_tree_no_command_would_produce_is_a_damaged_file() {
    let mut doc = Document::new();
    let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
    let in_sub = circuit(&mut doc, board, Some("socket"));
    let main = doc.main_board();
    let broken: Vec<DocumentEdit> = vec![
        // A feed with points.
        Box::new(move |d| {
            d.circuit_mut(feed)
                .unwrap()
                .push_alone(Point::new(900, "socket"))
        }),
        // The sub-board fed by one of its own circuits.
        Box::new(move |d| d.boards[1].feed = Some(in_sub)),
        // A second main board.
        Box::new(|d| d.boards[1].feed = None),
        // A circuit right on the main board, before the general differential.
        Box::new(move |d| d.circuit_mut(in_sub).unwrap().differential = main),
        // A differential under a parent of another board.
        Box::new(move |d| {
            let parent = d.differentials[0].id;
            d.differentials.push(Differential {
                id: 901,
                sensitivity_ma: 30,
                kind: DifferentialType::A,
                rating_a: 40,
                parent: Some(parent),
                board,
                name: String::new(),
            });
        }),
        // Two boards with the same name.
        Box::new(|d| {
            let mut twin = d.boards[1].clone();
            twin.id = 902;
            twin.feed = d.circuits.first().map(|c| c.id);
            d.boards.push(twin);
        }),
    ];
    for (i, edit) in broken.iter().enumerate() {
        let mut bad = doc.clone();
        bad.next_id = 1_000;
        edit(&mut bad);
        assert_eq!(
            file::validate(&bad),
            Err(CoreError::FileDamaged),
            "case {i}"
        );
    }
}

fn finding(doc: &Document, code: &str) -> Option<rules::Finding> {
    rules::check(doc).into_iter().find(|f| f.code == code)
}

fn segment(cable: &str, section_x10: u32) -> Segment {
    Segment {
        cable: cable.into(),
        section_x10,
        laying: "embedded".into(),
        in_conduit: false,
        length_m: Some(18),
    }
}

#[test]
fn the_breaker_protects_the_smallest_section_of_the_run() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("light"));
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "light".into(),
        },
    );
    let far = doc.circuit(c).unwrap().points()[1].id;
    assert!(
        finding(&doc, "breaker_too_high").is_none(),
        "C20 on 2.5 mm²"
    );
    let far = branch(&doc, far);
    run(
        &mut doc,
        Command::SetSegment {
            branch: far,
            segment: Some(segment("XVB", 15)),
        },
    );
    let f = finding(&doc, "breaker_too_high").unwrap();
    assert_eq!(
        (f.value, f.limit),
        (20, 16),
        "a 1.5 mm² stretch limits the breaker"
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: c,
            amps: 16,
        },
    );
    assert!(
        finding(&doc, "breaker_too_high").is_none(),
        "16 A: the limit"
    );
    // Lighting alone may be 1.5 mm²; a socket on the circuit asks 2.5 mm² on every stretch (table 5.1).
    assert!(finding(&doc, "socket_section_too_small").is_none());
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        },
    );
    assert_eq!(finding(&doc, "socket_section_too_small").unwrap().value, 15);
    run(
        &mut doc,
        Command::SetSegment {
            branch: far,
            segment: None,
        },
    );
    assert!(finding(&doc, "socket_section_too_small").is_none());
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSegment {
                branch: far,
                segment: Some(segment("XYZ", 25))
            }
        ),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn a_combined_breaker_is_the_circuit_s_own_differential() {
    let mut doc = Document::new();
    let head = doc.differentials[0].id;
    let charger = circuit(&mut doc, head, Some("charger"));
    assert!(
        finding(&doc, "charger_own_differential").is_some(),
        "behind the 300 mA alone"
    );
    run(
        &mut doc,
        Command::SetRcbo {
            circuit: charger,
            rcd: Some(Rcd {
                sensitivity_ma: 30,
                kind: DifferentialType::B,
            }),
        },
    );
    assert!(
        finding(&doc, "charger_own_differential").is_none()
            && finding(&doc, "needs_30ma").is_none()
    );
    // It counts for itself, not among the eight of the 30 mA above it.
    let d = child(&doc);
    for _ in 0..8 {
        circuit(&mut doc, d, Some("socket"));
    }
    let own = circuit(&mut doc, d, Some("socket"));
    assert_eq!(finding(&doc, "too_many_circuits").map(|f| f.value), Some(9));
    run(
        &mut doc,
        Command::SetRcbo {
            circuit: own,
            rcd: Some(Rcd {
                sensitivity_ma: 30,
                kind: DifferentialType::A,
            }),
        },
    );
    assert!(finding(&doc, "too_many_circuits").is_none());
    // On the diagram, in the legend and in the list.
    let l = labels::compute(&doc);
    let scene = layout::unifilaire(&doc, &l);
    assert!(
        scene.texts.iter().any(|t| t.text == "Δ0,03A type B")
            && scene.legend.contains(&String::from("rcbo"))
    );
    assert!(crate::listing::rows(&doc, &l)
        .iter()
        .any(|r| r.rcbo && r.sensitivity_ma == 30));
    // One device, one circuit: not on the feed of a sub-board.
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetRcbo {
                circuit: feed,
                rcd: Some(Rcd {
                    sensitivity_ma: 30,
                    kind: DifferentialType::A
                })
            }
        ),
        Err(CoreError::BoardInUse)
    );
}

#[test]
fn every_cable_of_a_dwelling_has_a_protective_conductor() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("light"));
    run(
        &mut doc,
        Command::SetSection {
            circuit: c,
            section_x10: 15,
        },
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: c,
            amps: 16,
        },
    );
    assert_eq!(
        layout::cable_text(&doc, doc.circuit(c).unwrap()),
        "XVB 3G1,5"
    );
    run(
        &mut doc,
        Command::SetProtectiveConductor {
            circuit: c,
            on: false,
        },
    );
    assert_eq!(
        layout::cable_text(&doc, doc.circuit(c).unwrap()),
        "XVB 2X1,5",
        "written without its earth, as 4X10 in figure 3.1"
    );
    let f = finding(&doc, "missing_protective_conductor").unwrap();
    assert_eq!(
        (f.severity, f.reference),
        (rules::Severity::Error, "5.4.3.6")
    );
}

#[test]
fn conductors_fire_class_curve_and_length_are_settings_of_the_cable() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("socket"));
    run(
        &mut doc,
        Command::SetCurve {
            circuit: c,
            curve: Curve::B,
        },
    );
    run(
        &mut doc,
        Command::SetBreakingCapacity {
            circuit: c,
            breaking_ka_x10: 60,
        },
    );
    run(
        &mut doc,
        Command::SetFireClass {
            circuit: c,
            fire_class: Some("Cca".into()),
        },
    );
    run(
        &mut doc,
        Command::SetLength {
            circuit: c,
            length_m: Some(25),
        },
    );
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    assert!(
        scene.texts.iter().any(|t| t.text == "B20")
            && scene.texts.iter().any(|t| t.text == "XVB 3G2,5 Cca")
    );
    assert!(
        scene.texts.iter().all(|t| !t.text.contains("25 m")),
        "the length is not printed"
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetBreakingCapacity {
                circuit: c,
                breaking_ka_x10: 15
            }
        ),
        Err(CoreError::InvalidValue),
        "3 kA at least (5.3.5.5 e)"
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetFireClass {
                circuit: c,
                fire_class: Some("Zca".into())
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetLength {
                circuit: c,
                length_m: Some(0)
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // Fca: only where 5.2.7.1 exempts it.
    run(
        &mut doc,
        Command::SetFireClass {
            circuit: c,
            fire_class: Some("Fca".into()),
        },
    );
    assert!(finding(&doc, "fire_class_fca").is_some());
    run(
        &mut doc,
        Command::SetLaying {
            circuit: c,
            laying: "buried".into(),
        },
    );
    assert!(finding(&doc, "fire_class_fca").is_none());
    // Three-phase with neutral in a 3G cable: fewer conductors than it needs.
    run(
        &mut doc,
        Command::SetThreePhase {
            circuit: c,
            on: true,
        },
    );
    assert!(
        finding(&doc, "conductors_inconsistent").is_none(),
        "after the network: 5G"
    );
    run(
        &mut doc,
        Command::SetConductors {
            circuit: c,
            conductors: Some(3),
        },
    );
    let f = finding(&doc, "conductors_inconsistent").unwrap();
    assert_eq!((f.value, f.limit, f.verified), (3, 5, false));
    // Everything travels in the file.
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn one_switch_for_two_lights_is_one_point_and_placed_once() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
    let sw = point_ids(&doc, c)[0];
    let br = branch(&doc, sw);
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    assert_eq!(
        codes(&doc),
        ["one_lighting_circuit"],
        "a switch and its light: nothing else to say"
    );
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "spot".into(),
        },
    );
    let [_, a1, a2] = point_ids(&doc, c)[..] else {
        panic!()
    };
    let l = labels::compute(&doc);
    // One branch, one point: both lights and their switch carry the same label (the circuit's letter alone).
    assert_eq!(
        (
            l.points[&a1].as_str(),
            l.points[&a2].as_str(),
            l.points[&sw].as_str()
        ),
        ("A", "A", "A")
    );
    // One switch symbol to place, written with the branch's label, on the plan and under the switch.
    assert_eq!(crate::plan::wanted(&doc, Placed::Point { point: sw }), 1);
    let plan = crate::plan::scene(&doc, &l, &doc.floors[0], &Default::default());
    assert!(plan
        .to_place
        .iter()
        .any(|t| t.what == Placed::Point { point: sw }
            && t.label == "A"
            && t.name == "kind.control_switch"));
    assert!(plan
        .to_place
        .iter()
        .any(|t| t.what == Placed::Point { point: a2 }
            && t.mention == Some("mention.spot")
            && t.drawing == "spot"));
    let scene = layout::unifilaire(&doc, &l);
    assert!(scene.texts.iter().any(|t| t.text == "A"));
    assert!(scene.texts.iter().any(|t| t.key == Some("mention.spot")));
    // A control is one symbol, nothing more.
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetQuantity {
                point: sw,
                quantity: 2
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSideBySide {
                point: sw,
                on: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn several_sockets_start_side_by_side_and_lights_do_not() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("socket"));
    let socket = point_ids(&doc, c)[0];
    let quantity = |point, quantity| Command::SetQuantity { point, quantity };
    run(&mut doc, quantity(socket, 4));
    assert!(doc.point(socket).unwrap().side_by_side);
    // Turned off by hand, it stays off when the number changes.
    run(
        &mut doc,
        Command::SetSideBySide {
            point: socket,
            on: false,
        },
    );
    run(&mut doc, quantity(socket, 3));
    assert!(!doc.point(socket).unwrap().side_by_side);

    let c = circuit(&mut doc, child_of_new(), Some("light"));
    let light = point_ids(&doc, c)[0];
    run(&mut doc, quantity(light, 4));
    assert!(!doc.point(light).unwrap().side_by_side);
}

#[test]
fn a_switch_switches_the_lights_right_after_it_on_its_branch() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
    let br = branch(&doc, point_ids(&doc, c)[0]);
    for kind in ["control_detector", "light", "socket", "light"] {
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: kind.into(),
            },
        );
    }
    let [sw, det, l1, socket, l2] = point_ids(&doc, c)[..] else {
        panic!()
    };
    let groups = doc.branch(br).unwrap().groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(
        (groups[0].controls.clone(), groups[0].out1.clone()),
        (vec![sw, det], vec![l1]),
        "two controls in series, one light"
    );
    // The socket ends the group: the light after it is switched by nothing.
    let l = labels::compute(&doc);
    assert_eq!(
        (
            l.points[&sw].as_str(),
            l.points[&det].as_str(),
            l.points[&socket].as_str(),
            l.points[&l2].as_str()
        ),
        ("A", "A", "A", "A"),
        "one branch, one point"
    );
    assert_eq!(
        finding(&doc, "light_without_switch").map(|f| f.value),
        Some(1)
    );
    // A light moved behind another switch is switched by it.
    run(
        &mut doc,
        Command::MoveItem {
            point: l2,
            branch: br,
            at: 3,
        },
    );
    assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![l1, l2]);
    assert!(finding(&doc, "light_without_switch").is_none());
    assert_eq!(labels::compute(&doc).points[&sw], "A");
    // A switch with no light after it switches nothing.
    let d0 = child(&doc);
    let other = circuit(&mut doc, d0, Some("control_dimmer"));
    assert!(finding(&doc, "switch_controls_nothing").is_some());
    assert_eq!(labels::compute(&doc).points[&point_ids(&doc, other)[0]], "");
}

#[test]
fn an_appliance_after_a_socket_is_plugged_into_it() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("socket"));
    let [socket] = point_ids(&doc, c)[..] else {
        panic!()
    };
    let target = branch(&doc, socket);
    run(
        &mut doc,
        Command::AddItem {
            branch: target,
            kind: "oven".into(),
        },
    );
    let oven = point_ids(&doc, c)[1];
    let l = labels::compute(&doc);
    // No number of its own, the label of its socket; one point on its dedicated circuit.
    assert_eq!(
        (l.points[&socket].as_str(), l.points[&oven].as_str()),
        ("A", "A")
    );
    assert!(finding(&doc, "dedicated_not_alone").is_none());
    assert_eq!(
        crate::plan::wanted(&doc, Placed::Point { point: oven }),
        1,
        "placed, with the label of its socket"
    );
    // Another socket on the circuit: two points, the oven is not alone any more.
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        },
    );
    assert_eq!(
        finding(&doc, "dedicated_not_alone").map(|f| f.value),
        Some(2)
    );
    // An oven on a branch of its own is a point.
    let d0 = child(&doc);
    let other = circuit(&mut doc, d0, Some("oven"));
    assert_eq!(
        labels::compute(&doc).points[&point_ids(&doc, other)[0]],
        "B"
    );
}

#[test]
fn a_two_way_chain_draws_and_places_each_of_its_switches() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
    let p = doc.circuit(c).unwrap().points()[0].id;
    let target = branch(&doc, p);
    run(
        &mut doc,
        Command::AddItem {
            branch: target,
            kind: "light".into(),
        },
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetIntermediates {
                point: p,
                intermediates: 2
            }
        ),
        Err(CoreError::InvalidValue),
        "a plain switch has no chain"
    );
    run(
        &mut doc,
        Command::SetSwitchKind {
            point: p,
            kind: "control_two_way".into(),
        },
    );
    let count = |doc: &Document, key: &str| {
        layout::unifilaire(doc, &labels::compute(doc))
            .symbols
            .iter()
            .filter(|s| s.kind == key)
            .count()
    };
    assert_eq!(
        (
            count(&doc, "control_two_way"),
            crate::plan::wanted(&doc, Placed::Point { point: p })
        ),
        (2, 2)
    );
    run(
        &mut doc,
        Command::SetIntermediates {
            point: p,
            intermediates: 3,
        },
    );
    assert_eq!(
        (
            count(&doc, "control_two_way"),
            count(&doc, "control_intermediate")
        ),
        (2, 3),
        "E7, E9 x 3, E7"
    );
    assert_eq!(
        crate::plan::wanted(&doc, Placed::Intermediate { point: p }),
        3
    );
    // Fewer intermediates take the extra E9 off the plan in the same step; the two E7 stay.
    let floor = doc.floors[0].id;
    for x in 0..2 {
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Point { point: p },
                x: 100 + x * 100,
                y: 100,
                angle: 0,
            },
        );
    }
    for x in 0..3 {
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Intermediate { point: p },
                x: 400 + x * 100,
                y: 100,
                angle: 0,
            },
        );
    }
    let scene = crate::plan::scene(
        &doc,
        &labels::compute(&doc),
        &doc.floors[0],
        &Default::default(),
    );
    assert_eq!(
        scene
            .items
            .iter()
            .filter(|i| i.drawing == "control_intermediate")
            .count(),
        3
    );
    run(
        &mut doc,
        Command::SetIntermediates {
            point: p,
            intermediates: 1,
        },
    );
    assert_eq!(
        (
            crate::plan::placed(&doc, Placed::Point { point: p }),
            crate::plan::placed(&doc, Placed::Intermediate { point: p })
        ),
        (2, 1)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetIntermediates {
                point: p,
                intermediates: 5
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // Back to a plain switch: one symbol, its intermediates gone.
    run(
        &mut doc,
        Command::SetSwitchKind {
            point: p,
            kind: "control_switch".into(),
        },
    );
    assert_eq!(
        (
            doc.point(p).unwrap().intermediates,
            crate::plan::placed(&doc, Placed::Point { point: p }),
            crate::plan::placed(&doc, Placed::Intermediate { point: p })
        ),
        (0, 1, 0)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSwitchKind {
                point: p,
                kind: "socket".into()
            }
        ),
        Err(CoreError::InvalidValue)
    );
    let light = point_ids(&doc, c)[1];
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSwitchKind {
                point: light,
                kind: "control_switch".into()
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_double_switch_has_two_outputs() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("control_double"));
    let e6 = point_ids(&doc, c)[0];
    let br = branch(&doc, e6);
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    assert!(
        finding(&doc, "double_switch_one_point").is_some(),
        "nothing on its second output"
    );
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "wall_light".into(),
        },
    );
    assert!(finding(&doc, "double_switch_one_point").is_none());
    let [_, a, b, w] = point_ids(&doc, c)[..] else {
        panic!()
    };
    let g = &doc.branch(br).unwrap().groups()[0];
    assert_eq!(
        (g.out1.clone(), g.out2.clone()),
        (vec![a], vec![b, w]),
        "the first light on output 1 by default"
    );
    run(
        &mut doc,
        Command::SetSplit {
            point: e6,
            split: 2,
        },
    );
    let g = &doc.branch(br).unwrap().groups()[0];
    assert_eq!((g.out1.clone(), g.out2.clone()), (vec![a, b], vec![w]));
    assert_eq!(
        labels::compute(&doc).points[&e6],
        "A",
        "one branch, one point"
    );
    // The second output is drawn on a line of its own.
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    let y = |id: Id| {
        scene
            .hits
            .iter()
            .find(|h| h.target == layout::Target { t: "point", id })
            .unwrap()
            .y
    };
    assert_eq!((y(a), y(b), y(w) - y(a)), (y(e6), y(e6), 60.0));
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSplit {
                point: e6,
                split: 0
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(&mut doc, &Command::SetSplit { point: a, split: 1 }),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

fn point_ids(doc: &Document, c: Id) -> Vec<Id> {
    doc.circuit(c)
        .unwrap()
        .points()
        .into_iter()
        .map(|p| p.id)
        .collect()
}

fn circuit_ids(doc: &Document) -> Vec<Id> {
    doc.ordered_circuits().iter().map(|c| c.id).collect()
}

#[test]
fn a_duplicated_circuit_follows_its_original_with_new_points_still_to_place() {
    let mut doc = Document::new();
    let d = child(&doc);
    let a = circuit(&mut doc, d, Some("control_switch"));
    let br = branch(&doc, point_ids(&doc, a)[0]);
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    run(
        &mut doc,
        Command::AddBranch {
            circuit: a,
            kind: "socket".into(),
        },
    );
    run(
        &mut doc,
        Command::RenameCircuit {
            circuit: a,
            name: "Salon".into(),
        },
    );
    run(
        &mut doc,
        Command::SetBreaker {
            circuit: a,
            amps: 16,
        },
    );
    let ids = point_ids(&doc, a);
    let target = branch(&doc, ids[2]);
    run(
        &mut doc,
        Command::SetSegment {
            branch: target,
            segment: Some(segment("XVB", 25)),
        },
    );
    let b = circuit(&mut doc, d, Some("socket"));
    let floor = doc.floors[0].id;
    run(
        &mut doc,
        Command::Place {
            floor,
            what: Placed::Point { point: ids[0] },
            x: 100,
            y: 100,
            angle: 0,
        },
    );
    let placed = doc.floors[0].placements.len();

    run(&mut doc, Command::DuplicateCircuit { circuit: a });
    let order = circuit_ids(&doc);
    assert_eq!(
        (order[0], order[2]),
        (a, b),
        "the copy comes right after its original"
    );
    let copy = doc.circuit(order[1]).unwrap().clone();
    let original = doc.circuit(a).unwrap();
    assert_eq!(
        (
            copy.name.as_str(),
            copy.breaker_a,
            copy.differential,
            copy.points().len(),
            copy.branches.len()
        ),
        ("Salon", 16, d, 3, 2)
    );
    assert!(
        copy.points().into_iter().all(|p| !ids.contains(&p.id)),
        "new identifiers"
    );
    assert!(copy
        .branches
        .iter()
        .all(|b| original.branches.iter().all(|o| o.id != b.id)));
    assert_eq!(copy.branches[1].segment, original.branches[1].segment);
    let l = labels::compute(&doc);
    assert_eq!(
        (
            l.circuits[&a].as_str(),
            l.circuits[&copy.id].as_str(),
            l.circuits[&b].as_str()
        ),
        ("A", "B", "C")
    );
    assert_eq!(
        l.points[&copy.points()[0].id],
        "B1",
        "the copy of the switch switches the copy of the light"
    );
    assert_eq!(
        doc.floors[0].placements.len(),
        placed,
        "nothing of the copy on the plan yet"
    );
    assert_eq!(
        crate::plan::placed(
            &doc,
            Placed::Point {
                point: copy.points()[0].id
            }
        ),
        0
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // A feed is not copied: it would feed the same board twice.
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(&mut doc, &Command::DuplicateCircuit { circuit: feed }),
        Err(CoreError::BoardInUse)
    );
}

#[test]
fn a_branch_moves_within_its_circuit_and_its_points_take_their_new_numbers() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("light"));
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        },
    );
    let [light, socket] = point_ids(&doc, c)[..] else {
        panic!()
    };
    let sb = branch(&doc, socket);
    run(
        &mut doc,
        Command::SetSegment {
            branch: sb,
            segment: Some(segment("XVB", 25)),
        },
    );
    let floor = doc.floors[0].id;
    run(
        &mut doc,
        Command::Place {
            floor,
            what: Placed::Point { point: socket },
            x: 100,
            y: 100,
            angle: 0,
        },
    );
    // The socket before the light.
    run(
        &mut doc,
        Command::MoveBranch {
            branch: sb,
            circuit: c,
            at: 0,
        },
    );
    assert_eq!(point_ids(&doc, c), [socket, light]);
    let l = labels::compute(&doc);
    assert_eq!(
        (l.points[&socket].as_str(), l.points[&light].as_str()),
        ("A1", "A2")
    );
    assert!(
        doc.branch(sb).unwrap().segment.is_some(),
        "its own cable goes with it"
    );
    assert_eq!(
        crate::plan::placed(&doc, Placed::Point { point: socket }),
        1,
        "still on the plan"
    );
    // Down again: "before the branch at 2" is after the light. Its own place is no move at all.
    run(
        &mut doc,
        Command::MoveBranch {
            branch: sb,
            circuit: c,
            at: 2,
        },
    );
    assert_eq!(point_ids(&doc, c), [light, socket]);
    run(
        &mut doc,
        Command::MoveBranch {
            branch: sb,
            circuit: c,
            at: 1,
        },
    );
    assert_eq!(point_ids(&doc, c), [light, socket]);
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveBranch {
                branch: sb,
                circuit: c,
                at: 3
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveBranch {
                branch: 9_999,
                circuit: c,
                at: 0
            }
        ),
        Err(CoreError::UnknownBranch)
    );
}

/// A circuit holding one branch of `kinds`, in that order; answers the circuit, the branch and the elements.
fn wired(doc: &mut Document, kinds: &[&str]) -> (Id, Id, Vec<Id>) {
    let d = child(doc);
    let c = circuit(doc, d, Some(kinds[0]));
    let br = doc.circuit(c).unwrap().branches[0].id;
    for kind in &kinds[1..] {
        run(
            doc,
            Command::AddItem {
                branch: br,
                kind: (*kind).into(),
            },
        );
    }
    (c, br, point_ids(doc, c))
}

#[test]
fn a_switch_also_switches_the_fixed_appliances_after_it() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(
        &mut doc,
        &["control_switch", "light", "hood", "socket", "fridge"],
    );
    let [sw, light, hood, socket, fridge] = ids[..] else {
        panic!()
    };
    // The hood after the light is switched "like a light"; the socket ends the group; the fridge is plugged in.
    assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![light, hood]);
    let l = labels::compute(&doc);
    assert_eq!(
        (
            l.points[&sw].as_str(),
            l.points[&hood].as_str(),
            l.points[&socket].as_str(),
            l.points[&fridge].as_str()
        ),
        ("A", "A", "A", "A"),
        "one branch, one point"
    );
    // Counted as before: one point each, the switch and the plugged fridge never.
    let mixed = |doc: &Document| finding(doc, "mixed_too_many_points").map(|f| f.value);
    assert_eq!(mixed(&doc), None);
    // A switch before an appliance alone switches something.
    let mut doc = Document::new();
    let (_, _, ids) = wired(&mut doc, &["control_switch", "hood"]);
    assert!(finding(&doc, "switch_controls_nothing").is_none());
    assert_eq!(labels::compute(&doc).points[&ids[0]], "A");
    // Never a socket, nor what is plugged into it, nor a passive element.
    for kinds in [
        &["control_switch", "socket", "oven"][..],
        &["control_switch", "junction_box", "light"][..],
    ] {
        let mut doc = Document::new();
        wired(&mut doc, kinds);
        assert!(
            finding(&doc, "switch_controls_nothing").is_some(),
            "{kinds:?}"
        );
    }
    // A double switch: a light on one output, an appliance on the other.
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["control_double", "light", "fan"]);
    let g = &doc.branch(br).unwrap().groups()[0];
    assert_eq!(
        (g.out1.clone(), g.out2.clone()),
        (vec![ids[1]], vec![ids[2]])
    );
    assert!(finding(&doc, "double_switch_one_point").is_none());
}

#[test]
fn a_switch_moves_with_what_it_switches() {
    let mut doc = Document::new();
    let (a, b1, ids) = wired(
        &mut doc,
        &[
            "control_switch",
            "control_detector",
            "light",
            "hood",
            "socket",
        ],
    );
    let [sw, det, light, hood, socket] = ids[..] else {
        panic!()
    };
    run(
        &mut doc,
        Command::AddBranch {
            circuit: a,
            kind: "socket".into(),
        },
    );
    let b2 = doc.circuit(a).unwrap().branches[1].id;
    let other = doc.circuit(a).unwrap().branches[1].items[0].id;
    let floor = doc.floors[0].id;
    run(
        &mut doc,
        Command::Place {
            floor,
            what: Placed::Point { point: light },
            x: 100,
            y: 100,
            angle: 0,
        },
    );
    // Taken by its second control: both controls, in order, with what they switch, after the other socket.
    run(
        &mut doc,
        Command::MoveGroup {
            point: det,
            branch: b2,
            at: 1,
        },
    );
    assert_eq!(
        shape(&doc, a),
        vec![vec![socket], vec![other, sw, det, light, hood]]
    );
    assert_eq!(
        crate::plan::placed(&doc, Placed::Point { point: light }),
        1,
        "its symbols stay on the plan"
    );
    // Within its branch: to the front, then back to the end. Dropped onto itself, nothing moves.
    run(
        &mut doc,
        Command::MoveGroup {
            point: sw,
            branch: b2,
            at: 0,
        },
    );
    assert_eq!(shape(&doc, a)[1], vec![sw, det, light, hood, other]);
    let before = doc.clone();
    for at in 0..=4 {
        run(
            &mut doc,
            Command::MoveGroup {
                point: sw,
                branch: b2,
                at,
            },
        );
        assert_eq!(doc, before, "at {at}: onto itself");
    }
    run(
        &mut doc,
        Command::MoveGroup {
            point: sw,
            branch: b2,
            at: 5,
        },
    );
    assert_eq!(shape(&doc, a)[1], vec![other, sw, det, light, hood]);
    // On a branch of its own, in another circuit; the branch it leaves, emptied, goes.
    let d = child(&doc);
    let c = circuit(&mut doc, d, Some("socket"));
    run(
        &mut doc,
        Command::DetachGroup {
            point: sw,
            circuit: c,
            at: 1,
        },
    );
    assert_eq!(shape(&doc, c)[1], vec![sw, det, light, hood]);
    assert_eq!(shape(&doc, a), vec![vec![socket], vec![other]]);
    let moved = shape(&doc, c)[1].clone();
    let nb = doc.circuit(c).unwrap().branches[1].id;
    run(
        &mut doc,
        Command::DetachGroup {
            point: sw,
            circuit: c,
            at: 0,
        },
    );
    assert_eq!(
        (
            shape(&doc, c)[0].clone(),
            doc.circuit(c).unwrap().branches.len()
        ),
        (moved, 2),
        "its emptied branch went"
    );
    assert!(doc.branch(nb).is_none());
    // Refused: a point that is no control, a branch that would hold more than eight elements, a feed.
    let b1_socket = doc.branch_of(socket).unwrap().id;
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveGroup {
                point: light,
                branch: b1_socket,
                at: 0
            }
        ),
        Err(CoreError::InvalidValue)
    );
    for _ in 0..4 {
        run(
            &mut doc,
            Command::AddItem {
                branch: b1_socket,
                kind: "socket".into(),
            },
        );
    }
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveGroup {
                point: sw,
                branch: b1_socket,
                at: 0
            }
        ),
        Err(CoreError::BranchFull)
    );
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::DetachGroup {
                point: sw,
                circuit: feed,
                at: 0
            }
        ),
        Err(CoreError::BoardInUse)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveGroup {
                point: 9_999,
                branch: b1_socket,
                at: 0
            }
        ),
        Err(CoreError::UnknownPoint)
    );
    let _ = b1;
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_teleswitch_stays_when_the_last_light_of_its_branch_goes() {
    let mut doc = Document::new();
    let (a, br, ids) = wired(&mut doc, &["control_switch", "light", "light"]);
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("teleswitch".into()),
        },
    );
    run(&mut doc, Command::RemoveItem { point: ids[1] });
    assert_eq!(
        doc.branch(br).unwrap().device.as_deref(),
        Some("teleswitch"),
        "a light is left"
    );
    // The last light leaves the branch: the teleswitch stays (the user's entry is not erased, choice of
    // 20 November 2026) and a hint says it drives nothing; the document stays valid.
    run(
        &mut doc,
        Command::DetachItem {
            point: ids[2],
            circuit: a,
            at: 1,
        },
    );
    assert_eq!(
        doc.branch(br).unwrap().device.as_deref(),
        Some("teleswitch")
    );
    file::validate(&doc).unwrap();
    assert!(crate::rules::check(&doc)
        .iter()
        .any(|f| f.code == "device_controls_nothing"));
    // Put on a branch with nothing to drive, it is refused; a hood is something to drive (not after a socket:
    // it would be the appliance plugged into it).
    let (_, bare, _) = wired(&mut doc, &["data_socket"]);
    assert!(apply(
        &mut doc,
        &Command::SetDevice {
            branch: bare,
            device: Some("timer".into())
        }
    )
    .is_err());
    run(
        &mut doc,
        Command::AddItem {
            branch: bare,
            kind: "hood".into(),
        },
    );
    run(
        &mut doc,
        Command::SetDevice {
            branch: bare,
            device: Some("timer".into()),
        },
    );
    // A contactor stays: it may drive anything.
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("contactor".into()),
        },
    );
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "socket".into(),
        },
    );
    assert_eq!(doc.branch(br).unwrap().device.as_deref(), Some("contactor"));
}

#[test]
fn a_teleswitch_has_its_push_buttons_drawn_in_parallel_and_placed_one_by_one() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["light", "hood"]);
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("teleswitch".into()),
        },
    );
    assert_eq!(doc.branch(br).unwrap().buttons, 2, "two by default");
    let button = Placed::Button { branch: br };
    assert_eq!(crate::plan::wanted(&doc, button), 2);
    // It drives what a switch could, written on its buttons: the branch's label, once.
    let l = labels::compute(&doc);
    assert_eq!(l.branches[&br], "A");
    let plan = crate::plan::scene(&doc, &l, &doc.floors[0], &Default::default());
    let t = plan.to_place.iter().find(|t| t.what == button).unwrap();
    assert_eq!(
        (
            t.label.as_str(),
            t.drawing.as_str(),
            t.name.as_str(),
            t.mount.map(|m| m.offset_cm)
        ),
        (
            "A",
            "control_pushbutton",
            "kind.control_pushbutton",
            Some(31)
        )
    );
    // On the diagram: the teleswitch heads the branch, its buttons stand side by side above it, on the screen and
    // on paper alike.
    run(
        &mut doc,
        Command::SetButtons {
            branch: br,
            buttons: 3,
        },
    );
    let count = |scene: &layout::Scene| {
        scene
            .symbols
            .iter()
            .filter(|s| s.kind == "control_pushbutton")
            .count()
    };
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    let page = layout::printed(&doc, &labels::compute(&doc)).remove(0);
    assert_eq!((count(&scene), count(&page)), (3, 3));
    let buttons: Vec<&layout::Symbol> = scene
        .symbols
        .iter()
        .filter(|s| s.kind == "control_pushbutton")
        .collect();
    let teleswitch = scene
        .symbols
        .iter()
        .find(|s| s.kind == "device_teleswitch")
        .unwrap();
    assert!(
        buttons
            .windows(2)
            .all(|w| w[0].y == w[1].y && w[1].x > w[0].x),
        "in a row, in parallel"
    );
    assert!(
        buttons[0].y + 40.0 * buttons[0].scale <= teleswitch.y + 15.0,
        "above the branch"
    );
    assert!(
        scene.hits.iter().any(|h| h.target
            == layout::Target {
                t: "branch",
                id: br
            }
            && h.y < teleswitch.y + 15.0 - 20.0),
        "the buttons select the branch"
    );
    // All placed, then fewer buttons, then no teleswitch: the extra symbols go in the same step.
    let floor = doc.floors[0].id;
    for x in 0..3 {
        run(
            &mut doc,
            Command::Place {
                floor,
                what: button,
                x: 100 + x * 100,
                y: 100,
                angle: 0,
            },
        );
    }
    assert_eq!(
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: button,
                x: 500,
                y: 100,
                angle: 0
            }
        ),
        Err(CoreError::AlreadyPlaced)
    );
    run(
        &mut doc,
        Command::SetButtons {
            branch: br,
            buttons: 1,
        },
    );
    assert_eq!(crate::plan::placed(&doc, button), 1);
    assert_eq!(
        doc.floors[0].placements[0].x, 100,
        "the first one keeps its place"
    );
    // Bounds, and no buttons without a teleswitch.
    for n in [0, 11] {
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetButtons {
                    branch: br,
                    buttons: n
                }
            ),
            Err(CoreError::InvalidValue),
            "{n}"
        );
    }
    run(
        &mut doc,
        Command::SetButtons {
            branch: br,
            buttons: 10,
        },
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // A timer replacing the teleswitch keeps its push-buttons (format 19), and may have none.
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("timer".into()),
        },
    );
    assert_eq!(doc.branch(br).unwrap().buttons, 10);
    run(
        &mut doc,
        Command::SetButtons {
            branch: br,
            buttons: 0,
        },
    );
    assert_eq!(
        (
            doc.branch(br).unwrap().buttons,
            crate::plan::placed(&doc, button)
        ),
        (0, 0)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetButtons {
                branch: br,
                buttons: 11
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // A teleswitch replacing a timer without buttons gets its default ones.
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("teleswitch".into()),
        },
    );
    assert_eq!(doc.branch(br).unwrap().buttons, DEFAULT_BUTTONS);
    run(
        &mut doc,
        Command::SetButtons {
            branch: br,
            buttons: 4,
        },
    );
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("teleswitch".into()),
        },
    );
    assert_eq!(
        doc.branch(br).unwrap().buttons,
        4,
        "set again, it keeps its buttons"
    );
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: None,
        },
    );
    assert_eq!(doc.branch(br).unwrap().buttons, 0);
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetButtons {
                branch: 9_999,
                buttons: 2
            }
        ),
        Err(CoreError::UnknownBranch)
    );
    // A copy of the branch keeps its buttons; the push-button is no element any more.
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("teleswitch".into()),
        },
    );
    run(&mut doc, Command::DuplicateBranch { branch: br });
    assert_eq!(doc.circuits[0].branches[1].buttons, 2);
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddItem {
                branch: br,
                kind: "control_pushbutton".into()
            }
        ),
        Err(CoreError::UnknownKind)
    );
    let _ = ids;
}

#[test]
fn a_transformer_counts_for_one_point_and_what_stands_behind_it_for_none() {
    let mut doc = Document::new();
    // Eight sockets and, behind a transformer, a LED strip, a bell and a TV socket: nine numbered points on the
    // circuit, eight counted.
    let (c, br, ids) = wired(&mut doc, &["transformer", "led_strip", "bell", "tv_socket"]);
    let [tr, strip, bell, tv] = ids[..] else {
        panic!()
    };
    let branch = doc.branch(br).unwrap();
    assert_eq!(
        branch.roles(),
        vec![Role::Load, Role::Behind, Role::Behind, Role::Behind]
    );
    // Behind or not, every one is numbered, drawn and to place; the transformer is the only one counted.
    let l = labels::compute(&doc);
    assert_eq!(
        [
            l.points[&tr].as_str(),
            l.points[&strip].as_str(),
            l.points[&bell].as_str(),
            l.points[&tv].as_str()
        ],
        ["A", "A", "A", "A"]
    );
    assert_eq!(doc.circuit(c).unwrap().loads().count(), 4);
    assert_eq!(
        doc.circuit(c)
            .unwrap()
            .counted()
            .map(|p| p.id)
            .collect::<Vec<_>>(),
        vec![tr]
    );
    assert_eq!(
        [tr, strip, bell, tv].map(|p| crate::plan::wanted(&doc, Placed::Point { point: p })),
        [1, 1, 1, 1]
    );
    // 8 sockets elsewhere on the circuit plus the transformer and 4 behind it: more than eight points would be
    // an error without the transformer; with it, only the nine counted ones matter.
    for _ in 0..7 {
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
    }
    assert!(
        finding(&doc, "too_many_sockets").is_none(),
        "7 sockets and a transformer: 8 points"
    );
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        },
    );
    assert_eq!(
        finding(&doc, "too_many_sockets").map(|f| f.value),
        Some(9),
        "8 sockets and a transformer"
    );
    // What is behind still asks what a light or a socket asks: the 30 mA behind which they stand.
    assert!(finding(&doc, "needs_30ma").is_none());
    // Behind a transformer, six strips and the transformer are not seven lights: the first circuit never raises the
    // mixed-circuit warning, which the nine points of the second one do.
    let mut few = Document::new();
    wired(
        &mut few,
        &[
            "transformer",
            "led_strip",
            "led_strip",
            "led_strip",
            "led_strip",
            "led_strip",
            "led_strip",
        ],
    );
    let d0 = child(&few);
    let c2 = circuit(&mut few, d0, Some("socket"));
    for _ in 0..8 {
        run(
            &mut few,
            Command::AddBranch {
                circuit: c2,
                kind: "light".into(),
            },
        );
    }
    assert!(
        finding(&few, "mixed_too_many_points").is_some(),
        "nine points on the second circuit"
    );
    assert_eq!(few.circuits[0].counted().count(), 1);
    assert!(!rules::check(&few)
        .iter()
        .any(|f| f.circuit == Some(few.circuits[0].id) && f.code == "mixed_too_many_points"));
}

#[test]
fn behind_a_transformer_a_socket_stays_a_socket_and_nothing_is_plugged_into_it() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["transformer", "socket", "oven"]);
    let [_, socket, oven] = ids[..] else { panic!() };
    assert_eq!(
        doc.branch(br).unwrap().roles(),
        vec![Role::Load, Role::Behind, Role::Behind],
        "the oven is not plugged into it"
    );
    let l = labels::compute(&doc);
    assert_eq!(
        (l.points[&socket].as_str(), l.points[&oven].as_str()),
        ("A", "A"),
        "both numbered, with the label of their branch"
    );
    // The same socket and oven before any transformer: the oven is plugged in, as before.
    let mut plain = Document::new();
    let (_, br, _) = wired(&mut plain, &["socket", "oven"]);
    assert_eq!(
        plain.branch(br).unwrap().roles(),
        vec![
            Role::Load,
            Role::Plugged {
                socket: plain.branch(br).unwrap().items[0].id
            }
        ]
    );
    // A transformer plugged into a socket is plugged like any appliance, and what is behind it is behind it.
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["socket", "transformer", "bell"]);
    assert_eq!(
        doc.branch(br).unwrap().roles(),
        vec![Role::Load, Role::Plugged { socket: ids[0] }, Role::Behind]
    );
    // A control after a transformer keeps its role and switches what follows it.
    let mut doc = Document::new();
    let (_, br, ids) = wired(
        &mut doc,
        &[
            "control_switch",
            "transformer",
            "control_dimmer",
            "led_strip",
        ],
    );
    assert_eq!(
        doc.branch(br).unwrap().roles(),
        vec![Role::Control, Role::Load, Role::Control, Role::Behind]
    );
    let groups = doc.branch(br).unwrap().groups();
    assert_eq!(
        groups
            .iter()
            .map(|g| g.served().copied().collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        vec![vec![ids[1]], vec![ids[3]]]
    );
    // Moved before the transformer, a strip is counted again: the role follows the place.
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["transformer", "led_strip"]);
    run(
        &mut doc,
        Command::MoveItem {
            point: ids[1],
            branch: br,
            at: 0,
        },
    );
    assert_eq!(
        doc.branch(br).unwrap().roles(),
        vec![Role::Load, Role::Load]
    );
}

#[test]
fn a_transformer_has_three_values_that_are_set_in_one_step_and_undone() {
    let mut doc = Document::new();
    let (_, _, ids) = wired(&mut doc, &["transformer", "led_strip"]);
    let [tr, strip] = ids[..] else { panic!() };
    let t = doc.point(tr).unwrap();
    assert_eq!(
        (
            t.volts_in,
            t.volts_out,
            t.power_w,
            t.transformer_text().as_deref()
        ),
        (230, 12, 60, Some("230/12 V · 60 W"))
    );
    assert_eq!(doc.point(strip).unwrap().transformer_text(), None);
    let before = doc.clone();
    run(
        &mut doc,
        Command::SetTransformer {
            point: tr,
            volts_in: 230,
            volts_out: 24,
            power_w: 150,
        },
    );
    assert_eq!(
        doc.point(tr).unwrap().transformer_text().as_deref(),
        Some("230/24 V · 150 W")
    );
    // Bounds, and nothing but a transformer.
    for (vi, vo, w) in [
        (0, 12, 60),
        (230, 0, 60),
        (230, 12, 0),
        (1_001, 12, 60),
        (230, 1_001, 60),
        (230, 12, 20_001),
    ] {
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetTransformer {
                    point: tr,
                    volts_in: vi,
                    volts_out: vo,
                    power_w: w
                }
            ),
            Err(CoreError::InvalidValue),
            "{vi} {vo} {w}"
        );
    }
    run(
        &mut doc,
        Command::SetTransformer {
            point: tr,
            volts_in: 1_000,
            volts_out: 1,
            power_w: 20_000,
        },
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetTransformer {
                point: strip,
                volts_in: 230,
                volts_out: 12,
                power_w: 60
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetTransformer {
                point: 9_999,
                volts_in: 230,
                volts_out: 12,
                power_w: 60
            }
        ),
        Err(CoreError::UnknownPoint)
    );
    // It travels in the file, and nothing else carries values.
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    assert!(doc
        .circuits
        .iter()
        .flat_map(|c| c.items())
        .filter(|p| !p.is_transformer())
        .all(|p| (p.volts_in, p.volts_out, p.power_w) == (0, 0, 0)));
    // One step: the engine puts everything back (the snapshot is the whole document).
    let mut e = crate::engine::Engine::new();
    e.handle(crate::engine::Request::Load {
        document: serde_json::to_value(&before).unwrap(),
        pictures: Default::default(),
    })
    .unwrap();
    e.handle(crate::engine::Request::Apply {
        command: Command::SetTransformer {
            point: tr,
            volts_in: 230,
            volts_out: 5,
            power_w: 10,
        },
    })
    .unwrap();
    e.handle(crate::engine::Request::Undo).unwrap();
    assert_eq!(e.document(), &before);
}

#[test]
fn a_note_is_one_line_of_plain_text_at_most_forty_characters_long() {
    let mut doc = Document::new();
    let (_, _, ids) = wired(&mut doc, &["socket", "control_switch"]);
    let [socket, switch] = ids[..] else { panic!() };
    run(
        &mut doc,
        Command::SetNote {
            point: socket,
            note: "  lave-linge  ".into(),
        },
    );
    assert_eq!(
        doc.point(socket).unwrap().note,
        "lave-linge",
        "spaces at the ends are dropped"
    );
    // On any element, a control too; written back empty it goes.
    run(
        &mut doc,
        Command::SetNote {
            point: switch,
            note: "entrée".into(),
        },
    );
    run(
        &mut doc,
        Command::SetNote {
            point: switch,
            note: "   ".into(),
        },
    );
    assert_eq!(doc.point(switch).unwrap().note, "");
    // Forty characters, not forty bytes; the forty-first is refused, after the ends are trimmed.
    let forty = "é".repeat(40);
    run(
        &mut doc,
        Command::SetNote {
            point: socket,
            note: forty.clone(),
        },
    );
    assert_eq!(doc.point(socket).unwrap().note, forty);
    run(
        &mut doc,
        Command::SetNote {
            point: socket,
            note: format!(" {forty} "),
        },
    );
    for bad in [
        "é".repeat(41),
        "deux\nlignes".into(),
        "un\rdeux".into(),
        "tab\tulation".into(),
        "nul\0".into(),
        "esc\u{1b}[0m".into(),
        "ligne\u{2028}deux".into(),
        "pa\u{2029}ra".into(),
        "a\n\nb".into(),
    ] {
        let before = doc.clone();
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetNote {
                    point: socket,
                    note: bad.clone()
                }
            ),
            Err(CoreError::InvalidValue),
            "{bad:?}"
        );
        assert_eq!(doc, before);
    }
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetNote {
                point: 9_999,
                note: "x".into()
            }
        ),
        Err(CoreError::UnknownPoint)
    );
    // Markup is text: kept as typed, never read; the diagram, the plan and the list carry it unchanged.
    run(
        &mut doc,
        Command::SetNote {
            point: socket,
            note: "<b>&amp;</b>".into(),
        },
    );
    assert_eq!(doc.point(socket).unwrap().note, "<b>&amp;</b>");
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // Duplicated with its branch, moved with its element.
    let br = branch(&doc, socket);
    run(&mut doc, Command::DuplicateBranch { branch: br });
    assert_eq!(doc.circuits[0].branches[1].items[0].note, "<b>&amp;</b>");
}

#[test]
fn a_double_switch_moves_with_both_its_outputs() {
    let mut doc = Document::new();
    let (a, _, ids) = wired(
        &mut doc,
        &[
            "light",
            "control_double",
            "light",
            "spot",
            "wall_light",
            "socket",
        ],
    );
    let [first, e6, l1, l2, l3, socket] = ids[..] else {
        panic!()
    };
    run(
        &mut doc,
        Command::SetSplit {
            point: e6,
            split: 2,
        },
    );
    run(
        &mut doc,
        Command::DetachGroup {
            point: e6,
            circuit: a,
            at: 1,
        },
    );
    assert_eq!(
        shape(&doc, a),
        vec![vec![first, socket], vec![e6, l1, l2, l3]]
    );
    let g = &doc.circuit(a).unwrap().branches[1].groups()[0];
    assert_eq!(
        (g.out1.clone(), g.out2.clone()),
        (vec![l1, l2], vec![l3]),
        "its outputs as they were"
    );
}

#[test]
fn a_place_on_a_branch_tells_what_a_switch_put_there_would_switch() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["socket", "oven", "light", "socket"]);
    let [_, oven, light, _] = ids[..] else {
        panic!()
    };
    let b = doc.branch(br).unwrap();
    // Between the socket and the oven: the oven is no longer plugged in, it is switched with the light after it.
    let got: Vec<Vec<Id>> = (0..=4).map(|at| b.would_control(at)).collect();
    assert_eq!(
        got,
        vec![vec![], vec![oven, light], vec![light], vec![], vec![]]
    );
    // Between a switch's lights: it takes those after it; next to a switch, it is in series with it.
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["control_switch", "light", "light"]);
    let b = doc.branch(br).unwrap().clone();
    assert_eq!(
        (b.would_control(2), b.would_control(1), b.would_control(0)),
        (vec![ids[2]], vec![ids[1], ids[2]], vec![ids[1], ids[2]])
    );
    assert_eq!(b, *doc.branch(br).unwrap(), "nothing changes");
    // The diagram sends it with each place, except where it would switch nothing.
    let scene = layout::unifilaire(&doc, &labels::compute(&doc));
    let places: Vec<(u32, Vec<Id>)> = scene
        .item_inserts
        .iter()
        .filter(|i| i.branch == br)
        .map(|i| (i.at, i.would_control.clone()))
        .collect();
    assert_eq!(
        places,
        vec![
            (0, vec![ids[1], ids[2]]),
            (1, vec![ids[1], ids[2]]),
            (2, vec![ids[2]]),
            (3, vec![])
        ]
    );
    let json = serde_json::to_string(&scene.item_inserts.last().unwrap()).unwrap();
    assert!(!json.contains("would_control"), "{json}");
}

#[test]
fn elements_move_between_branches_and_an_emptied_branch_goes() {
    let mut doc = Document::new();
    let d = child(&doc);
    let a = circuit(&mut doc, d, Some("control_switch"));
    let br = branch(&doc, point_ids(&doc, a)[0]);
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    run(
        &mut doc,
        Command::AddBranch {
            circuit: a,
            kind: "light".into(),
        },
    );
    let [sw, l1, l2] = point_ids(&doc, a)[..] else {
        panic!()
    };
    // Onto the switch's branch, after its light: one branch left.
    run(
        &mut doc,
        Command::MoveItem {
            point: l2,
            branch: br,
            at: 2,
        },
    );
    assert_eq!(shape(&doc, a), vec![vec![sw, l1, l2]]);
    // Inserted before the switch: it is not switched any more.
    run(
        &mut doc,
        Command::MoveItem {
            point: l2,
            branch: br,
            at: 0,
        },
    );
    assert_eq!(shape(&doc, a), vec![vec![l2, sw, l1]]);
    assert!(finding(&doc, "light_without_switch").is_some());
    // Taken out on a branch of its own, in another circuit; then back.
    let b = circuit(&mut doc, d, Some("socket"));
    run(
        &mut doc,
        Command::DetachItem {
            point: l2,
            circuit: b,
            at: 0,
        },
    );
    assert_eq!(
        (shape(&doc, a), shape(&doc, b)[0].clone()),
        (vec![vec![sw, l1]], vec![l2])
    );
    run(
        &mut doc,
        Command::DetachItem {
            point: l2,
            circuit: b,
            at: 2,
        },
    );
    assert_eq!(
        shape(&doc, b)[1],
        vec![l2],
        "its emptied branch went first: the last place"
    );
    run(
        &mut doc,
        Command::MoveItem {
            point: l2,
            branch: br,
            at: 2,
        },
    );
    assert_eq!(
        shape(&doc, b).len(),
        1,
        "its branch, left empty, went in the same step"
    );
    // Its own place is no move at all; a full branch takes nothing more.
    run(
        &mut doc,
        Command::MoveItem {
            point: l2,
            branch: br,
            at: 3,
        },
    );
    assert_eq!(shape(&doc, a), vec![vec![sw, l1, l2]]);
    for _ in 0..5 {
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
    }
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddItem {
                branch: br,
                kind: "light".into()
            }
        ),
        Err(CoreError::BranchFull)
    );
    let socket = shape(&doc, b)[0][0];
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveItem {
                point: socket,
                branch: br,
                at: 0
            }
        ),
        Err(CoreError::BranchFull)
    );
    // Never onto a feed.
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::DetachItem {
                point: l1,
                circuit: feed,
                at: 0
            }
        ),
        Err(CoreError::BoardInUse)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveBranch {
                branch: br,
                circuit: feed,
                at: 0
            }
        ),
        Err(CoreError::BoardInUse)
    );
    // Removing the last element removes its branch.
    run(&mut doc, Command::RemoveItem { point: socket });
    assert!(doc.circuit(b).unwrap().is_empty());
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_branch_is_duplicated_and_removed_whole() {
    let mut doc = Document::new();
    let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
    let br = branch(&doc, point_ids(&doc, c)[0]);
    run(
        &mut doc,
        Command::AddItem {
            branch: br,
            kind: "light".into(),
        },
    );
    run(
        &mut doc,
        Command::SetDevice {
            branch: br,
            device: Some("timer".into()),
        },
    );
    run(&mut doc, Command::DuplicateBranch { branch: br });
    let copy = doc.circuit(c).unwrap().branches[1].clone();
    assert_eq!(
        (copy.items.len(), copy.device.as_deref()),
        (2, Some("timer"))
    );
    assert_ne!(copy.id, br);
    // A timer comes with one push-button (format 19), kept by its copy, and may have up to `MAX_BUTTONS`.
    assert_eq!(copy.buttons, DEFAULT_TIMER_BUTTONS);
    run(
        &mut doc,
        Command::SetButtons {
            branch: copy.id,
            buttons: 3,
        },
    );
    assert_eq!(doc.branch(copy.id).unwrap().buttons, 3);
    let mut labels = crate::labels::compute(&doc);
    assert!(
        !labels
            .branches
            .remove(&copy.id)
            .unwrap_or_default()
            .is_empty(),
        "its buttons carry the label of the light"
    );
    run(&mut doc, Command::RemoveBranch { branch: br });
    assert_eq!(doc.circuit(c).unwrap().branches.len(), 1);
    // A timer drives lights only.
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        },
    );
    let sb = doc.circuit(c).unwrap().branches[1].id;
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetDevice {
                branch: sb,
                device: Some("timer".into())
            }
        ),
        Err(CoreError::InvalidValue)
    );
    run(
        &mut doc,
        Command::SetDevice {
            branch: sb,
            device: Some("contactor".into()),
        },
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_circuit_moves_under_another_differential_of_its_board_only() {
    let mut doc = Document::new();
    let (head, d) = (doc.differentials[0].id, child(&doc));
    let a = circuit(&mut doc, d, Some("socket"));
    let b = circuit(&mut doc, d, Some("light"));
    let c = circuit(&mut doc, d, Some("socket"));
    // Up and down under the same differential: "before the circuit at `at`", counting itself.
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: c,
            holder: d,
            at: 0,
        },
    );
    assert_eq!(circuit_ids(&doc), [c, a, b]);
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: c,
            holder: d,
            at: 3,
        },
    );
    assert_eq!(circuit_ids(&doc), [a, b, c]);
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: a,
            holder: d,
            at: 2,
        },
    );
    assert_eq!(circuit_ids(&doc), [b, a, c]);
    assert_eq!(
        labels::compute(&doc).circuits[&a],
        "B",
        "letters follow the drawing"
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveCircuit {
                circuit: a,
                holder: d,
                at: 4
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // Under the head differential alone: a socket circuit there misses its 30 mA, and says so.
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: c,
            holder: head,
            at: 0,
        },
    );
    assert_eq!(doc.circuit(c).unwrap().differential, head);
    assert!(rules::check(&doc)
        .iter()
        .any(|f| f.code == "needs_30ma" && f.circuit == Some(c)));
    // Not into another board.
    let (feed, board) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveCircuit {
                circuit: a,
                holder: board,
                at: 0
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // A feed moves within its board and keeps feeding its board.
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: feed,
            holder: d,
            at: 0,
        },
    );
    assert_eq!(doc.fed_board(feed).map(|x| x.id), Some(board));
    file::validate(&doc).unwrap();
}

#[test]
fn a_circuit_is_inserted_between_two_others() {
    let mut doc = Document::new();
    let d = child(&doc);
    let a = circuit(&mut doc, d, Some("socket"));
    let b = circuit(&mut doc, d, Some("socket"));
    run(
        &mut doc,
        Command::InsertCircuit {
            differential: d,
            at: 1,
        },
    );
    let new = circuit_ids(&doc)[1];
    assert!(new != a && new != b && doc.circuit(new).unwrap().is_empty());
    assert_eq!(circuit_ids(&doc), [a, new, b]);
    run(
        &mut doc,
        Command::InsertCircuit {
            differential: d,
            at: 0,
        },
    );
    assert_eq!(circuit_ids(&doc)[1..], [a, new, b]);
    assert_eq!(
        apply(
            &mut doc,
            &Command::InsertCircuit {
                differential: d,
                at: 9
            }
        ),
        Err(CoreError::InvalidValue)
    );
    let main = doc.main_board();
    assert_eq!(
        apply(
            &mut doc,
            &Command::InsertCircuit {
                differential: main,
                at: 0
            }
        ),
        Err(CoreError::UnknownDifferential)
    );
}

fn diff_ids(doc: &Document, board: Id, parent: Option<Id>) -> Vec<Id> {
    doc.differentials
        .iter()
        .filter(|d| d.board == board && d.parent == parent)
        .map(|d| d.id)
        .collect()
}

#[test]
fn a_differential_is_inserted_between_two_others() {
    let mut doc = Document::new();
    let main = doc.main_board();
    let (head, d1) = (doc.differentials[0].id, child(&doc));
    run(
        &mut doc,
        Command::AddDifferential {
            parent: Some(head),
            board: None,
        },
    );
    let d2 = doc.differentials.last().unwrap().id;
    run(
        &mut doc,
        Command::InsertDifferential {
            parent: Some(head),
            board: None,
            at: 1,
        },
    );
    let new = doc.differentials.iter().map(|d| d.id).max().unwrap();
    assert_eq!(diff_ids(&doc, main, Some(head)), [d1, new, d2]);
    assert_eq!(doc.differential(new).unwrap().sensitivity_ma, 30);
    // A head before the general one: a 30 mA, the general one being there already.
    run(
        &mut doc,
        Command::InsertDifferential {
            parent: None,
            board: None,
            at: 0,
        },
    );
    let first = diff_ids(&doc, main, None)[0];
    assert!(first != head && doc.differential(first).unwrap().sensitivity_ma == 30);
    assert_eq!(
        apply(
            &mut doc,
            &Command::InsertDifferential {
                parent: Some(head),
                board: None,
                at: 9
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // A third level under a child (a 10 mA under a 30 mA under the head), never a fourth.
    run(
        &mut doc,
        Command::InsertDifferential {
            parent: Some(d1),
            board: None,
            at: 0,
        },
    );
    let third = doc.differentials.iter().map(|d| d.id).max().unwrap();
    assert_eq!(diff_ids(&doc, main, Some(d1)), [third]);
    assert_eq!(doc.differential_depth(third), 3);
    assert_eq!(
        apply(
            &mut doc,
            &Command::InsertDifferential {
                parent: Some(third),
                board: None,
                at: 0
            }
        ),
        Err(CoreError::DifferentialTooDeep)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddDifferential {
                parent: Some(third),
                board: None,
            }
        ),
        Err(CoreError::DifferentialTooDeep)
    );
    file::validate(&doc).unwrap();
}

#[test]
fn a_differential_moves_with_its_circuits_within_its_board() {
    let mut doc = Document::new();
    let main = doc.main_board();
    let (h1, d1) = (doc.differentials[0].id, child(&doc));
    let a = circuit(&mut doc, d1, Some("socket"));
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: None,
        },
    );
    let h2 = doc.differentials.last().unwrap().id;
    run(
        &mut doc,
        Command::SetDifferential {
            differential: h2,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 40,
        },
    );
    let b = circuit(&mut doc, h2, Some("socket"));
    let (feed, board) = sub_board(&mut doc, h2, "Garage");
    let in_sub = circuit(&mut doc, board, Some("socket"));
    let letters =
        |doc: &Document| [a, b, feed, in_sub].map(|c| labels::compute(doc).circuits[&c].clone());
    assert_eq!(letters(&doc), ["A", "B", "C", "D"]);
    // The second head first: its circuits, its feed and the sub-board's letters move along.
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: h2,
            parent: None,
            at: 0,
        },
    );
    assert_eq!(diff_ids(&doc, main, None), [h2, h1]);
    assert_eq!(
        letters(&doc),
        ["C", "A", "B", "D"],
        "the main board first, then the sub-board"
    );
    assert_eq!(doc.fed_board(feed).map(|x| x.id), Some(board));
    file::validate(&doc).unwrap();
    // Its own place: nothing moves.
    let before = doc.clone();
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: h2,
            parent: None,
            at: 1,
        },
    );
    assert_eq!(doc, before);
    // A head with nothing under it goes under the other head, and back to a head.
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: h2,
            parent: Some(h1),
            at: 0,
        },
    );
    assert_eq!(
        (
            doc.differential(h2).unwrap().parent,
            diff_ids(&doc, main, Some(h1))
        ),
        (Some(h1), vec![h2, d1])
    );
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    file::validate(&doc).unwrap();
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: d1,
            parent: None,
            at: 1,
        },
    );
    assert_eq!(diff_ids(&doc, main, None), [h1, d1]);
    assert_eq!(
        doc.circuit(a).unwrap().differential,
        d1,
        "its circuits follow"
    );
    file::validate(&doc).unwrap();
    // Three levels at most, counting what hangs under it; never under itself or what it leads; one board; no place
    // beyond the last.
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: h1,
                parent: Some(h2),
                at: 0
            }
        ),
        Err(CoreError::DifferentialTooDeep),
        "h1 leads h2"
    );
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: h1,
            parent: Some(d1),
            at: 0,
        },
    );
    assert_eq!(
        [d1, h1, h2].map(|d| doc.differential_depth(d)),
        [1, 2, 3],
        "h2 goes along, on the third level"
    );
    file::validate(&doc).unwrap();
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: None,
        },
    );
    let h3 = doc.differentials.last().unwrap().id;
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: d1,
                parent: Some(h3),
                at: 0
            }
        ),
        Err(CoreError::DifferentialTooDeep),
        "d1 leads two levels: a fourth"
    );
    run(&mut doc, Command::RemoveDifferential { differential: h3 });
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: h1,
            parent: None,
            at: 0,
        },
    );
    assert_eq!(diff_ids(&doc, main, None), [h1, d1]);
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: d1,
                parent: Some(d1),
                at: 0
            }
        ),
        Err(CoreError::DifferentialTooDeep)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: h2,
                parent: Some(h2),
                at: 0
            }
        ),
        Err(CoreError::DifferentialTooDeep)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: d1,
                parent: None,
                at: 3
            }
        ),
        Err(CoreError::InvalidValue)
    );
    run(
        &mut doc,
        Command::AddDifferential {
            parent: None,
            board: Some(board),
        },
    );
    let sub_head = doc.differentials.last().unwrap().id;
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveDifferential {
                differential: d1,
                parent: Some(sub_head),
                at: 0
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_child_of_25_a_moved_to_the_head_of_the_main_board_is_reported() {
    let mut doc = Document::new();
    let d = child(&doc);
    circuit(&mut doc, d, Some("socket"));
    run(
        &mut doc,
        Command::SetDifferential {
            differential: d,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 25,
        },
    );
    assert!(!codes(&doc).contains(&"head_rating_too_low"));
    run(
        &mut doc,
        Command::MoveDifferential {
            differential: d,
            parent: None,
            at: 0,
        },
    );
    assert!(
        codes(&doc).contains(&"head_rating_too_low"),
        "{:?}",
        codes(&doc)
    );
}

#[test]
fn levels_are_added_named_ordered_and_removed() {
    let mut doc = Document::new();
    let child = doc.differentials[1].id;
    run(
        &mut doc,
        Command::AddCircuit {
            differential: child,
        },
    );
    let c = doc.circuits[0].id;
    run(
        &mut doc,
        Command::AddBranch {
            circuit: c,
            kind: "light".into(),
        },
    );
    let light = doc.circuits[0].points()[0].id;
    run(
        &mut doc,
        Command::SetQuantity {
            point: light,
            quantity: 3,
        },
    );
    let ground = doc.floors[0].id;
    run(
        &mut doc,
        Command::AddWall {
            floor: ground,
            x1: 0,
            y1: 0,
            x2: 400,
            y2: 0,
            kind: WallKind::Partition,
        },
    );
    run(
        &mut doc,
        Command::AddWall {
            floor: ground,
            x1: 400,
            y1: 0,
            x2: 400,
            y2: 300,
            kind: WallKind::Partition,
        },
    );
    let wall = doc.floors[0].walls[0].id;
    run(
        &mut doc,
        Command::AddOpening {
            wall,
            kind: OpeningKind::Door,
            at: 100,
            flip: 0,
        },
    );
    run(
        &mut doc,
        Command::AddRoom {
            floor: ground,
            name: "Salon".into(),
            x: 200,
            y: 150,
        },
    );

    // Above the ground floor, with its walls and nothing else of it; then a cellar, moved to the bottom.
    run(
        &mut doc,
        Command::AddFloor {
            name: "  Étage ".into(),
            after: Some(ground),
            walls_from: Some(ground),
        },
    );
    let upstairs = doc.floors[1].clone();
    assert_eq!(upstairs.name, "Étage");
    assert_eq!(
        upstairs
            .walls
            .iter()
            .map(|w| (w.x1, w.y1, w.x2, w.y2))
            .collect::<Vec<_>>(),
        vec![(0, 0, 400, 0), (400, 0, 400, 300)]
    );
    assert!(
        upstairs
            .walls
            .iter()
            .all(|w| doc.floors[0].walls.iter().all(|g| g.id != w.id)),
        "walls of its own"
    );
    assert!(
        upstairs.openings.is_empty() && upstairs.rooms.is_empty() && upstairs.placements.is_empty()
    );
    run(
        &mut doc,
        Command::AddFloor {
            name: "Cave".into(),
            after: None,
            walls_from: None,
        },
    );
    let cellar = doc.floors[2].id;
    assert!(doc.floors[2].walls.is_empty());
    run(
        &mut doc,
        Command::MoveFloor {
            floor: cellar,
            up: false,
        },
    );
    run(
        &mut doc,
        Command::MoveFloor {
            floor: cellar,
            up: false,
        },
    );
    assert_eq!(
        doc.floors
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Cave", "", "Étage"]
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveFloor {
                floor: cellar,
                up: false
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::MoveFloor {
                floor: upstairs.id,
                up: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
    run(
        &mut doc,
        Command::RenameFloor {
            floor: ground,
            name: "Rez-de-chaussée".into(),
        },
    );
    assert_eq!(doc.floors[1].name, "Rez-de-chaussée");
    assert_eq!(
        apply(
            &mut doc,
            &Command::RenameFloor {
                floor: ground,
                name: "  ".into()
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddFloor {
                name: "X".into(),
                after: Some(999),
                walls_from: None
            }
        ),
        Err(CoreError::UnknownPlanItem)
    );
    assert!(crate::file::validate(&doc).is_ok());
    assert_eq!(crate::file::read(&crate::file::write(&doc)).unwrap(), doc);

    // One light in three copies, shared out between two levels; "to place" is counted for the whole house.
    run(
        &mut doc,
        Command::Place {
            floor: ground,
            what: Placed::Point { point: light },
            x: 100,
            y: 100,
            angle: 0,
        },
    );
    run(
        &mut doc,
        Command::Place {
            floor: ground,
            what: Placed::Point { point: light },
            x: 200,
            y: 100,
            angle: 0,
        },
    );
    run(
        &mut doc,
        Command::Place {
            floor: upstairs.id,
            what: Placed::Point { point: light },
            x: 100,
            y: 100,
            angle: 0,
        },
    );
    let left = plan::remaining(&doc);
    run(
        &mut doc,
        Command::SetQuantity {
            point: light,
            quantity: 2,
        },
    );
    assert_eq!(
        doc.floors.iter().map(|f| f.placements.len()).sum::<usize>(),
        2,
        "one symbol too many goes"
    );
    run(
        &mut doc,
        Command::SetQuantity {
            point: light,
            quantity: 3,
        },
    );

    // Removing a level gives back what was placed on it; the last level stays.
    let before = plan::remaining(&doc);
    let on_ground = doc.floors[1].placements.len() as u32;
    run(&mut doc, Command::RemoveFloor { floor: ground });
    assert_eq!(doc.floors.len(), 2);
    assert_eq!(plan::remaining(&doc), before + on_ground);
    assert!(left <= plan::remaining(&doc));
    run(&mut doc, Command::RemoveFloor { floor: cellar });
    assert_eq!(
        apply(&mut doc, &Command::RemoveFloor { floor: upstairs.id }),
        Err(CoreError::LastFloor)
    );
    assert_eq!(
        apply(&mut doc, &Command::RemoveFloor { floor: cellar }),
        Err(CoreError::UnknownPlanItem)
    );

    // No more levels than a file may hold.
    while doc.floors.len() < plan::MAX_FLOORS {
        run(
            &mut doc,
            Command::AddFloor {
                name: "Niveau".into(),
                after: None,
                walls_from: None,
            },
        );
    }
    let full = doc.clone();
    assert_eq!(
        apply(
            &mut doc,
            &Command::AddFloor {
                name: "Trop".into(),
                after: None,
                walls_from: None
            }
        ),
        Err(CoreError::TooManyFloors)
    );
    assert_eq!(doc, full);
}

// Format 19 (docs/adr/0028-minuterie-et-prise-commandee.md).

#[test]
fn the_2x230_network_behaves_as_single_phase_and_is_written_as_such() {
    let mut doc = Document::new();
    run(
        &mut doc,
        Command::SetNetwork {
            network: Network::Tri400N,
        },
    );
    let c = circuit(&mut doc, child(&Document::new()), Some("socket"));
    run(
        &mut doc,
        Command::SetThreePhase {
            circuit: c,
            on: true,
        },
    );
    run(
        &mut doc,
        Command::SetNetwork {
            network: Network::Bi230,
        },
    );
    assert!(
        !doc.circuit(c).unwrap().three_phase,
        "no three-phase circuit on two phases"
    );
    assert_eq!(
        (
            doc.network.poles(),
            doc.network.is_three_phase(),
            doc.network.text()
        ),
        (2, false, "2 x 230 V")
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetThreePhase {
                circuit: c,
                on: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
}

#[test]
fn a_10ma_16a_residual_current_device_is_accepted_below_the_head_only() {
    let mut doc = Document::new();
    let d = child(&doc);
    run(
        &mut doc,
        Command::SetDifferential {
            differential: d,
            sensitivity_ma: 10,
            kind: DifferentialType::A,
            rating_a: 16,
        },
    );
    let c = circuit(&mut doc, d, Some("whirlpool"));
    assert!(
        !codes(&doc)
            .iter()
            .any(|c| c.starts_with("needs_30ma") || c.starts_with("head_rating")),
        "{:?}",
        codes(&doc)
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // At the head it is too small (5.3.5.3 a).
    let head = doc.differentials[0].id;
    run(
        &mut doc,
        Command::SetDifferential {
            differential: head,
            sensitivity_ma: 300,
            kind: DifferentialType::A,
            rating_a: 16,
        },
    );
    assert!(codes(&doc).contains(&"head_rating_too_low"));
    // A whirlpool bath uses water: behind 300 mA only it needs 30 mA (4.2.4.3 b).
    run(
        &mut doc,
        Command::SetDifferential {
            differential: head,
            sensitivity_ma: 300,
            kind: DifferentialType::A,
            rating_a: 63,
        },
    );
    run(
        &mut doc,
        Command::MoveCircuit {
            circuit: c,
            holder: head,
            at: 0,
        },
    );
    assert!(codes(&doc).contains(&"needs_30ma"));
    for (ma, a) in [(20, 40), (30, 20)] {
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetDifferential {
                    differential: d,
                    sensitivity_ma: ma,
                    kind: DifferentialType::A,
                    rating_a: a
                }
            ),
            Err(CoreError::InvalidValue)
        );
    }
}

#[test]
fn a_pull_cord_switch_switches_like_a_switch_and_a_hob_stays_alone() {
    let mut doc = Document::new();
    let (c, br, ids) = wired(&mut doc, &["control_pull", "wall_light"]);
    let g = &doc.branch(br).unwrap().groups()[0];
    assert_eq!(
        (g.controls.clone(), g.out1.clone()),
        (vec![ids[0]], vec![ids[1]])
    );
    let l = labels::compute(&doc);
    assert_eq!(
        l.points[&ids[0]], l.points[&ids[1]],
        "the pull-cord switch carries the label of its light"
    );
    assert!(
        crate::symbols::upright("control_pull", 1).contains("V20"),
        "drawn as E11, with its cord"
    );
    let hob = circuit(&mut doc, child(&Document::new()), Some("hob"));
    assert!(!codes(&doc).contains(&"dedicated_not_alone"));
    run(
        &mut doc,
        Command::AddBranch {
            circuit: hob,
            kind: "oven".into(),
        },
    );
    assert!(
        codes(&doc).contains(&"dedicated_not_alone"),
        "a hob is alone on its circuit (5.2.1.2)"
    );
    assert_eq!(catalog::mention("whirlpool"), Some("mention.whirlpool"));
    let _ = c;
}

#[test]
fn a_socket_is_switched_by_the_switch_before_it_only_when_marked() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["control_bipolar", "socket"]);
    assert!(
        doc.branch(br).unwrap().groups()[0].out1.is_empty(),
        "unmarked, as before format 19"
    );
    assert!(codes(&doc).contains(&"switch_controls_nothing"));
    run(
        &mut doc,
        Command::SetSocketOption {
            point: ids[1],
            option: "controlled".into(),
            on: true,
        },
    );
    assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![ids[1]]);
    assert!(!codes(&doc).contains(&"switch_controls_nothing"));
    let l = labels::compute(&doc);
    assert_eq!(
        l.points[&ids[0]], l.points[&ids[1]],
        "the switch carries the label of its socket"
    );
    assert_eq!(
        doc.point(ids[1]).unwrap().socket_flags(),
        "ec",
        "not part of the drawing"
    );
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    // A board device still drives lights only: a teleswitch is refused on a branch with a controlled socket alone.
    let (_, sb, sids) = wired(&mut doc, &["socket"]);
    run(
        &mut doc,
        Command::SetSocketOption {
            point: sids[0],
            option: "controlled".into(),
            on: true,
        },
    );
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetDevice {
                branch: sb,
                device: Some("teleswitch".into())
            }
        ),
        Err(CoreError::InvalidValue)
    );
    // Only a socket takes the option.
    let (_, _, lids) = wired(&mut doc, &["control_switch", "light"]);
    assert_eq!(
        apply(
            &mut doc,
            &Command::SetSocketOption {
                point: lids[1],
                option: "controlled".into(),
                on: true
            }
        ),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn paste_circuit_branch_and_item_renew_ids_validate_and_stay_unplaced() {
    let mut doc = Document::new();
    let head = doc.differentials[0].id;
    let d = child_of_new();
    let c1 = circuit(&mut doc, d, Some("socket"));
    run(
        &mut doc,
        Command::RenameCircuit {
            circuit: c1,
            name: "Prises cuisine".into(),
        },
    );
    let p1 = point_ids(&doc, c1)[0];
    run(
        &mut doc,
        Command::SetPerBox {
            point: p1,
            per_box: 2,
        },
    );
    let c2 = circuit(&mut doc, head, Some("light"));
    let orig_circuit = doc.circuit(c1).unwrap().clone();
    let orig_branch = orig_circuit.branches[0].clone();
    let orig_point = orig_branch.items[0].clone();

    // Place the original point on the plan: copies must stay unplaced.
    let floor = doc.floors[0].id;
    run(
        &mut doc,
        Command::Place {
            floor,
            what: Placed::Point {
                point: orig_point.id,
            },
            x: 100,
            y: 100,
            angle: 0,
        },
    );

    // 1. PasteCircuit under head differential, right after c2 (at = 1).
    run(
        &mut doc,
        Command::PasteCircuit {
            holder: head,
            at: 1,
            circuit: orig_circuit.clone(),
        },
    );
    let head_circuits: Vec<Id> = doc
        .circuits
        .iter()
        .filter(|c| c.differential == head)
        .map(|c| c.id)
        .collect();
    assert_eq!(head_circuits.len(), 2);
    assert_eq!(head_circuits[0], c2);
    let pasted_c = doc.circuit(head_circuits[1]).unwrap();
    assert_ne!(pasted_c.id, orig_circuit.id);
    assert_eq!(pasted_c.name, "Prises cuisine");
    assert_eq!(pasted_c.branches[0].items[0].per_box, 2);
    assert_ne!(pasted_c.branches[0].id, orig_branch.id);
    assert_ne!(pasted_c.branches[0].items[0].id, orig_point.id);
    assert_eq!(
        crate::plan::placed(
            &doc,
            Placed::Point {
                point: pasted_c.branches[0].items[0].id
            }
        ),
        0
    );

    // Three-phase circuit pasted into a single-phase document resets three_phase.
    run(
        &mut doc,
        Command::SetNetwork {
            network: Network::Mono230,
        },
    );
    let mut tri_circuit = orig_circuit.clone();
    tri_circuit.three_phase = true;
    run(
        &mut doc,
        Command::PasteCircuit {
            holder: d,
            at: 0,
            circuit: tri_circuit,
        },
    );
    let pasted_tri = doc
        .circuits
        .iter()
        .find(|c| c.differential == d && c.id != c1)
        .unwrap();
    assert!(!pasted_tri.three_phase);

    // 2. PasteBranch into c2 at position 0.
    run(
        &mut doc,
        Command::PasteBranch {
            circuit: c2,
            at: 0,
            branch: orig_branch.clone(),
        },
    );
    let c2_ref = doc.circuit(c2).unwrap();
    assert_eq!(c2_ref.branches.len(), 2);
    assert_ne!(c2_ref.branches[0].id, orig_branch.id);
    assert_eq!(c2_ref.branches[0].items[0].per_box, 2);

    // 3. PasteItem into c2's first branch at position 1.
    let target_branch = c2_ref.branches[0].id;
    run(
        &mut doc,
        Command::PasteItem {
            branch: target_branch,
            at: 1,
            point: orig_point.clone(),
        },
    );
    let target_b = doc.branch(target_branch).unwrap();
    assert_eq!(target_b.items.len(), 2);
    assert_ne!(target_b.items[1].id, orig_point.id);
    assert_eq!(target_b.items[1].per_box, 2);

    // File validation round-trip passes.
    assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);

    // Invalid payloads and sub-board feeds are refused.
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    assert_eq!(
        apply(
            &mut doc,
            &Command::PasteBranch {
                circuit: feed,
                at: 0,
                branch: orig_branch.clone(),
            }
        ),
        Err(CoreError::BoardInUse)
    );
    let mut bad_circuit = orig_circuit.clone();
    bad_circuit.breaker_a = 999;
    assert_eq!(
        apply(
            &mut doc,
            &Command::PasteCircuit {
                holder: d,
                at: 0,
                circuit: bad_circuit,
            }
        ),
        Err(CoreError::InvalidValue)
    );
    let mut bad_point = orig_point.clone();
    bad_point.kind = "not_a_real_kind".into();
    assert_eq!(
        apply(
            &mut doc,
            &Command::PasteItem {
                branch: target_branch,
                at: 0,
                point: bad_point,
            }
        ),
        Err(CoreError::InvalidValue)
    );
}

#[test]
fn cone_motion_detectors_switch_orient_and_enter_legend_and_pdf() {
    let mut doc = Document::new();
    let (_, br, ids) = wired(&mut doc, &["control_detector_wide", "light"]);
    let detector = ids[0];
    let light = ids[1];
    let g = &doc.branch(br).unwrap().groups()[0];
    assert_eq!(g.controls, vec![detector]);
    assert_eq!(g.out1, vec![light]);

    // Placed on the position plan with an explicit angle, and mounted apex-to-wall (`turn = 180`).
    let floor = doc.floors[0].id;
    run(
        &mut doc,
        Command::Place {
            floor,
            what: Placed::Point { point: detector },
            x: 200,
            y: 120,
            angle: 135,
        },
    );
    let m = crate::plan::mount(&doc, Placed::Point { point: detector }).unwrap();
    assert_eq!(m.turn, 180);
    assert_eq!(m.offset_cm, 18);

    // Appears in both the single-line legend and the position plan legend.
    let labels = crate::labels::compute(&doc);
    let scene = crate::layout::unifilaire(&doc, &labels);
    assert!(scene.legend.contains(&"control_detector_wide".to_string()));
    assert!(
        crate::plan::legend(&doc, &doc.floors[0]).contains(&"control_detector_wide".to_string())
    );

    // Switching beam to narrow keeps its placement and orientation on the plan.
    run(
        &mut doc,
        Command::SetSwitchKind {
            point: detector,
            kind: "control_detector_narrow".into(),
        },
    );
    assert_eq!(doc.floors[0].placements.len(), 1);
    assert_eq!(doc.floors[0].placements[0].angle, 135);
    let labels = crate::labels::compute(&doc);
    let pages = crate::layout::printed(&doc, &labels);
    let rows = crate::listing::rows(&doc, &labels);
    let texts = crate::dossier::Texts::new();
    let sheets = crate::dossier::sheets(&doc, &pages, &rows, &texts);
    let pictures = crate::picture::Pictures::new();
    let pdf = crate::pdf::document(&sheets, &pages, &texts, false, "Test", &pictures);
    assert!(pdf.starts_with("%PDF-1.4"));
    assert!(
        crate::plan::legend(&doc, &doc.floors[0]).contains(&"control_detector_narrow".to_string())
    );

    // Exports to Trikker as a motion detector.
    let (xml, _) =
        crate::trikker::export(&doc, &pictures, &texts, "2026-12-15T12:00:00+01:00", "fr");
    assert!(xml.contains("<Bewegingsdetector"));
}

#[test]
fn elements_chosen_together_move_side_by_side_in_reading_order() {
    let mut doc = Document::new();
    let (a, b1, ids) = wired(&mut doc, &["socket", "fridge", "socket"]);
    let [s1, fridge, s2] = ids[..] else { panic!() };
    let d = child(&doc);
    let c = circuit(&mut doc, d, Some("light"));
    let lone = point_ids(&doc, c)[0];
    let target = doc.circuit(c).unwrap().branches[0].id;
    // Named out of order, and one twice: they arrive in the order of the diagram, each once.
    run(
        &mut doc,
        Command::MoveItems {
            points: vec![fridge, s1, s1],
            branch: target,
            at: 0,
        },
    );
    assert_eq!(shape(&doc, c), vec![vec![s1, fridge, lone]]);
    assert_eq!(shape(&doc, a), vec![vec![s2]]);
    // From two circuits at once; the branch they leave, emptied, goes.
    run(
        &mut doc,
        Command::MoveItems {
            points: vec![s2, lone],
            branch: target,
            at: 1,
        },
    );
    assert_eq!(shape(&doc, c), vec![vec![s1, s2, lone, fridge]]);
    assert!(shape(&doc, a).is_empty());
    assert!(doc.branch(b1).is_none());
    // Dropped onto their own place, nothing moves.
    let before = doc.clone();
    for at in 1..=3 {
        run(
            &mut doc,
            Command::MoveItems {
                points: vec![lone, s2],
                branch: target,
                at,
            },
        );
        assert_eq!(doc, before, "at {at}");
    }
}

#[test]
fn elements_chosen_together_are_refused_all_or_nothing() {
    let mut doc = Document::new();
    let (_, full, _) = wired(&mut doc, &["socket"; 7]);
    let (_, _, two) = wired(&mut doc, &["socket", "socket"]);
    let before = doc.clone();
    let mut probe = doc.clone();
    assert_eq!(
        apply(
            &mut probe,
            &Command::MoveItems {
                points: two.clone(),
                branch: full,
                at: 0,
            },
        ),
        Err(CoreError::BranchFull)
    );
    for cmd in [
        Command::MoveItems {
            points: vec![],
            branch: full,
            at: 0,
        },
        Command::MoveItems {
            points: vec![two[0], 999_999],
            branch: full,
            at: 0,
        },
        Command::MoveItems {
            points: two.clone(),
            branch: full,
            at: 99,
        },
        Command::RemoveItems {
            points: vec![two[0]; MAX_PICKED + 1],
        },
    ] {
        let mut probe = doc.clone();
        assert!(apply(&mut probe, &cmd).is_err(), "{cmd:?}");
    }
    assert_eq!(doc, before);
}

#[test]
fn a_chosen_switch_brings_what_it_switches() {
    let mut doc = Document::new();
    let (a, _, ids) = wired(&mut doc, &["control_switch", "light", "socket"]);
    let [sw, light, socket] = ids[..] else {
        panic!()
    };
    let (b, target, ids) = wired(&mut doc, &["socket", "fridge"]);
    let [other, fridge] = ids[..] else { panic!() };
    run(
        &mut doc,
        Command::MoveItems {
            points: vec![fridge, sw],
            branch: target,
            at: 1,
        },
    );
    assert_eq!(shape(&doc, b), vec![vec![other, sw, light, fridge]]);
    assert_eq!(shape(&doc, a), vec![vec![socket]]);
    // Removed together, a switch goes alone: what it switched stays.
    run(
        &mut doc,
        Command::RemoveItems {
            points: vec![sw, other, socket],
        },
    );
    assert_eq!(shape(&doc, b), vec![vec![light, fridge]]);
    assert!(shape(&doc, a).is_empty());
}

#[test]
fn elements_chosen_together_make_one_new_branch() {
    let mut doc = Document::new();
    let (a, _, ids) = wired(&mut doc, &["socket", "fridge", "socket"]);
    let [s1, fridge, s2] = ids[..] else { panic!() };
    run(
        &mut doc,
        Command::AddBranch {
            circuit: a,
            kind: "light".into(),
        },
    );
    let light = shape(&doc, a)[1][0];
    // Places counted before anything moves: the light's branch, emptied, goes; the new one stands after the first.
    run(
        &mut doc,
        Command::DetachItems {
            points: vec![light, fridge],
            circuit: a,
            at: 2,
        },
    );
    assert_eq!(shape(&doc, a), vec![vec![s1, s2], vec![fridge, light]]);
    // Into another circuit, never onto the feed of a sub-board.
    let d = child(&doc);
    let (feed, _) = sub_board(&mut doc, d, "Garage");
    let mut probe = doc.clone();
    assert_eq!(
        apply(
            &mut probe,
            &Command::DetachItems {
                points: vec![s1],
                circuit: feed,
                at: 0,
            },
        ),
        Err(CoreError::BoardInUse)
    );
    let c = circuit(&mut doc, d, None);
    run(
        &mut doc,
        Command::DetachItems {
            points: vec![s2, s1],
            circuit: c,
            at: 0,
        },
    );
    assert_eq!(shape(&doc, c), vec![vec![s1, s2]]);
    assert_eq!(shape(&doc, a), vec![vec![fridge, light]]);
    file::validate(&doc).unwrap();
}
