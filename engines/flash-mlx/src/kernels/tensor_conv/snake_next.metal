// Next block's Snake as a second output from ACE Music 0.3.2, Apache-2.0.
{
                const float stored = float(half(value));
                const int bin = column[r] * PHASES + ((first + j) / SHORTCUT_CHANNELS);
                const float wave = sin(stored * float(next_alpha[bin]));
                z[at + j] = half(fma(float(next_inverse_beta[bin]) * wave, wave, stored));
            }
