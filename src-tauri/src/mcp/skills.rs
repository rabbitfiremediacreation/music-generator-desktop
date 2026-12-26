//! Built-in agent workflows served through the MCP skills extension (SEP-2640).
//!
//! Each skill is one embedded `SKILL.md` whose frontmatter names and describes it. The files are
//! served at `skill://<name>/SKILL.md` through `resources/read`.
use rmcp::model::{
    GetSkillResult, ListSkillsResult, ReadResourceResult, Resource, ResourceContents, Skill,
    SkillFrontmatter, SkillResource, SkillResources,
};
use rmcp::ErrorData;
use std::sync::OnceLock;

const MARKDOWN: &str = "text/markdown";

const DOCUMENTS: &[&str] = &[
    include_str!("skills/create-music.md"),
    include_str!("skills/stem-mix.md"),
    include_str!("skills/report-problem.md"),
];

struct Entry {
    skill: Skill,
    text: &'static str,
}

fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| DOCUMENTS.iter().map(|text| entry(text)).collect())
}

fn entry(text: &'static str) -> Entry {
    let (name, description) = frontmatter(text).expect("skills start with name and description");
    let uri = format!("skill://{name}/SKILL.md");
    let file = SkillResource::from_bytes(uri.clone(), text.as_bytes());
    Entry {
        skill: Skill::new(
            uri,
            SkillFrontmatter::new(name, description),
            SkillResources::Files(vec![file]),
        ),
        text,
    }
}

/// Read `name` and `description` from a leading `---` YAML block of single-line scalars.
///
/// Line-based so a CRLF checkout still parses; `.gitattributes` keeps the embedded bytes LF.
fn frontmatter(text: &str) -> Option<(&str, &str)> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let block: Vec<_> = lines.take_while(|line| line.trim_end() != "---").collect();
    let field = |key: &str| {
        block
            .iter()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
            .map(str::trim)
    };
    Some((field("name")?, field("description")?))
}

pub fn list() -> ListSkillsResult {
    ListSkillsResult::with_all_items(entries().iter().map(|e| e.skill.clone()).collect())
}

pub fn get(uri: &str) -> Result<GetSkillResult, ErrorData> {
    entries()
        .iter()
        .find(|entry| entry.skill.uri == uri)
        .map(|entry| GetSkillResult::new(entry.skill.clone()))
        .ok_or_else(|| ErrorData::invalid_params("Unknown Music Generator skill", None))
}

/// Skill files appear next to the JSON resources so clients without the extension find them too.
pub fn resources() -> Vec<Resource> {
    entries()
        .iter()
        .map(|entry| {
            serde_json::from_value(serde_json::json!({
                "uri": entry.skill.uri, "name": entry.skill.name(),
                "description": entry.skill.frontmatter.description, "mimeType": MARKDOWN,
                "size": entry.text.len()
            }))
            .expect("static skill resource")
        })
        .collect()
}

pub fn read(uri: &str) -> Option<ReadResourceResult> {
    let entry = entries().iter().find(|entry| entry.skill.uri == uri)?;
    Some(ReadResourceResult::new(vec![ResourceContents::text(
        entry.text, uri,
    )
    .with_mime_type(MARKDOWN)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_skill_is_valid_and_readable() {
        let skills = list().skills;
        assert_eq!(skills.len(), DOCUMENTS.len());
        rmcp::model::validate_skills(&skills).unwrap();
        for skill in &skills {
            let SkillResources::Files(files) = &skill.resources else {
                panic!("static skills list their files");
            };
            let ResourceContents::TextResourceContents { text, .. } =
                &read(&skill.uri).unwrap().contents[0]
            else {
                panic!("skills are text");
            };
            files[0].verify(text.as_bytes()).unwrap();
            assert_eq!(get(&skill.uri).unwrap().skill, *skill);
        }
        assert!(get("skill://unknown/SKILL.md").is_err());
        assert!(read("skill://unknown/SKILL.md").is_none());
    }

    #[test]
    fn frontmatter_parses_lf_and_crlf_documents() {
        for text in [
            "---\nname: demo\ndescription: A demo.\n---\n# Body\n",
            "---\r\nname: demo\r\ndescription: A demo.\r\n---\r\n# Body\r\n",
        ] {
            assert_eq!(frontmatter(text), Some(("demo", "A demo.")));
        }
        assert_eq!(frontmatter("# No frontmatter\n"), None);
    }

    #[test]
    fn the_music_workflow_teaches_explicit_export_formats() {
        let text = DOCUMENTS[0];
        assert_eq!(frontmatter(text).unwrap().0, "create-music");
        assert!(text.contains("\"format\":\"mp3_320\""));
    }
}
