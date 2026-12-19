// Windowed overlap-add of the inverse STFT from ACE Music 0.3.2, Apache-2.0.
uint index = thread_position_in_grid.x;
if (index >= CHANNELS * SAMPLES) return;
uint channel = index / SAMPLES;
int sample = int(index % SAMPLES) + FFT_SIZE / 2;
int first = max(0, (sample - FFT_SIZE + HOP_SIZE) / HOP_SIZE);
int last = min(FRAMES - 1, sample / HOP_SIZE);
float signal = 0.0f;
float norm = 0.0f;
for (int frame = first; frame <= last; ++frame) {
    int offset = sample - frame * HOP_SIZE;
    float w = window[offset];
    signal += frames[(channel * FRAMES + frame) * FFT_SIZE + offset] * w;
    norm += w * w;
}
audio[index] = signal / norm;
