//! The caption and lyrics texts the diffusion transformer was trained on.

use crate::plan::Plan;
use whatlang::Lang;

const NO_VOCALS: &str = "zxx";

/// The plan often leaves the language out, so fall back to the language of the lyrics.
fn language(plan: &Plan, lyrics: &str) -> String {
    let words = sung_words(lyrics);
    if words.trim().is_empty() {
        return NO_VOCALS.into();
    }
    let planned = plan
        .language
        .as_deref()
        .and_then(|value| value.split(',').next())
        .map(str::trim);
    match planned {
        Some(code) if !["", "unknown", "und", NO_VOCALS].contains(&code) => code.into(),
        _ => whatlang::detect_lang(&words).map_or("en", code).into(),
    }
}

/// Lyrics without their `[section]` tags.
fn sung_words(lyrics: &str) -> String {
    let mut depth = 0;
    lyrics
        .chars()
        .filter(|character| {
            let outside = depth == 0 && *character != '[';
            match character {
                '[' => depth = 1,
                ']' => depth = 0,
                _ => {}
            }
            outside && *character != ']'
        })
        .collect()
}

/// Two-letter codes of the detected languages the model was trained with.
fn code(language: Lang) -> &'static str {
    match language {
        Lang::Spa => "es",
        Lang::Por => "pt",
        Lang::Jpn => "ja",
        Lang::Fra => "fr",
        Lang::Rus => "ru",
        Lang::Kor => "ko",
        Lang::Deu => "de",
        Lang::Ita => "it",
        Lang::Tur => "tr",
        Lang::Ind => "id",
        Lang::Pol => "pl",
        Lang::Tha => "th",
        Lang::Hin => "hi",
        Lang::Swe => "sv",
        Lang::Vie => "vi",
        Lang::Ara => "ar",
        Lang::Heb => "he",
        Lang::Nld => "nl",
        Lang::Cmn => "zh",
        Lang::Nob => "nb",
        Lang::Ukr => "uk",
        Lang::Ell => "el",
        Lang::Tgl => "tl",
        Lang::Fin => "fi",
        Lang::Hun => "hu",
        Lang::Ces => "cs",
        Lang::Hrv => "hr",
        Lang::Dan => "da",
        Lang::Cat => "ca",
        Lang::Ron => "ro",
        Lang::Pes => "fa",
        Lang::Srp => "sr",
        Lang::Pan => "pa",
        Lang::Ben => "bn",
        Lang::Afr => "af",
        Lang::Tam => "ta",
        Lang::Aze => "az",
        Lang::Slk => "sk",
        Lang::Zul => "zu",
        Lang::Lav => "lv",
        Lang::Tel => "te",
        Lang::Bul => "bg",
        Lang::Lit => "lt",
        Lang::Urd => "ur",
        Lang::Lat => "la",
        _ => "en",
    }
}

pub struct Texts {
    pub caption: String,
    pub lyrics: String,
}

impl Texts {
    pub fn new(plan: &Plan, caption: &str, lyrics: &str) -> Self {
        let text = |value: &Option<String>| value.clone().unwrap_or_else(|| "N/A".into());
        let metre = text(&plan.timesignature).replace("time signature", "");
        Self {
            caption: format!(
                "# Instruction\nGenerate audio semantic tokens based on the given conditions:\n\n\
                 # Caption\n{}\n\n# Metas\n- bpm: {}\n- timesignature: {}\n- keyscale: {}\n- duration: {} seconds\n<|endoftext|>\n",
                plan.caption.as_deref().unwrap_or(caption),
                text(&plan.bpm),
                metre.trim(),
                text(&plan.keyscale),
                plan.duration.ceil(),
            ),
            lyrics: format!("# Languages\n{}\n\n# Lyric\n{lyrics}<|endoftext|>\n", language(plan, lyrics)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_line_is_always_one_code() {
        let planned = Plan {
            language: Some("de, en".into()),
            ..Default::default()
        };
        let silent = Plan {
            language: Some("unknown".into()),
            ..Default::default()
        };
        let german = "[Verse]\nDer Regen fällt auf die Straßen und ich gehe langsam nach Hause";
        assert_eq!(language(&planned, german), "de");
        assert_eq!(language(&silent, german), "de");
        assert_eq!(language(&planned, "[Intro]\n[Outro]"), "zxx");
    }

    #[test]
    fn missing_plan_values_read_as_not_available() {
        let plan = Plan {
            duration: 74.2,
            bpm: Some("88".into()),
            ..Default::default()
        };
        let texts = Texts::new(&plan, "Pop", "");
        assert!(texts.caption.ends_with(
            "# Caption\nPop\n\n# Metas\n- bpm: 88\n- timesignature: N/A\n- keyscale: N/A\n- duration: 75 seconds\n<|endoftext|>\n"
        ));
    }
}
