//! Hides paths, user names and access keys in text that may become public.
use crate::types::Settings;
use std::path::Path;

/// Square brackets, because GitHub drops unknown names in angle brackets from the text of an issue.
const HIDDEN: &str = "[hidden]";

pub(crate) struct Redactor {
    /// Folders in every spelling logs use, longest first, so nested folders keep their own name.
    folders: Vec<(String, &'static str)>,
}

impl Redactor {
    pub fn new(root: &Path, settings: Option<&Settings>) -> Self {
        let mut folders = Vec::new();
        if let Some(settings) = settings {
            folders.extend(spellings(&settings.models_dir, "[models]"));
            folders.extend(spellings(&settings.songs_dir, "[songs]"));
        }
        folders.extend(spellings(&root.to_string_lossy(), "[app data]"));
        folders.sort_by_key(|(path, _)| std::cmp::Reverse(path.len()));
        Self { folders }
    }

    pub fn apply(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (folder, name) in &self.folders {
            text = text.replace(folder, name);
        }
        for marker in ["/users/", "/home/", "\\users\\", "\\\\users\\\\"] {
            text = hide_after(&text, marker, 1, |c| {
                !matches!(c, '/' | '\\' | '"' | '\'' | '<' | '>' | '|' | ':' | ',') && c != '\n'
            });
        }
        for marker in ["hf_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
            text = hide_after(&text, marker, 16, |c| c.is_ascii_alphanumeric());
        }
        text = hide_after(&text, "github_pat_", 16, |c| {
            c.is_ascii_alphanumeric() || c == '_'
        });
        for marker in ["bearer ", "signature=", "token="] {
            text = hide_after(&text, marker, 1, |c| {
                !c.is_whitespace() && !matches!(c, '"' | '\'' | '&' | ')' | '<')
            });
        }
        text
    }
}

/// JSON doubles backslashes, and some engines write forward slashes on Windows. The root of a drive
/// is part of too many other texts to be replaced.
fn spellings(folder: &str, name: &'static str) -> Vec<(String, &'static str)> {
    let folder = folder.trim_end_matches(['/', '\\']);
    if folder.len() < 4 {
        return Vec::new();
    }
    let mut spellings = vec![
        folder.to_owned(),
        folder.replace('\\', "\\\\"),
        folder.replace('\\', "/"),
    ];
    spellings.dedup();
    spellings.into_iter().map(|path| (path, name)).collect()
}

/// Replace what follows each `marker` as long as `belongs` holds, if it has at least `minimum`
/// characters. Markers are lower-case ASCII and match in any case.
fn hide_after(text: &str, marker: &str, minimum: usize, belongs: fn(char) -> bool) -> String {
    let lower = text.to_ascii_lowercase();
    let mut result = String::with_capacity(text.len());
    let mut copied = 0;
    while let Some(found) = lower[copied..].find(marker) {
        let start = copied + found + marker.len();
        let length: usize = text[start..]
            .chars()
            .take_while(|c| belongs(*c))
            .map(char::len_utf8)
            .sum();
        result.push_str(&text[copied..start]);
        if text[start..start + length].chars().count() >= minimum {
            result.push_str(HIDDEN);
        } else {
            result.push_str(&text[start..start + length]);
        }
        copied = start + length;
    }
    result.push_str(&text[copied..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn redactor(root: &str, models: &str, songs: &str) -> Redactor {
        let settings = Settings {
            models_dir: models.into(),
            songs_dir: songs.into(),
            ..Default::default()
        };
        Redactor::new(Path::new(root), Some(&settings))
    }

    #[test]
    fn folders_and_user_names_disappear_in_every_spelling() {
        let mac = redactor("/Users/ada/data", "/Users/ada/data/models", "/Volumes/Band");
        assert_eq!(
            mac.apply("open /Users/ada/data/models/a.gguf, /Volumes/Band/x.wav, /Users/ada/data/logs, /Users/ada/Desktop/b"),
            "open [models]/a.gguf, [songs]/x.wav, [app data]/logs, /Users/[hidden]/Desktop/b"
        );
        let windows = redactor(r"C:\Users\Ada L\data", r"D:\ai\models", r"D:\songs");
        for text in [
            r"D:\ai\models\a.gguf",
            r"D:\\ai\\models\\a.gguf",
            "D:/ai/models/a.gguf",
        ] {
            assert!(windows.apply(text).starts_with("[models]"), "{text}");
        }
        for text in [
            r"c:\users\Ada L\Music\a.wav",
            r"C:\\Users\\Ada L\\Music\\a.wav",
            "C:/Users/Ada L/Music/a.wav",
            "/home/Ada L/Music/a.wav",
        ] {
            let hidden = windows.apply(text);
            assert!(!hidden.contains("Ada"), "{hidden}");
            assert!(hidden.contains("Music"), "{hidden}");
        }
    }

    #[test]
    fn access_keys_disappear_and_ordinary_words_stay() {
        let redactor = redactor("/data/app", "", "/");
        let key = "a1B2".repeat(9);
        for text in [
            format!("token hf_{key} refused"),
            format!("ghp_{key}"),
            format!("github_pat_{key}_{key}"),
            format!("Authorization: Bearer {key}"),
            format!("https://cdn.example/a?X-Signature={key}&b=1"),
        ] {
            assert!(!redactor.apply(&text).contains("a1B2"), "{text}");
        }
        for text in ["hf_hub_download failed", "a/b", "Größe: 3 GiB"] {
            assert_eq!(redactor.apply(text), text);
        }
    }
}
