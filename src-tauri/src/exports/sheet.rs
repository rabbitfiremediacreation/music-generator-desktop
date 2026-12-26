//! A sheet to play from as PDF.
use super::{
    fonts::Fonts,
    page::{self, Line},
    staff::Staff,
};
use crate::error::{message, Result};
use krilla::{metadata::Metadata, page::PageSettings, Document};

/// A sheet that the webview has broken into pages.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sheet {
    title: String,
    /// Names the model the music comes from.
    notice: Line,
    pages: Vec<Page>,
}

/// Lines of text with staves below them.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    lines: Vec<Line>,
    #[serde(default)]
    staves: Vec<Staff>,
}

impl Page {
    fn text(&self) -> impl Iterator<Item = &Line> {
        let staves = self.staves.iter().flat_map(Staff::text);
        self.lines.iter().chain(staves)
    }
}

impl Sheet {
    pub(super) fn pdf(&self) -> Result<Vec<u8>> {
        let lines = self.pages.iter().flat_map(Page::text);
        let lines = lines.chain([&self.notice]);
        let text = lines.flatten().flat_map(|run| run.text.chars());
        let fonts = Fonts::find(text.chain(page::footer_characters()))?;
        let mut document = Document::new();
        document.set_metadata(
            Metadata::new()
                .title(self.title.clone())
                .creator(page::APP.to_owned()),
        );
        for (index, content) in self.pages.iter().enumerate() {
            let settings = PageSettings::from_wh(page::WIDTH, page::HEIGHT)
                .ok_or_else(|| message("Invalid page size"))?;
            let mut page = document.start_page_with(settings);
            let mut surface = page.surface();
            let mut top = page::draw_lines(&mut surface, &fonts, &content.lines);
            for staff in &content.staves {
                top = staff.draw(&mut surface, &fonts, top)?;
            }
            let number = format!("{}/{}", index + 1, self.pages.len());
            page::draw_footer(&mut surface, &fonts, &self.notice, &number);
            surface.finish();
            page.finish();
        }
        document
            .finish()
            .map_err(|error| message(format!("Could not write the PDF: {error:?}")))
    }
}
