//! The decoder of an ACE-Step 1.5 model with a LoRA that takes part in differentiation, and the
//! parts its text encoders are built from as well.

pub mod adapter;
mod attention;
mod decoder;
mod layer;
mod mixer;
mod time;
pub mod weights;

pub use attention::Attention;
pub use decoder::{mask, silence, window, Decoder, Song, LATENT_WIDTH};
pub use mixer::Mixer;
