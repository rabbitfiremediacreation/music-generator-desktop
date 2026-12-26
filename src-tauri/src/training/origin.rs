//! The models behind a recording from the library, and what their licenses allow it to train.
use super::dataset::Dataset;
use crate::{
    catalog::Selection,
    error::{message, Result},
    flash,
    remix_origin::{score, RemixOrigin},
    types::Song,
};
use serde::{Deserialize, Serialize};

/// Kept with the recording, because its song can be deleted.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Origin {
    /// The model that made the song, unless the library does not know it.
    pub model: Option<Selection>,
    /// The model behind the recording that a remix or extension builds on.
    pub template: Option<Selection>,
    /// The model that wrote the score the recording follows, if another one did.
    pub score: Option<Selection>,
}

impl Origin {
    pub(super) fn of(song: &Song) -> Self {
        let saved = Selection::deserialize(&song.params["model_selection"]).ok();
        let template = RemixOrigin::deserialize(&song.params["remix"]["origin"]).ok();
        let score = score::read(&song.params)
            .and_then(RemixOrigin::model)
            .or_else(|| template.as_ref()?.score_model());
        Self {
            model: saved.or_else(|| song.engine.clone().map(Selection::of_provider)),
            template: template.and_then(RemixOrigin::model),
            score,
        }
    }

    /// The only provider whose models may train with this recording, if a license limits it.
    ///
    /// Results of ACE Music v1 Flash may train Flash and its derivatives only, according to
    /// section 5.3 of its license. A remix still contains its Flash recording, and section 1.7 counts
    /// scores as results too.
    pub(super) fn trains_only(&self) -> Option<&'static str> {
        [&self.model, &self.template, &self.score]
            .into_iter()
            .flatten()
            .any(|model| model.provider == flash::PROVIDER)
            .then_some(flash::PROVIDER)
    }
}

/// Refuse a training of the provider `target` with recordings that its models may not learn from.
/// The listening test counts too, because it decides about the trained adapter.
pub fn ensure_allowed(dataset: &Dataset, target: &str) -> Result<()> {
    let refused = |only: &'static str| only != target;
    let mut limits = dataset
        .recordings
        .iter()
        .filter_map(|item| item.trains_only);
    if limits.any(refused) {
        return Err(message("training_origin"));
    }
    Ok(())
}
