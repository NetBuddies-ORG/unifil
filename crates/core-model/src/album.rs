//! The pictures of the 3D view printed at the end of the dossier (`docs/adr/0054-images-3d-dans-le-dossier.md`): a bonus
//! for the client. The interface draws them, since the core has no 3D; here they are checked, kept beside the document
//! for as long as they show it as it is, and never written to a file.

use serde::Deserialize;

use crate::command::CoreError;
use crate::model::{Board, Circuit, Document, Floor, Id};
use crate::picture::{self, Pictures};

/// Most pictures of one dossier, and their weight together as base64 text.
pub const MAX_SHOTS: usize = 400;
pub const MAX_ALBUM_B64: usize = picture::MAX_PICTURES_B64;

/// A picture drawn by the interface: a level as a whole (no `room`), or one of its rooms. JPEG in base64.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(test, ts(rename = "AlbumShot"))]
pub struct Shot {
    pub floor: Id,
    pub room: Option<Id>,
    /// Every lamp lit; by day otherwise.
    pub night: bool,
    /// The lamps of the room lit, for want of a window: its only picture, day and night looking alike.
    pub lit: bool,
    pub data: String,
}

/// A picture once checked; its content is in `Album::pictures`.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub floor: Id,
    pub room: Option<Id>,
    pub night: bool,
    pub lit: bool,
    pub picture: String,
    pub width: u32,
    pub height: u32,
}

/// What a picture shows of the document. The rest (address, paper, options of the dossier) changes no picture.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    floors: Vec<Floor>,
    circuits: Vec<Circuit>,
    boards: Vec<Board>,
}

impl Shown {
    fn of(doc: &Document) -> Self {
        Shown {
            floors: doc.floors.clone(),
            circuits: doc.circuits.clone(),
            boards: doc.boards.clone(),
        }
    }
    fn still(&self, doc: &Document) -> bool {
        self.floors == doc.floors && self.circuits == doc.circuits && self.boards == doc.boards
    }
}

#[derive(Default)]
pub struct Album {
    /// What was handed out to be drawn, until the pictures come back.
    asked: Option<Shown>,
    /// What the pictures kept show.
    drawn: Option<Shown>,
    shots: Vec<Kept>,
    pictures: Pictures,
}

/// The levels worth a picture: those with walls.
pub fn floors(doc: &Document) -> impl Iterator<Item = &Floor> {
    doc.floors.iter().filter(|f| !f.walls.is_empty())
}

impl Album {
    pub fn start(&mut self, doc: &Document) {
        self.asked = Some(Shown::of(doc));
    }

    /// Takes the pictures of what was last handed out, all or none.
    pub fn fill(&mut self, shots: Vec<Shot>) -> Result<(), CoreError> {
        let shown = self.asked.take().ok_or(CoreError::InvalidValue)?;
        if shots.len() > MAX_SHOTS
            || shots.iter().map(|s| s.data.len()).sum::<usize>() > MAX_ALBUM_B64
        {
            return Err(CoreError::PictureTooLarge);
        }
        let mut kept = Vec::with_capacity(shots.len());
        let mut pictures = Pictures::new();
        for shot in shots {
            let known = shown.floors.iter().any(|f| {
                f.id == shot.floor
                    && shot
                        .room
                        .is_none_or(|room| f.rooms.iter().any(|r| r.id == room))
            });
            if !known {
                return Err(CoreError::UnknownPlanItem);
            }
            let (key, picture) = picture::check(&shot.data)?;
            // The PDF only carries JPEG.
            if picture.mime != "image/jpeg" {
                return Err(CoreError::PictureNotSupported);
            }
            kept.push(Kept {
                floor: shot.floor,
                room: shot.room,
                night: shot.night,
                lit: shot.lit,
                picture: key.clone(),
                width: picture.width,
                height: picture.height,
            });
            pictures.insert(key, picture);
        }
        self.drawn = Some(shown);
        self.shots = kept;
        self.pictures = pictures;
        Ok(())
    }

    fn fresh(&self, doc: &Document) -> bool {
        self.drawn.as_ref().is_some_and(|d| d.still(doc))
    }

