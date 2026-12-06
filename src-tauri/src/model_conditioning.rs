use crate::{catalog::Selection, types::GenerateRequest};
use serde_json::Value;
use std::borrow::Cow;

pub(crate) fn caption(request: &GenerateRequest, provider: &str) -> String {
    let prompt = trim_conditioning(&request.prompt);
    let style = trim_conditioning(&request.style);
    if provider == "mulacover" && !prompt.is_empty() {
        let description = format!("topic:[{prompt}]");
        return if style.is_empty() {
            description
        } else {
            format!("{description}; {style}")
        };
    }
    match (prompt, style) {
        ("", "") => request.caption.trim().into(),
        ("", text) | (text, "") => text.into(),
        (prompt, style) => match provider {
            "ace-step" | "heartmula" | "yue2" => format!("{style}, {prompt}"),
            "minimax-music3" if prompt.starts_with("Global Metadata:") => {
                let (metadata, rest) = prompt.split_once('\n').unwrap_or((prompt, ""));
                let metadata = metadata.trim_end();
                let separator = if metadata.ends_with(':') { " " } else { ", " };
                let mut combined = format!("{metadata}{separator}{style}");
                if !rest.is_empty() {
                    combined.push('\n');
                    combined.push_str(rest);
                }
                combined
            }
            _ if prompt.ends_with(['.', '!', '?', '…', '。', '！', '？']) => {
                format!("{prompt} {style}")
            }
            _ => format!("{prompt}. {style}"),
        },
    }
}

/// Snapshot the app-side text that the selected runner receives.
pub(crate) fn runner_input<'a>(
    request: &GenerateRequest,
    selection: &Selection,
    caption: &'a str,
) -> Cow<'a, str> {
    if caption.is_empty() {
        return caption.into();
    }
    match selection.provider.as_str() {
        "heartmula" => heartmula_tags(caption, request.instrumental).into(),
        "yue2" => yue2_style(caption, request.instrumental),
        "stable-audio-3" => stable_audio_text(
            caption,
            selection.synthesis.starts_with("stable-audio-3-small-sfx"),
        )
        .into(),
        "minimax-music3" => minimax_text(caption, request.instrumental),
        _ => caption.into(),
    }
}

fn trim_conditioning(text: &str) -> &str {
    text.trim_matches(|character: char| character.is_whitespace() || character == ',')
}

pub(crate) fn saved(params: &Value) -> Option<&str> {
    params["model_input"].as_str()
}

pub(crate) fn saved_style(params: &Value) -> &str {
    saved(params)
        .or_else(|| params["style"].as_str())
        .unwrap_or_default()
}

pub(crate) fn heartmula_tags(style: &str, instrumental: bool) -> String {
    let mut tags: Vec<_> = style
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .collect();
    if instrumental
        && !tags.is_empty()
        && !tags
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case("instrumental"))
    {
        tags.push("instrumental");
    }
    tags.join(",")
}

pub(crate) fn yue2_style(style: &str, instrumental: bool) -> Cow<'_, str> {
    if instrumental {
        format!("Instrumental, {}, no vocals", style.trim()).into()
    } else {
        style.into()
    }
}

pub(crate) fn stable_audio_text(caption: &str, sfx: bool) -> String {
    let description = caption.trim().replace('|', ",");
    if sfx {
        description
    } else {
        format!("TrackType: Music, VocalType: Instrumental, {description}")
    }
}

pub(crate) fn minimax_text(caption: &str, instrumental: bool) -> Cow<'_, str> {
    let mut text = Cow::Borrowed(caption);
    if instrumental {
        text.to_mut().push_str("\nVocal instruction: Optional wordless vocalizations only. Do not sing lyrics or intelligible words.");
    }
    text
}
