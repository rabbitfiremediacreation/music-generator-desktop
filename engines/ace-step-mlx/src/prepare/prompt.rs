//! The texts of a recording in the form the engine gives to the model.

use training_kit::request::Item;

const UNKNOWN: &str = "N/A";

/// The description with the template the engine shares with the published trainer.
pub fn description(item: &Item, trigger: &str, seconds: usize) -> String {
    let caption = match trigger {
        "" => item.caption.clone(),
        trigger => format!("{trigger}, {}", item.caption),
    };
    let bpm = item.bpm.map_or(UNKNOWN.into(), |bpm| bpm.to_string());
    let key = item.key.as_deref().unwrap_or(UNKNOWN);
    format!(
        "# Instruction\nFill the audio semantic mask based on the given conditions:\n\n\
         # Caption\n{caption}\n\n\
         # Metas\n- bpm: {bpm}\n- timesignature: {UNKNOWN}\n- keyscale: {key}\n\
         - duration: {seconds} seconds\n<|endoftext|>\n"
    )
}

pub fn lyrics(item: &Item) -> String {
    let Item {
        language, lyrics, ..
    } = item;
    format!("# Languages\n{language}\n\n# Lyric\n{lyrics}<|endoftext|>")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(bpm: Option<u32>) -> Item {
        Item {
            audio: "a.wav".into(),
            caption: "a calm melody".into(),
            lyrics: "[Instrumental]".into(),
            language: "unknown".into(),
            bpm,
            key: None,
        }
    }

    #[test]
    fn texts_have_the_form_of_the_published_trainer() {
        assert_eq!(
            description(&item(Some(92)), "zqblip", 20),
            "# Instruction\nFill the audio semantic mask based on the given conditions:\n\n\
             # Caption\nzqblip, a calm melody\n\n# Metas\n- bpm: 92\n- timesignature: N/A\n\
             - keyscale: N/A\n- duration: 20 seconds\n<|endoftext|>\n"
        );
        assert!(description(&item(None), "", 1).contains("# Caption\na calm melody\n"));
        assert_eq!(
            lyrics(&item(None)),
            "# Languages\nunknown\n\n# Lyric\n[Instrumental]<|endoftext|>"
        );
    }
}
