// Interleaved frequency phases of a transposed convolution from ACE Music 0.3.2, Apache-2.0.
// Output [batch, time, frequency * STRIDE, channels]; the first half of the
// phases of every input bin comes from `low`, the second half from `high`,
// each stored as [.., frequency, phase, channel]. The shortcut (bias included)
// is at the input resolution and is added to every phase.
uint index = thread_position_in_grid.x;
if (index >= SIZE) return;
uint channel = index % CHANNELS;
uint position = index / CHANNELS;
uint phase = position % STRIDE;
uint cell = position / STRIDE;              // batch, time, input frequency
uint group = STRIDE / 2;
uint source = (cell * group + phase % group) * CHANNELS + channel;
float value = phase < group ? low[source] : high[source];
y[index] = value + shortcut[cell * CHANNELS + channel];
