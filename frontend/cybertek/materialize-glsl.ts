/** After skyNoiseGlsl. The three ways in which characters and scenes replace each other. */
export const materializeGlsl = /* glsl */ `
  /** Progress of something that appears or leaves: sideways shift in X, visibility in Y, light of the moving edge in Z. */
  vec3 materialize(vec2 place, float shown, float style) {
    if (shown <= 0.0) return vec3(0.0);
    if (shown >= 1.0) return vec3(0.0, 1.0, 0.0);
    if (style < .5) {
      float below = shown * 1.06 - place.y;
      return vec3(0.0, step(0.0, below), exp(-abs(below) * 34.0));
    }
    if (style < 1.5) {
      float seed = s3Hash(vec2(floor(place.y * 26.0), 5.0));
      float arrived = smoothstep(0.0, 1.0, clamp(shown * 1.7 - seed * .7, 0.0, 1.0));
      float away = 1.0 - arrived;
      return vec3((seed < .5 ? -.7 : .7) * away * away, arrived, arrived * away * 2.4);
    }
    float seed = s3Hash(floor(place * vec2(40.0, 60.0)));
    float age = shown * 1.12 - seed * .6 - place.y * .4;
    return vec3(0.0, step(0.0, age), step(0.0, age) * exp(-age * 12.0));
  }
`;
