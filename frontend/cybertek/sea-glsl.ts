import { historyRows } from "./song-history";

/**
 * After skyNoiseGlsl. The history of the song as a sea: every wave is a frozen frequency curve, low notes on the left.
 * It appears at the horizon, Y = 0, and rolls towards the viewer. Returns light A, light B and neutral light.
 */
export const seaGlsl = /* glsl */ `
  const int historyRows = ${historyRows};

  /** The curve is mirrored at its ends, so the sea has no edge. */
  float seaHeight(float across, int row) {
    return textureLod(historyMap, vec2(across, (float(row) + .5) / float(historyRows)), 0.0).r;
  }

  vec3 seaSky(vec2 point, float time, float level) {
    float curtain = s3Noise(vec2(point.x * 3.2 + sin(point.y * 5.0 + time * .3) * .25, time * .16));
    float folds = .55 + .45 * s3Noise(vec2(point.x * 34.0 + time * .5, time * .4));
    float veil = smoothstep(.35, .9, curtain) * folds * exp(-abs(point.y - .16) * 5.5) * (.4 + level * .8);
    vec2 cell = floor(point * 90.0);
    float star = step(.988, s3Hash(cell)) * (1.0 - smoothstep(.0, .32, length(fract(point * 90.0) - .5)));
    float twinkle = .4 + .6 * s3Noise(cell + time * .8);
    float hue = smoothstep(.05, .34, point.y);
    return vec3(veil * hue, veil * (1.0 - hue), star * twinkle * .7);
  }

  /**
   * Walk from the oldest wave in front to the newest. A wave hides what is behind it.
   * All waves travel at one speed through real perspective, so they grow and hurry as they come closer.
   * Right in front of the viewer they blur and dissolve, and the waves behind them show through.
   */
  vec3 sea(vec2 point, float time, float level) {
    vec3 light = vec3(0.0);
    float open = 1.0;
    for (int age = historyRows - 1; age >= 0; age--) {
      float way = (float(age) + historyShift) / float(historyRows);
      int row = (int(historyHead) - age + historyRows) % historyRows;
      float depth = mix(5.0, .3, way);
      float near = 1.0 / depth;
      float solid = smoothstep(.3, .8, depth);
      float rise = .38 * near;
      float halfWidth = .95 * pow(near, .6);
      float across = point.x / halfWidth * .5 + .5;
      float height = seaHeight(across, row);
      float crest = height * rise - .31 * near;
      float away = abs(point.y - crest);
      if (away < .12) {
        float slope = (seaHeight(across + .006, row) - seaHeight(across - .006, row)) / .012 * .5 / halfWidth * rise;
        away /= sqrt(1.0 + slope * slope);
        float sharpness = mix(700.0, 260.0, way * way) * mix(.3, 1.0, solid);
        float line = exp(-pow(away * sharpness, 2.0)) + exp(-away * 60.0) * (.04 + way * .2);
        float hue = smoothstep(.2, .65, height);
        float shine = smoothstep(0.0, .06, way) * mix(.3, 1.0, smoothstep(.2, .6, near)) * (.5 + hue * .9 + level * .3);
        light += vec3(hue, 1.0 - hue, .06) * line * shine * solid * open;
      }
      if (point.y < crest) open *= 1.0 - solid;
      if (open < .01) return light;
    }
    return light + seaSky(point, time, level) * open;
  }
`;
