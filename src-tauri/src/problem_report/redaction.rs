//! Hides paths, user names and access keys in text that may become public.
use crate::types::Settings;
use std::path::Path;

/// Square brackets, because GitHub drops unknown names in angle brackets from the text of an issue.
const HIDDEN: &str = "[hidden]";
/// Shorter values are part of too many other texts to be replaced.
const SHORTEST_KEY: usize = 16;

pub(crate) struct Redactor {
    /// Longest first, so nested folders keep their own name.
    folders: Vec<(String, &'static str)>,
    /// Access keys of this app, hidden wherever they stand.
    keys: Vec<String>,
}

impl Redactor {
    /// The data folder comes before the media folder, because by default they are the same.
    pub fn new(root: &Path, settings: Option<&Settings>) -> Self {
        let mut folders = Vec::new();
        if let Some(settings) = settings {
            folders.extend(named(&settings.models_dir, "[models]"));
            folders.extend(named(&settings.songs_dir, "[songs]"));
        }
        folders.extend(named(&root.to_string_lossy(), "[app data]"));
        folders.extend(settings.and_then(|settings| named(&settings.media_dir, "[media]")));
        folders.sort_by_key(|(path, _)| std::cmp::Reverse(path.len()));
        Self {
            folders,
            keys: Vec::new(),
        }
    }

    /// Also hide these access keys, whatever stands around them.
    pub fn with_keys(mut self, keys: impl IntoIterator<Item = String>) -> Self {
        let long = keys.into_iter().filter(|key| key.len() >= SHORTEST_KEY);
        self.keys.extend(long);
        self
    }

    pub fn apply(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for key in &self.keys {
            text = text.replace(key, HIDDEN);
        }
        for (folder, name) in &self.folders {
            text = replace_folder(&text, folder, name);
        }
        for marker in ["/users/", "/home/", "\\users\\", "\\\\users\\\\"] {
            text = hide_after(&text, marker, 1, |c| {
                !matches!(c, '/' | '\\' | '"' | '\'' | '<' | '>' | '|' | ':' | ',') && c != '\n'
            });
        }
        for marker in ["hf_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
            text = hide_after(&text, marker, SHORTEST_KEY, |c| c.is_ascii_alphanumeric());
        }
        text = hide_after(&text, "github_pat_", SHORTEST_KEY, |c| {
            c.is_ascii_alphanumeric() || c == '_'
        });
        for marker in ["token: ", "token\":\"", "token\": \""] {
            text = hide_after(&text, marker, SHORTEST_KEY, |c| {
                !c.is_whitespace() && !matches!(c, '"' | '\'' | ',')
            });
        }
        for marker in ["bearer ", "signature=", "token="] {
            text = hide_after(&text, marker, 1, |c| {
                !c.is_whitespace() && !matches!(c, '"' | '\'' | '&' | ')' | '<')
            });
        }
        text
    }
}

/// The root of a drive is part of too many other texts to be replaced.
fn named(folder: &str, name: &'static str) -> Option<(String, &'static str)> {
    let folder = folder.trim_end_matches(['/', '\\']);
    (folder.len() >= 4).then(|| (folder.to_owned(), name))
}

fn replace_folder(text: &str, folder: &str, name: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        if let Some(length) = folder_length(rest.as_bytes(), folder.as_bytes()) {
            result.push_str(name);
            rest = &rest[length..];
        } else {
            result.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    result
}

/// The length of `folder` at the start of `text`. JSON doubles backslashes, some engines mix them
/// with forward slashes on Windows, and Windows ignores case, so all these spellings match.
fn folder_length(text: &[u8], folder: &[u8]) -> Option<usize> {
    let separators = |bytes: &[u8]| {
        bytes
            .iter()
            .take_while(|byte| matches!(byte, b'/' | b'\\'))
            .count()
    };
    let (mut read, mut matched) = (0, 0);
    while matched < folder.len() {
        let expected = separators(&folder[matched..]);
        if expected > 0 {
            let found = separators(&text[read..]);
            if found == 0 {
                return None;
            }
            read += found;
            matched += expected;
        } else if text.get(read)?.eq_ignore_ascii_case(&folder[matched]) {
            read += 1;
            matched += 1;
        } else {
            return None;
        }
    }
    Some(read)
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
            r"D:\ai/models/a.gguf",
            r"d:\AI\Models\a.gguf",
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
    fn the_media_folder_has_a_name_only_outside_the_data_folder() {
        let hide = |media: &str| {
            let settings = Settings {
                media_dir: media.into(),
                ..Default::default()
            };
            Redactor::new(Path::new("/data/app"), Some(&settings))
                .apply("/data/app/x /Volumes/Ada/y")
        };
        assert_eq!(hide("/data/app"), "[app data]/x /Volumes/Ada/y");
        assert_eq!(hide("/Volumes/Ada"), "[app data]/x [media]/y");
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
            format!("loading {{\"token\":\"{key}\"}} failed"),
            format!("loading {{\"access_token\": \"{key}\"}} failed"),
            format!("Access token: {key}, retry"),
        ] {
            assert!(!redactor.apply(&text).contains("a1B2"), "{text}");
        }
        for text in [
            "hf_hub_download failed",
            "a/b",
            "Größe: 3 GiB",
            "unknown token: <pad>",
        ] {
            assert_eq!(redactor.apply(text), text);
        }
    }

    #[test]
    fn known_keys_disappear_without_any_marker() {
        let key = "own-Key_".repeat(3);
        let redactor = redactor("/data/app", "", "/").with_keys([key.clone(), "a".into()]);
        assert_eq!(
            redactor.apply(&format!("a phone sent {key}!")),
            "a phone sent [hidden]!"
        );
    }
}
