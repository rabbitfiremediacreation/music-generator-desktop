//! What every page of a sheet looks like: its text, and a footer that names the app and the model.
use super::fonts::Fonts;
use krilla::{
    color::rgb,
    geom::{Path, PathBuilder, Point, Rect},
    paint::Fill,
    surface::Surface,
    text::TextDirection,
};

pub(super) const APP: &str = "Music Generator";
const MM: f32 = 72.0 / 25.4;
pub(super) const WIDTH: f32 = 210.0 * MM;
pub(super) const HEIGHT: f32 = 297.0 * MM;
pub(super) const LEFT: f32 = 15.0 * MM;
pub(super) const RIGHT: f32 = WIDTH - LEFT;
const TOP: f32 = 12.0 * MM;
/// From the top of a line to its baseline.
const BASELINE: f32 = 3.6 * MM;
const LINE: f32 = 5.0 * MM;
const TEXT_SIZE: f32 = 10.5;
const NOTICE_SIZE: f32 = 7.0;
const LOGO_SIZE: f32 = 7.0 * MM;
const LOGO_TOP: f32 = HEIGHT - 10.0 * MM - LOGO_SIZE;
const BRAND_LEFT: f32 = LEFT + LOGO_SIZE + 2.5 * MM;

type Color = (u8, u8, u8);
pub(super) const BLACK: Color = (0, 0, 0);
const GREY: Color = (96, 96, 96);
const LOGO_BACK: Color = (0x36, 0x37, 0x37);
const LOGO_WAVE: Color = (0xdd, 0xc8, 0xaa);
/// Heights of the bars in the app icon, which is 84 units wide.
const WAVE: [f32; 6] = [12.0, 28.0, 44.0, 24.0, 36.0, 16.0];

/// Text that starts at a column. The webview knows how many columns a character takes.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextRun {
    pub(super) column: u16,
    pub(super) text: String,
}

pub(crate) type Line = Vec<TextRun>;

/// What a footer can contain besides its notice.
pub(super) fn footer_characters() -> impl Iterator<Item = char> {
    APP.chars().chain('0'..='9').chain(['/'])
}

/// Draw text from the top of the page and return where it ends.
pub(super) fn draw_lines(surface: &mut Surface, fonts: &Fonts, lines: &[Line]) -> f32 {
    surface.set_fill(Some(solid(BLACK)));
    let mut top = TOP;
    for line in lines {
        draw_line(surface, fonts, line, (LEFT, top + BASELINE), TEXT_SIZE);
        top += LINE;
    }
    top
}

pub(super) fn draw_footer(surface: &mut Surface, fonts: &Fonts, notice: &Line, number: &str) {
    draw_logo(surface);
    surface.set_fill(Some(solid(BLACK)));
    draw_text(surface, fonts, APP, (BRAND_LEFT, LOGO_TOP + 3.0 * MM), 9.0);
    surface.set_fill(Some(solid(GREY)));
    let baseline = LOGO_TOP + 6.3 * MM;
    draw_line(surface, fonts, notice, (BRAND_LEFT, baseline), NOTICE_SIZE);
    let width = number.len() as f32 * fonts.column * NOTICE_SIZE;
    draw_text(
        surface,
        fonts,
        number,
        (RIGHT - width, baseline),
        NOTICE_SIZE,
    );
}
pub(super) fn solid((red, green, blue): Color) -> Fill {
    Fill {
        paint: rgb::Color::new(red, green, blue).into(),
        ..Fill::default()
    }
}

/// The app icon: a dark tile with a waveform.
fn draw_logo(surface: &mut Surface) {
    let unit = LOGO_SIZE / 84.0;
    let mut tile = |x: f32, y: f32, width: f32, height: f32, radius: f32, color: Color| {
        let (left, top) = (LEFT + x * unit, LOGO_TOP + y * unit);
        if let Some(path) = rounded(left, top, width * unit, height * unit, radius * unit) {
            surface.set_fill(Some(solid(color)));
            surface.draw_path(&path);
        }
    };
    tile(0.0, 0.0, 84.0, 84.0, 14.0, LOGO_BACK);
    for (index, height) in WAVE.into_iter().enumerate() {
        let left = 16.0 + 9.0 * index as f32;
        tile(left, (84.0 - height) / 2.0, 5.0, height, 2.5, LOGO_WAVE);
    }
}

/// A rectangle with round corners, each drawn as one curve through the corner.
fn rounded(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Option<Path> {
    let area = Rect::from_xywh(x, y, width, height)?;
    let (left, top, right, bottom) = (area.left(), area.top(), area.right(), area.bottom());
    let near = radius * 0.4477;
    let mut path = PathBuilder::new();
    path.move_to(left + radius, top);
    path.line_to(right - radius, top);
    path.cubic_to(right - near, top, right, top + near, right, top + radius);
    path.line_to(right, bottom - radius);
    path.cubic_to(
        right,
        bottom - near,
        right - near,
        bottom,
        right - radius,
        bottom,
    );
    path.line_to(left + radius, bottom);
    path.cubic_to(
        left + near,
        bottom,
        left,
        bottom - near,
        left,
        bottom - radius,
    );
    path.line_to(left, top + radius);
    path.cubic_to(left, top + near, left + near, top, left + radius, top);
    path.close();
    path.finish()
}

pub(super) fn draw_line(
    surface: &mut Surface,
    fonts: &Fonts,
    line: &Line,
    at: (f32, f32),
    size: f32,
) {
    for run in line {
        let left = at.0 + f32::from(run.column) * fonts.column * size;
        draw_text(surface, fonts, &run.text, (left, at.1), size);
    }
}

/// Draw text on the grid of columns, so that another font in between moves nothing behind it.
fn draw_text(surface: &mut Surface, fonts: &Fonts, text: &str, at: (f32, f32), size: f32) {
    let characters: Vec<char> = text.chars().collect();
    let mut left = at.0;
    for (font, part) in fonts.split(&characters) {
        let start = Point::from_xy(left, at.1);
        surface.draw_text(start, font.clone(), size, &part, false, TextDirection::Auto);
        left += part.chars().count() as f32 * fonts.column * size;
    }
}