    /// The pictures to print: none unless the dossier asks for them and they show the installation as it is.
    pub fn shots(&self, doc: &Document) -> &[Kept] {
        if doc.meta.dossier_pictures && self.fresh(doc) {
            &self.shots
        } else {
            &[]
        }
    }

    /// The dossier asks for pictures that are still to draw.
    pub fn due(&self, doc: &Document) -> bool {
        doc.meta.dossier_pictures && floors(doc).next().is_some() && !self.fresh(doc)
    }

    pub fn pictures(&self) -> &Pictures {
        &self.pictures
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::engine::{Engine, Request, Screen};
    use crate::picture::tests::{jpeg, png};

    fn run(e: &mut Engine, command: Command) {
        e.handle(Request::Apply { command }).unwrap();
    }

    /// The dossier screen of a level with a wall and two rooms, pictures asked for.
    fn engine() -> (Engine, Id, Vec<Id>) {
        let mut e = Engine::new();
        let floor = e.document().floors[0].id;
        let wall = serde_json::json!({"type": "add_wall", "floor": floor, "x1": 0, "y1": 0, "x2": 400, "y2": 0});
        run(&mut e, serde_json::from_value(wall).unwrap());
        for (name, x) in [("Salon", 100), ("Garage", 300)] {
            let name = name.to_string();
            run(
                &mut e,
                Command::AddRoom {
                    floor,
                    name,
                    x,
                    y: 100,
                },
            );
        }
        let rooms = e.document().floors[0].rooms.iter().map(|r| r.id).collect();
        let show = Request::Show {
            screen: Screen::Dossier,
            floor: None,
        };
        e.handle(show).unwrap();
        (e, floor, rooms)
    }

    fn shot(floor: Id, room: Option<Id>, night: bool, w: u16) -> Shot {
        Shot {
            floor,
            room,
            night,
            // Room pictures 1603 px wide stand for a room without a window.
            lit: w == 1603,
            data: jpeg(w, 1000),
        }
    }

    /// The level, the first room by day and by night, the second by day only.
    fn shots(floor: Id, rooms: &[Id]) -> Vec<Shot> {
        vec![
            shot(floor, None, false, 1600),
            shot(floor, Some(rooms[0]), false, 1601),
            shot(floor, Some(rooms[0]), true, 1602),
            shot(floor, Some(rooms[1]), false, 1603),
        ]
    }

    fn draw(e: &mut Engine, shots: Vec<Shot>) -> Result<Option<String>, CoreError> {
        e.handle(Request::AlbumPlans).unwrap();
        e.handle(Request::SetAlbum { shots })
    }

    fn sheets(e: &Engine) -> String {
        serde_json::to_string(&e.view().sheets).unwrap()
    }

    fn pdf(e: &mut Engine) -> String {
        e.handle(Request::Pdf).unwrap().unwrap()
    }

    #[test]
    fn the_pictures_end_the_dossier_only_when_asked_for() {
        let (mut e, floor, rooms) = engine();
        let (plain, plain_pdf) = (sheets(&e), pdf(&mut e));
        let before = e.view().sheets.len();
        assert!(!e.view().album_due);
        run(&mut e, Command::SetDossierPictures { on: true });
        assert!(e.view().album_due);
        assert_eq!(
            sheets(&e),
            plain,
            "nothing drawn yet: the dossier goes without"
        );
        draw(&mut e, shots(floor, &rooms)).unwrap();
        let view = e.view();
        assert!(!view.album_due);
        assert_eq!(view.sheets.len(), before + 3);
        // Two pictures on an upright page, one on a page lying down.
        let upright: Vec<bool> = view.sheets.iter().map(|s| s.height > s.width).collect();
        assert_eq!(upright[before..], [false, true, false]);
        let last = format!("{:?}", view.sheets.last().unwrap());
        assert!(
            last.contains("Garage")
                && last.contains("dossier.albumDayLit")
                && !last.contains("block.signature")
        );
        // Every picture stays on its page.
        for s in &view.sheets[before..] {
            for i in &s.items {
                if let crate::dossier::Item::Image { x, y, w, h, .. } = i {
                    assert!(x - w / 2.0 >= 0.0 && x + w / 2.0 <= s.width);
                    assert!(y - h / 2.0 >= 80.0 && y + h / 2.0 <= s.height - 40.0);
                }
            }
        }
        let printed = pdf(&mut e);
        assert_eq!(printed.matches("/Subtype /Image").count(), 4);
        assert_eq!(printed.matches("/MediaBox [0 0 595.28 841.89]").count(), 1);
        assert!(printed.contains(&format!("/Count {} ", before + 3)));
        // The preview finds each picture by its key.
        let key = view
            .sheets
            .last()
            .and_then(|s| {
                s.items.iter().find_map(|i| match i {
                    crate::dossier::Item::Image { picture, .. } => Some(picture.clone()),
                    _ => None,
                })
            })
            .unwrap();
        let url = e.handle(Request::Picture { key }).unwrap().unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,"));
        run(&mut e, Command::SetDossierPictures { on: false });
        assert_eq!((sheets(&e), pdf(&mut e)), (plain, plain_pdf));
    }

    #[test]
    fn the_pictures_go_as_soon_as_the_installation_changes_and_never_into_the_file() {
        let (mut e, floor, rooms) = engine();
        run(&mut e, Command::SetDossierPictures { on: true });
        draw(&mut e, shots(floor, &rooms)).unwrap();
        // The paper changes no picture.
        run(&mut e, Command::SetPaper { a3: true });
        assert!(!e.view().album_due);
        let rename = |name: &str| Command::RenameRoom {
            room: rooms[0],
            name: name.into(),
        };
        run(&mut e, rename("Séjour"));
        assert!(e.view().album_due);
        assert!(!sheets(&e).contains("Garage"));
        e.handle(Request::Undo).unwrap();
        assert!(!e.view().album_due, "back to what they show");
        // Changed while the interface was drawing: those pictures are already out of date.
        e.handle(Request::AlbumPlans).unwrap();
        run(&mut e, rename("Séjour"));
        let shots = shots(floor, &rooms);
        e.handle(Request::SetAlbum { shots }).unwrap();
        assert!(e.view().album_due);
        let file = e.handle(Request::Save).unwrap().unwrap();
        assert!(file.contains("\"dossier_pictures\": true") && !file.contains(&jpeg(1600, 1000)));
        e.handle(Request::Open { file }).unwrap();
        assert!(e.document().meta.dossier_pictures && e.view().album_due);
    }

    #[test]
    fn a_picture_that_does_not_fit_is_refused() {
        let (mut e, floor, rooms) = engine();
        run(&mut e, Command::SetDossierPictures { on: true });
        let one = shot(floor, None, false, 1600);
        let unasked = e.handle(Request::SetAlbum {
            shots: vec![one.clone()],
        });
        assert_eq!(unasked.unwrap_err(), CoreError::InvalidValue);
        let stranger = shot(floor, Some(9999), false, 1600);
        assert_eq!(
            draw(&mut e, vec![stranger]).unwrap_err(),
            CoreError::UnknownPlanItem
        );
        for data in [png(1600, 1000), String::from("PHN2Zz4=")] {
            let bad = Shot {
                data,
                ..one.clone()
            };
            assert_eq!(
                draw(&mut e, vec![bad]).unwrap_err(),
                CoreError::PictureNotSupported
            );
        }
        let many = vec![one; MAX_SHOTS + 1];
        assert_eq!(draw(&mut e, many).unwrap_err(), CoreError::PictureTooLarge);
        assert!(e.view().album_due, "nothing kept");
        // A night without its day has no page.
        let before = e.view().sheets.len();
        draw(&mut e, vec![shot(floor, Some(rooms[0]), true, 1600)]).unwrap();
        assert_eq!(e.view().sheets.len(), before);
    }

    #[test]
    fn a_format_32_file_opens_without_pictures() {
        let doc = Document::new();
        let old = crate::file::write(&doc).replace(
            &format!("\"format\": {}", crate::model::FORMAT_VERSION),
            "\"format\": 32",
        );
        assert!(!crate::file::read(&old).unwrap().meta.dossier_pictures);
        let mut asked = doc;
        asked.meta.dossier_pictures = true;
        let lying = crate::file::write(&asked).replace(
            &format!("\"format\": {}", crate::model::FORMAT_VERSION),
            "\"format\": 32",
        );
        assert_eq!(
            crate::file::read(&lying).unwrap_err(),
            CoreError::FileDamaged
        );
    }
}
