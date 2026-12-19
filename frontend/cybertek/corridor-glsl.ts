/** After skyNoiseGlsl. Fly through an endless shaft of memory cells. Returns light A, light B and neutral light. */
export const corridorGlsl = /* glsl */ `
  float box(vec2 inside, vec2 softness) {
    vec2 edge = 1.0 - smoothstep(.38 - softness, vec2(.38), inside);
    return edge.x * edge.y;
  }

  vec3 corridor(vec2 point, float travel, float level) {
    vec3 ray = vec3(point, .62);
    vec2 reach = vec2(1.9, ray.y > 0.0 ? 1.25 : .72) / max(abs(ray.xy), vec2(1e-4));
    bool wall = reach.x < reach.y;
    float depth = min(reach.x, reach.y);
    vec3 hit = ray * depth;
    vec2 surface = vec2(hit.z + travel, wall ? hit.y : hit.x) * vec2(1.6, 3.2);
    vec2 cell = floor(surface);
    vec2 inside = abs(fract(surface) - .5);
    vec2 softness = fwidth(surface) + .01;
    float fade = exp(-hit.z * .2) * (1.0 - smoothstep(.5, 1.6, softness.x));
    vec2 lines = 1.0 - smoothstep(vec2(0.0), softness * 1.4, .5 - inside);
    float seed = s3Hash(cell + (wall ? 37.0 : 0.0) + step(0.0, wall ? ray.x : ray.y) * 91.0);
    float lit = step(.82 - level * .16, seed) * box(inside, softness);
    float pulse = exp(-fract(surface.x * .06 - travel * .5 + floor(surface.y) * .37) * 22.0);
    float blink = .45 + .55 * s3Noise(vec2(seed * 91.0, travel * 2.0));
    float side = step(.91, seed);
    float edge = max(lines.x, lines.y);
    return vec3(
      lit * side * blink + edge * .10 + pulse * lines.y * .8,
      lit * (1.0 - side) * blink * .7 + edge * .16,
      edge * .03
    ) * fade;
  }
`;
