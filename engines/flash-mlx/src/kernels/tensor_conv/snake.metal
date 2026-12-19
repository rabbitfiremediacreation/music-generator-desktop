// Snake applied inside the convolution from ACE Music 0.3.2, Apache-2.0.
value = float(half(value));
            const float wave = sin(value * float(alpha[column[r]]));
            value = fma(float(inverse_beta[column[r]]) * wave, wave, value);
