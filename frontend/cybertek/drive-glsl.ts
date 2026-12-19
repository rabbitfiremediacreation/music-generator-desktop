/**
 * After skyNoiseGlsl. Night drive on a neon highway towards a pulsing sun. The horizon is Y = 0 and the eye is
 * .2 above the road, so the road at distance D appears at Y = -.2 / D. Returns light A, light B and neutral light.
 */
export const driveGlsl = /* glsl */ `
  const float eyeHeight = .2;
  const float roadHalf = .3;

  /** Sideways shift of the road at a distance. */
  float roadBend(float far, float travel) {
    float reach = min(far, 14.0);
    return (sin(travel * .05) * .6 + sin(travel * .023) * .4) * reach * reach * .012;
  }

  vec3 driveSun(vec2 point, float travel, float level) {
    vec2 place = point - vec2(0.0, .2);
    float radius = .24 + level * .03;
    float away = length(place) - radius;
    float height = clamp(place.y / radius * .5 + .5, 0.0, 1.0);
    float slit = step((.62 - height) * .95, fract(place.y * 20.0 + travel * .2));
    float disc = (1.0 - smoothstep(-.004, .0, away)) * slit;
    float glow = exp(-max(away, 0.0) * 5.0) * (.2 + level * .25);
    return vec3(disc * height * .62 + glow, disc * (1.0 - height) * .62 + glow * .25, 0.0);
  }

  /** One row of towers that dance to the spectrum. They hide everything behind them. */
  vec3 driveTowers(vec3 behind, vec2 point, float travel, float row) {
    float width = .034 + row * .022;
    float x = point.x + (sin(travel * .05) * .6 + sin(travel * .023) * .4) * (.05 + row * .05) + row * 9.0;
    float column = floor(x / width);
    float seed = s3Hash(vec2(column, row * 31.0 + 3.0));
    float side = clamp(abs(point.x + (column + .5) * width - x) * 1.5, 0.0, 1.4);
    float top = (.035 + side * .17) * (.45 + seed) * (1.35 - row * .45) + bands[int(mod(column, 8.0))] * (.02 + side * .07);
    float inside = abs(fract(x / width) - .5);
    float body = step(point.y, top) * step(inside, .46);
    vec2 window = vec2(inside * 2.0 * 3.0, point.y * (150.0 - row * 40.0));
    float lamp = s3Hash(vec2(column * 7.0 + floor(fract(x / width) * 5.0), floor(window.y) + row * 50.0));
    float pane = step(.2, fract(window.y)) * step(fract(fract(x / width) * 5.0), .7) * step(.72, lamp);
    float hue = step(.5, s3Hash(vec2(column, row + 77.0)));
    float roof = exp(-abs(point.y - top) * 260.0) * .8;
    float lit = (pane * (.25 + row * .35) + roof) * body;
    return mix(behind, vec3(0.0), body) + vec3(lit * hue, lit * (1.0 - hue), lit * .06);
  }

  vec3 driveRoad(vec2 point, float travel, float level) {
    float far = eyeHeight / max(-point.y, .0015);
    float x = point.x * far - roadBend(far, travel);
    float along = far + travel * 2.0;
    float soft = far / resolution.y * 1.5;
    float softAlong = far * far / eyeHeight / resolution.y * 1.5;
    float fade = exp(-far * .13);
    float edge = exp(-pow(max(abs(abs(x) - roadHalf) - soft, 0.0) * 130.0, 2.0)) + exp(-abs(abs(x) - roadHalf) * 16.0) * .22;
    float dash = exp(-pow(max(abs(abs(x) - roadHalf / 3.0) - soft, 0.0) * 190.0, 2.0)) * step(.45, fract(along * .7));
    vec2 cell = abs(fract(vec2(x * 5.0, along * 1.4)) - .5);
    vec2 width = vec2(soft * 5.0, softAlong * 1.4) + .015;
    vec2 lines = (1.0 - smoothstep(vec2(0.0), width, .5 - cell)) * (1.0 - smoothstep(.2, .6, width));
    float field = step(roadHalf, abs(x)) * max(lines.x, lines.y);
    float ripple = .35 + .65 * s3Noise(vec2(point.x * 14.0, along * 5.0));
    float mirror = exp(-pow(point.x * 4.2, 2.0)) * exp(point.y * 5.5) * ripple * (.3 + level * .5);
    return vec3(edge * fade + mirror, dash * fade + field * fade * (.5 + level * .5) + mirror * .3, 0.0);
  }

  /** Neon gates that the road runs through, alternating between both lights. */
  vec3 driveGates(vec2 point, float travel, float level) {
    vec3 light = vec3(0.0);
    float way = travel * .4;
    for (int index = 0; index < 5; index++) {
      float far = (float(index) + 1.0 - fract(way)) * 3.4;
      vec2 place = vec2(point.x * far - roadBend(far, travel), point.y * far + eyeHeight);
      float away = abs(max(abs(place.x) - .44, place.y - .62));
      float line = exp(-pow(away * 48.0, 2.0)) + exp(-away * 12.0) * .16;
      float seen = step(0.0, place.y) * smoothstep(17.0, 9.0, far) * smoothstep(1.0, 3.2, far);
      float hue = mod(floor(way) + float(index), 2.0);
      light += vec3(hue, 1.0 - hue, .12) * line * seen * (.65 + level * .7);
    }
    return light;
  }

  /** Tail lights of the cars that we catch up with, and their streaks on the wet road. */
  float driveCars(vec2 point, float travel) {
    float light = 0.0;
    for (int index = 0; index < 5; index++) {
      float offset = float(index);
      float far = mix(13.0, .55, fract(offset * .37 + travel * (.045 + offset * .006)));
      float lane = (mod(offset, 3.0) - 1.0) * roadHalf * .66;
      vec2 center = vec2(lane + roadBend(far, travel), .045 - eyeHeight) / far;
      vec2 place = vec2(abs(point.x - center.x) - .032 / far, point.y - center.y);
      float size = .009 / far + .0012;
      float streak = step(place.y, 0.0) * exp(-abs(place.x) / size) * exp(place.y * far * 9.0) * .3;
      light += (exp(-dot(place, place) / (size * size)) * 1.6 + streak) * smoothstep(13.0, 9.0, far) * smoothstep(.5, .9, far);
    }
    return light;
  }

  vec3 drive(vec2 point, float travel, float level) {
    vec3 light;
    if (point.y > 0.0) {
      light = driveSun(point, travel, level);
      light = driveTowers(light, point, travel, 0.0);
      light = driveTowers(light, point, travel, 1.0);
    } else {
      light = driveRoad(point, travel, level);
    }
    light += driveGates(point, travel, level);
    light.x += driveCars(point, travel);
    return light;
  }
`;
