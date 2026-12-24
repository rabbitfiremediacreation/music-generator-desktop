"""Turn one song into the tensors the decoder sees when the app generates music."""

import soundfile
import torch
from torchaudio.functional import resample

import base
from events import TrainingError
from prompts import caption_prompt, lyric_prompt

RATE = 48000
MAX_SECONDS = 600
WINDOW_SECONDS = 10


def read_audio(path):
    """Read a song as 48 kHz stereo without touching the file."""
    try:
        samples, rate = soundfile.read(path, dtype="float32", always_2d=True)
    except (OSError, soundfile.SoundFileError) as error:
        raise TrainingError("audio_unreadable") from error
    if len(samples) < rate or not torch.isfinite(torch.from_numpy(samples)).all():
        raise TrainingError("audio_unreadable")
    if len(samples) > rate * MAX_SECONDS:
        raise TrainingError("audio_too_long")
    waveform = torch.from_numpy(samples.T.copy())
    if len(waveform) == 1:
        waveform = waveform.expand(2, -1)
    return resample(waveform[:2], rate, RATE)


class Conditioner:
    """Encode songs like the trainer, but condition on text exactly like the engine.

    Side-Step pads captions to 256 and cuts lyrics to 512 tokens. The decoder ignores the text
    mask, so it would learn from padding that never occurs during generation. It also omits the
    language header of the lyrics.
    """

    def __init__(self, folder, model):
        from acestep.training_v2.model_loader import load_silence_latent, load_text_encoder, load_vae

        self.model = model
        self.device, self.dtype = model.device, model.dtype
        self.vae = load_vae(folder, self.device, "fp32")
        self.tokenizer, self.text_encoder = load_text_encoder(folder, self.device, "bf16")
        self.silence = load_silence_latent(folder / base.FAMILY, self.device, "bf16")

    def _tokens(self, text):
        return self.tokenizer(text, return_tensors="pt").input_ids.to(self.device)

    def _condition(self, text, lyrics):
        from acestep.training.dataset_builder_modules.preprocess_encoder import run_encoder

        hidden = self.text_encoder(self._tokens(text)).last_hidden_state
        embedded = self.text_encoder.embed_tokens(self._tokens(lyrics))
        states, _ = run_encoder(
            self.model, hidden, torch.ones(hidden.shape[:2], device=self.device),
            embedded, torch.ones(embedded.shape[:2], device=self.device), self.device, self.dtype,
            refer_audio_hidden_states_packed=self.silence[:, :1],
        )
        return states

    @torch.no_grad()
    def encode(self, item, trigger):
        from acestep.training.dataset_builder_modules.preprocess_context import build_context_latents
        from acestep.training_v2.preprocess_vae import tiled_vae_encode

        waveform = read_audio(item.audio)
        torch.manual_seed(0)
        latents = tiled_vae_encode(
            self.vae, waveform[None].to(self.device), torch.float32, chunk_size=RATE * WINDOW_SECONDS,
        )
        frames = latents.shape[1]
        states = self._condition(caption_prompt(item, trigger, waveform.shape[1] / RATE), lyric_prompt(item))
        context = build_context_latents(self.silence, frames, self.device, self.dtype)
        tensors = {
            "target_latents": latents,
            "attention_mask": torch.ones(1, frames),
            "encoder_hidden_states": states,
            "encoder_attention_mask": torch.ones(states.shape[:2]),
            "context_latents": context,
        }
        if not all(torch.isfinite(tensor).all() for tensor in tensors.values()):
            raise TrainingError("preparation_failed")
        return {name: tensor.contiguous().cpu() for name, tensor in tensors.items()}
