// Snake activation per frequency bin from ACE Music 0.3.2, Apache-2.0.
uint index = thread_position_in_grid.x;
if (index >= SIZE) return;
uint bin = (index / CHANNELS) % BINS;
float value = x[index];
float wave = sin(value * alpha[bin]);
y[index] = fma(inverse_beta[bin] * wave, wave, value);
