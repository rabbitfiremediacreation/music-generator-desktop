//! The model a comparison is made with.
use crate::{
    admission::ensure_usable,
    catalog::{catalog, Selection},
    error::{message, Result},
    lora::family,
    state::AppState,
    training::trainer::Trainer,
};

/// An installed model of the family the trainer works for. The one in use is preferred.
pub(super) fn find(state: &AppState, trainer: &Trainer) -> Result<Selection> {
    let settings = state.db.settings()?;
    std::iter::once(Selection::from_settings(&settings))
        .chain(all(trainer.provider))
        .filter(|selection| family(selection).as_deref() == Some(trainer.family))
        .find(|selection| ensure_usable(state, &settings, selection).is_ok())
        .ok_or_else(|| message("training_comparison_model"))
}

/// Every model of a provider. The profiles come first, because ACE-Step also combines any two
/// files that are not listed as one.
fn all(provider: &str) -> impl Iterator<Item = Selection> + '_ {
    let catalog = catalog();
    let files = |role: &str| -> Vec<String> {
        let models = catalog.models.iter();
        models
            .filter(|asset| asset.provider == provider && asset.role == role)
            .map(|asset| asset.file.clone())
            .collect()
    };
    let (synthesis, languages) = (files("synthesis"), files("language"));
    let combined = synthesis.into_iter().flat_map(move |synthesis| {
        languages
            .clone()
            .into_iter()
            .map(move |language| Selection {
                provider: provider.into(),
                synthesis: synthesis.clone(),
                language,
            })
    });
    let profiles = catalog
        .profiles
        .into_iter()
        .map(|profile| profile.selection);
    profiles
        .filter(move |selection| selection.provider == provider)
        .chain(combined)
}
