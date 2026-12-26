//! Fonts of this computer for a PDF. The app ships none, so it takes what the system has.
use crate::error::{message, Result};
use fontdb::{Database, Family, Query, Style, Weight, ID};
use krilla::text::Font;
use std::collections::BTreeSet;

const FIXED_WIDTH: [Family; 5] = [
    Family::Name("Menlo"),
    Family::Name("Consolas"),
    Family::Name("DejaVu Sans Mono"),
    Family::Name("Liberation Mono"),
    Family::Monospace,
];

struct Face {
    font: Font,
    characters: BTreeSet<char>,
}

/// A font with a fixed width, and others for the characters it lacks.
pub(super) struct Fonts {
    main: Font,
    others: Vec<Face>,
    /// Width of a column at a font size of 1.
    pub(super) column: f32,
}

impl Fonts {
    /// Find fonts for the text. Characters that no font has stay with the main font.
    pub(super) fn find(text: impl Iterator<Item = char>) -> Result<Self> {
        let mut system = Database::new();
        system.load_system_fonts();
        let main = fixed_width(&system).ok_or_else(|| message("No font with a fixed width"))?;
        let column = with_face(&system, main, |face| {
            let glyph = face.glyph_index('0')?;
            Some(f32::from(face.glyph_hor_advance(glyph)?) / f32::from(face.units_per_em()))
        })
        .ok_or_else(|| message("Could not read the font"))?;
        let text = text.collect();
        let mut missing = &text - &covered(&system, main, &text);
        let mut others = Vec::new();
        while let Some((id, characters)) = best_match(&system, &missing) {
            missing = &missing - &characters;
            let font = load(&system, id)?;
            others.push(Face { font, characters });
        }
        Ok(Self {
            main: load(&system, main)?,
            others,
            column,
        })
    }

    /// Split a text where the font changes.
    pub(super) fn split<'a>(
        &'a self,
        text: &'a [char],
    ) -> impl Iterator<Item = (&'a Font, String)> {
        text.chunk_by(|a, b| self.other(*a) == self.other(*b))
            .map(|part| {
                let font = self
                    .other(part[0])
                    .map_or(&self.main, |index| &self.others[index].font);
                (font, part.iter().collect())
            })
    }

    fn other(&self, character: char) -> Option<usize> {
        self.others
            .iter()
            .position(|face| face.characters.contains(&character))
    }
}

fn fixed_width(system: &Database) -> Option<ID> {
    let query = Query {
        families: &FIXED_WIDTH,
        ..Query::default()
    };
    system.query(&query).or_else(|| {
        let mut upright = system.faces().filter(|face| is_regular(face));
        upright.find(|face| face.monospaced).map(|face| face.id)
    })
}

fn is_regular(face: &fontdb::FaceInfo) -> bool {
    face.style == Style::Normal && face.weight == Weight::NORMAL
}

/// The font with most of these characters, so that a text does not mix more fonts than it needs.
fn best_match(system: &Database, missing: &BTreeSet<char>) -> Option<(ID, BTreeSet<char>)> {
    if missing.is_empty() {
        return None;
    }
    system
        .faces()
        .filter(|face| is_regular(face) && !face.post_script_name.contains("LastResort"))
        .map(|face| (face.id, covered(system, face.id, missing)))
        .filter(|(_, characters)| !characters.is_empty())
        .max_by_key(|(_, characters)| characters.len())
}

/// The characters a font can draw. A font that forbids embedding or has only bitmaps draws none.
fn covered(system: &Database, id: ID, text: &BTreeSet<char>) -> BTreeSet<char> {
    with_face(system, id, |face| {
        let tables = face.tables();
        let has_outlines = tables.glyf.is_some() || tables.cff.is_some() || tables.cff2.is_some();
        let is_restricted = face.permissions() == Some(ttf_parser::Permissions::Restricted);
        (has_outlines && !is_restricted).then(|| {
            let has_glyph = |character: &char| face.glyph_index(*character).is_some();
            text.iter().copied().filter(has_glyph).collect()
        })
    })
    .unwrap_or_default()
}

fn with_face<T>(
    system: &Database,
    id: ID,
    read: impl FnOnce(&ttf_parser::Face) -> Option<T>,
) -> Option<T> {
    system.with_face_data(id, |data, index| {
        read(&ttf_parser::Face::parse(data, index).ok()?)
    })?
}

fn load(system: &Database, id: ID) -> Result<Font> {
    system
        .with_face_data(id, |data, index| Font::new(data.to_vec().into(), index))
        .flatten()
        .ok_or_else(|| message("Could not read the font"))
}
