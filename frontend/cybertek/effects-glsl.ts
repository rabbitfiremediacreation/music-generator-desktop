/** After skyNoiseGlsl. Every function returns the light it adds, or the coordinates it moves. */
export const effectsGlsl = /* glsl */ `
  float rainStreaks(vec2 point, float time) {
    float light = 0.0;
    for (int layer = 0; layer < 3; layer++) {
      float near = float(layer);
      vec2 grid = vec2(point.x + point.y * .09, point.y) * vec2(58.0 - near * 15.0, 2.6 - near * .6);
      float column = floor(grid.x);
      float seed = s3Hash(vec2(column, near * 19.0));
      grid.y += time * (2.6 + near * .9 + seed) + seed * 40.0;
      float drop = step(.62, s3Hash(vec2(column, floor(grid.y)) + near * 7.0));
      float across = 1.0 - smoothstep(0.0, .16, abs(fract(grid.x) - .5));
      float along = smoothstep(.0, .05, fract(grid.y)) * (1.0 - smoothstep(.05, .5, fract(grid.y)));
      light += drop * across * along * (.16 + near * .1);
    }
    return light;
  }

  /** Two lights per lane: heading away in X, coming closer in Y. */
  vec2 airTraffic(vec2 point, float time) {
    vec2 light = vec2(0.0);
    for (int lane = 0; lane < 5; lane++) {
      float index = float(lane);
      float heading = mod(index, 2.0) * 2.0 - 1.0;
      float height = .56 + index * .075 + point.x * (.02 * index - .05);
      float along = point.x * (2.2 + index * .5) * heading - time * (.16 + .05 * index);
      float seed = s3Hash(vec2(floor(along), index * 13.0));
      float behind = fract(along);
      float trail = smoothstep(0.0, .9, behind) * .12 + smoothstep(.885, .9, behind);
      trail *= 1.0 - smoothstep(.9, .915, behind);
      float thickness = exp(-pow((point.y - height) * (520.0 - index * 60.0), 2.0));
      light[heading > 0.0 ? 1 : 0] += step(.38, seed) * trail * thickness;
    }
    return light;
  }

  vec2 searchBeams(vec2 point, float time, float level) {
    vec2 light = vec2(0.0);
    for (int index = 0; index < 4; index++) {
      float offset = float(index);
      vec2 origin = vec2(.35 + offset * .42, 1.12);
      float angle = sin(time * (.21 + offset * .05) + offset * 2.1) * .62;
      vec2 ray = point - origin;
      float distanceDown = max(0.0, dot(ray, vec2(sin(angle), -cos(angle))));
      float away = abs(dot(ray, vec2(cos(angle), sin(angle))));
      float beam = exp(-pow(away / (.008 + distanceDown * .055), 2.0)) * exp(-distanceDown * 1.5);
      light[index % 2] += beam * (.22 + level * .5);
    }
    return light;
  }

  /** Segmented spectrum standing on Y = 0. X is the bar, Y its bright peak. */
  vec2 equalizer(vec2 uv) {
    float position = uv.x * 48.0;
    float band = abs(fract(uv.x * 1.5) * 2.0 - 1.0) * 7.0;
    int lower = int(floor(band));
    float loudness = mix(bands[lower], bands[min(lower + 1, 7)], fract(band));
    loudness *= .72 + .28 * s3Noise(vec2(floor(position) * 3.7, seconds * 5.0));
    float height = loudness * .34;
    float gap = step(.18, fract(position)) * step(.28, fract(uv.y * 90.0));
    return step(0.0, uv.y) * vec2(step(uv.y, height) * (.16 + uv.y), step(abs(uv.y - height), .006) * step(.02, loudness)) * gap;
  }

  /** Tear horizontal slices apart during a short burst in some of the four-second slots. */
  float glitchBurst(float time) {
    float slot = floor(time / 4.0);
    float start = s3Hash(vec2(slot, 3.0)) * 3.4;
    float age = time - slot * 4.0 - start;
    return step(.35, s3Hash(vec2(slot, 8.0))) * step(0.0, age) * (1.0 - smoothstep(.1, .42, age));
  }

  float glitchShift(vec2 uv, float time, float strength) {
    float row = floor(uv.y * 26.0);
    float beat = floor(time * 9.0);
    float torn = step(.72, s3Hash(vec2(row, beat)));
    return (s3Hash(vec2(beat, row + 5.0)) - .5) * torn * strength;
  }
`;
