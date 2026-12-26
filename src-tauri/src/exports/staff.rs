//! A line of sheet music, drawn from the shapes the webview engraved.
use super::{
    fonts::Fonts,
    page::{self, Line},
};
use crate::error::{message, Result};
use krilla::{
    geom::{Path, PathBuilder},
    surface::Surface,
};
use kurbo::{Affine, BezPath, PathEl};

/// Lengths count in units of the drawing, which spans the page at this `width`.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Staff {
    width: f32,
    height: f32,
    shapes: Vec<Shape>,
    texts: Vec<Text>,
}

/// A filled outline as SVG path data, with the matrix that puts it in place.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Shape {
    path: String,
    matrix: [f64; 6],
}

/// A chord or the name of a section.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    line: Line,
    x: f32,
    y: f32,
    size: f32,
    centred: bool,
}

impl Staff {
    pub(super) fn text(&self) -> impl Iterator<Item = &Line> {
        self.texts.iter().map(|text| &text.line)
    }

    /// Draw the staff below `top` and return where it ends.
    pub(super) fn draw(&self, surface: &mut Surface, fonts: &Fonts, top: f32) -> Result<f32> {
        let scale = (page::RIGHT - page::LEFT) / self.width;
        let place =
            Affine::translate((page::LEFT.into(), top.into())) * Affine::scale(scale.into());
        surface.set_fill(Some(page::solid(page::BLACK)));
        for shape in &self.shapes {
            let outline = BezPath::from_svg(&shape.path)
                .map_err(|error| message(format!("Could not read the notes: {error}")))?;
            if let Some(path) = path(place * Affine::new(shape.matrix) * outline) {
                surface.draw_path(&path);
            }
        }
        for text in &self.texts {
            let size = text.size * scale;
            let columns = text
                .line
                .last()
                .map_or(0, |run| usize::from(run.column) + run.text.chars().count());
            let width = columns as f32 * fonts.column * size;
            let left = page::LEFT + text.x * scale - if text.centred { width / 2.0 } else { 0.0 };
            let baseline = top + text.y * scale;
            page::draw_line(surface, fonts, &text.line, (left, baseline), size);
        }
        Ok(top + self.height * scale)
    }
}

/// `None` for an outline without any area.
fn path(outline: BezPath) -> Option<Path> {
    let mut path = PathBuilder::new();
    for element in outline {
        match element {
            PathEl::MoveTo(to) => path.move_to(to.x as f32, to.y as f32),
            PathEl::LineTo(to) => path.line_to(to.x as f32, to.y as f32),
            PathEl::QuadTo(a, to) => path.quad_to(a.x as f32, a.y as f32, to.x as f32, to.y as f32),
            PathEl::CurveTo(a, b, to) => path.cubic_to(
                a.x as f32,
                a.y as f32,
                b.x as f32,
                b.y as f32,
                to.x as f32,
                to.y as f32,
            ),
            PathEl::ClosePath => path.close(),
        }
    }
    path.finish()
}
