//! SoulX-Singer, which imitates a voice after a short recording, with everything it needs in one file.
use crate::{manifest::Model, stems::model::MODEL_FOLDER};

pub(super) const URL: &str = "https://huggingface.co/audio-cpp/SoulX-Singer-GGUF/resolve/ded36295f789661e590e4bf6ad49a25470cf830d/SoulX-Singer-SVC-GGUF/soulx-singer-svc-q8_0.gguf";

pub(super) fn model() -> Model {
    Model {
        file: format!("{MODEL_FOLDER}/soulx-singer/soulx-singer-svc-q8_0.gguf"),
        estimated_bytes: 1_593_903_776,
        sha256: "1ed47055d338ddaadd7951fd8e19057fb9c367725c91e21b1b3761515db39bbb".into(),
        kind: "soulx-singer".into(),
    }
}
