"""Inference layers for the fixed MVSep Mega 53 BS-RoFormer architecture.

Based on ZFTurbo's MIT-licensed BS-RoFormer in release v1.0.21. Parameter names
match the upstream checkpoint. Training paths and other model variants are omitted.
"""

import torch
from torch import nn
from torch.nn import functional as F


class RMSNorm(nn.Module):
    def __init__(self, width):
        super().__init__()
        self.gamma = nn.Parameter(torch.ones(width))
        self.scale = width ** 0.5

    def forward(self, x):
        return F.normalize(x, dim=-1) * self.scale * self.gamma


class RotaryEmbedding(nn.Module):
    def __init__(self, width):
        super().__init__()
        self.freqs = nn.Parameter(torch.empty(width // 2), requires_grad=False)

    def angles(self, length):
        positions = torch.arange(length, device=self.freqs.device, dtype=torch.float32)
        return torch.outer(positions, self.freqs).repeat_interleave(2, dim=-1)


def rotate(x, cosine, sine):
    paired = x.unflatten(-1, (-1, 2))
    even, odd = paired.unbind(-1)
    rotated = torch.stack((-odd, even), dim=-1).flatten(-2)
    return (x * cosine + rotated * sine).to(x.dtype)


class Attention(nn.Module):
    def __init__(self, dim, heads, head_width):
        super().__init__()
        self.heads = heads
        self.head_width = head_width
        self.norm = RMSNorm(dim)
        self.rotary_embed = RotaryEmbedding(head_width)
        self.to_qkv = nn.Linear(dim, 3 * heads * head_width, bias=False)
        self.to_gates = nn.Linear(dim, heads)
        self.to_out = nn.Sequential(nn.Linear(heads * head_width, dim, bias=False))

    def forward(self, x):
        x = self.norm(x)
        positions = self.rotary_embed.angles(x.shape[1])
        query, key, value = (
            self.to_qkv(x).unflatten(-1, (3, self.heads, self.head_width))
            .permute(2, 0, 3, 1, 4).unbind(0)
        )
        cosine, sine = positions.cos(), positions.sin()
        query, key = rotate(query, cosine, sine), rotate(key, cosine, sine)

        # MPS and older CUDA devices may allocate dense attention scores. Limit
        # the batch of independent sequences sent to each SDPA call.
        bytes_per_sequence = self.heads * x.shape[1] ** 2 * 4
        if x.device.type != "cpu" and bytes_per_sequence * x.shape[0] > 256 * 2**20:
            batch = max(1, 256 * 2**20 // bytes_per_sequence)
            attended = torch.cat([
                F.scaled_dot_product_attention(q, k, v)
                for q, k, v in zip(query.split(batch), key.split(batch), value.split(batch), strict=True)
            ])
        else:
            attended = F.scaled_dot_product_attention(query, key, value)
        gates = self.to_gates(x).transpose(1, 2).unsqueeze(-1).sigmoid()
        return self.to_out((attended * gates).transpose(1, 2).flatten(-2))


class FeedForward(nn.Module):
    def __init__(self, width):
        super().__init__()
        self.net = nn.Sequential(
            RMSNorm(width), nn.Linear(width, width * 4), nn.GELU(), nn.Identity(),
            nn.Linear(width * 4, width),
        )

    def forward(self, x):
        return self.net(x)


class Transformer(nn.Module):
    def __init__(self, width, heads, head_width):
        super().__init__()
        self.layers = nn.ModuleList([nn.ModuleList([
            Attention(width, heads, head_width), FeedForward(width),
        ])])

    def forward(self, x):
        attention, feed_forward = self.layers[0]
        x = x + attention(x)
        return x + feed_forward(x)


class BandSplit(nn.Module):
    def __init__(self, width, bands):
        super().__init__()
        self.bands = bands
        self.to_features = nn.ModuleList([
            nn.Sequential(RMSNorm(band), nn.Linear(band, width)) for band in bands
        ])

    def forward(self, x):
        return torch.stack([
            feature(band) for feature, band in zip(self.to_features, x.split(self.bands, dim=-1), strict=True)
        ], dim=-2)


class MaskEstimator(nn.Module):
    def __init__(self, width, bands):
        super().__init__()
        self.to_freqs = nn.ModuleList([
            nn.Sequential(
                nn.Sequential(nn.Linear(width, width * 2), nn.Tanh(), nn.Linear(width * 2, band * 2)),
                nn.GLU(dim=-1),
            ) for band in bands
        ])

    def forward(self, x):
        return torch.cat([
            head(band) for head, band in zip(self.to_freqs, x.unbind(-2), strict=True)
        ], dim=-1)


class MegaRoformer(nn.Module):
    def __init__(self, bands, stems):
        super().__init__()
        width, heads, head_width, depth = 256, 8, 64, 12
        bands = tuple(4 * band for band in bands)
        self.band_split = BandSplit(width, bands)
        self.layers = nn.ModuleList([
            nn.ModuleList([Transformer(width, heads, head_width), Transformer(width, heads, head_width)])
            for _ in range(depth)
        ])
        self.final_norm = RMSNorm(width)
        self.mask_estimators = nn.ModuleList([MaskEstimator(width, bands) for _ in range(stems)])

    def features(self, spectrum):
        x = self.band_split(spectrum)
        for time_transformer, frequency_transformer in self.layers:
            x = time_transformer(x.transpose(0, 1)).transpose(0, 1)
            x = frequency_transformer(x)
        return self.final_norm(x)
