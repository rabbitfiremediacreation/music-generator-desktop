import { filmGrainGlsl } from "slop3.js/webgl/film-grain";
import { rainRingsGlsl } from "slop3.js/webgl/rain-rings";
import { lensShiftGlsl, vignetteGlsl } from "slop3.js/webgl/radial-lens";
import { skyNoiseGlsl } from "slop3.js/webgl/sky-noise";
import { characterGlsl } from "./character-glsl";
import { corridorGlsl } from "./corridor-glsl";
import { driveGlsl } from "./drive-glsl";
import { effectsGlsl } from "./effects-glsl";
import { materializeGlsl } from "./materialize-glsl";
import { seaGlsl } from "./sea-glsl";

export const vertex = `#version 300 es
void main() {
  vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}`;

/**
 * The artwork is painted with magenta and cyan light only. The shader reads them as light A and light B
 * and repaints both in the colors of the palette, so every scene works with every palette. Each light has
 * a second color that takes over in slowly drifting zones. Palettes with two colors repeat them there.
 * Effect uniforms hold their strength from 0 to 1; zero turns the effect off.
 */
export const fragment = `#version 300 es
precision highp float;
uniform vec2 resolution;
uniform float seconds;
uniform vec3 base;
uniform vec3 neonA;
uniform vec3 neonB;
uniform vec3 neonC;
uniform vec3 neonD;
uniform sampler2D sceneMap;
uniform sampler2D oldSceneMap;
uniform sampler2D characterMap;
uniform sampler2D leavingMap;
uniform sampler2D droneMap;
uniform sampler2D historyMap;
uniform float sceneAspect;
uniform float oldSceneAspect;
uniform float sceneKind;
uniform float oldSceneKind;
uniform float sceneChange;
uniform float sceneStyle;
uniform float floorLine;
uniform float openAir;
uniform float meter;
uniform float rain;
uniform float fog;
uniform float traffic;
uniform float beams;
uniform float flicker;
uniform float glitch;
uniform float scanlines;
uniform float character;
uniform float leaving;
uniform float change;
uniform float changeStyle;
uniform float flash;
uniform float ground;
uniform float level;
uniform float bands[8];
uniform float historyHead;
uniform float historyShift;
out vec4 color;
/** The two lights at this pixel. */
vec3 lightA;
vec3 lightB;
${skyNoiseGlsl}${rainRingsGlsl}${lensShiftGlsl}${vignetteGlsl}${filmGrainGlsl}
${corridorGlsl}${driveGlsl}${seaGlsl}${effectsGlsl}${materializeGlsl}

void chooseLights(vec2 point) {
  vec2 place = point * 2.1 + vec2(seconds * .035, seconds * -.02);
  lightA = mix(neonA, neonC, smoothstep(.44, .56, s3Noise(place)));
  lightB = mix(neonB, neonD, smoothstep(.44, .56, s3Noise(place + 23.0)));
}

vec3 repaint(vec3 paint) {
  float neutral = min(paint.r, min(paint.g, paint.b));
  return neutral * mix(vec3(1.0), base * 4.0, .35) + lightA * max(paint.r - paint.g, 0.0) + lightB * max(paint.g - paint.r, 0.0);
}

/** Cover the view like a CSS background anchored to the right and the bottom, with a slow camera sway. */
vec2 sceneUv(vec2 uv, float imageAspect) {
  float view = resolution.x / resolution.y;
  vec2 scale = view > imageAspect ? vec2(1.0, imageAspect / view) : vec2(view / imageAspect, 1.0);
  vec2 cover = vec2((1.0 - scale.x) * .72, 0.0) + uv * scale;
  vec2 sway = vec2(sin(seconds * .07), cos(seconds * .09)) * .006;
  return (cover - vec2(.62, .5)) * (.97 - level * .012) + vec2(.62, .5) + sway;
}

vec3 sampleScene(sampler2D image, float imageAspect, float kind, vec2 uv, vec2 split) {
  if (kind > .5) {
    float horizon = kind < 1.5 ? .52 : kind < 2.5 ? .4 : .56;
    vec2 point = (uv - vec2(.62, horizon)) * vec2(resolution.x / resolution.y, 1.0);
    vec3 light = kind < 1.5 ? corridor(point, seconds * .55, level)
      : kind < 2.5 ? drive(point, seconds * 1.2, level) : sea(point, seconds, level);
    return lightA * light.x + lightB * light.y + light.z;
  }
  vec2 source = sceneUv(uv, imageAspect);
  vec3 paint = vec3(
    texture(image, source + split).r, texture(image, source).g, texture(image, source - split).b
  );
  float unstable = smoothstep(.62, .8, s3Noise(source * 7.0 + floor(seconds * .7) * 17.0));
  float buzz = .35 + .65 * s3Noise(vec2(seconds * 9.0, floor(source.x * 5.0)));
  return repaint(paint) * (1.0 - flicker * unstable * buzz * .8);
}

/** A sprite in a box given by its lower left corner and its size, in units of the view height. */
vec4 sprite(sampler2D image, vec2 point, vec2 corner, vec2 size) {
  vec2 uv = (point - corner) / size;
  vec2 inside = step(vec2(0.0), uv) * step(uv, vec2(1.0));
  vec4 texel = texture(image, uv) * inside.x * inside.y;
  return vec4(repaint(texel.rgb), texel.a);
}

${characterGlsl}

vec3 flyDrone(vec3 scene, vec2 point, float aspect) {
  float way = fract(seconds / 26.0);
  vec2 imageSize = vec2(textureSize(droneMap, 0));
  vec2 size = vec2(imageSize.x / imageSize.y, 1.0) * .12;
  vec2 corner = vec2(mix(aspect + .1, -size.x - .1, way), .875 + sin(seconds * 1.1) * .008);
  vec4 drone = sprite(droneMap, point, corner, size);
  return mix(scene, drone.rgb * 1.7, drone.a);
}

vec3 addWeather(vec3 scene, vec2 uv, vec2 point) {
  if (fog > 0.0) {
    float cloud = s3CloudShape(vec2(point.x * 1.5 - seconds * .035, uv.y * 3.2 + seconds * .012), 1.0);
    float bank = smoothstep(.36, .78, cloud) * exp(-pow((uv.y - .26) * 2.6, 2.0));
    vec3 tint = mix(lightB, lightA, smoothstep(.35, .95, uv.x + sin(seconds * .11) * .12));
    scene = mix(scene, scene * .75 + tint * .2, bank * fog);
  }
  if (rain * openAir > 0.0) scene += (mix(lightB, vec3(1.0), .55)) * rainStreaks(point, seconds) * rain * openAir * .55;
  return scene + mix(lightB, vec3(1.0), .4) * flash * smoothstep(.3, 1.0, uv.y) * .22;
}

void main() {
  vec2 uv = gl_FragCoord.xy / resolution;
  float aspect = resolution.x / resolution.y;
  vec2 point = vec2(uv.x * aspect, uv.y);
  chooseLights(point);
  float burst = glitch * glitchBurst(seconds);

  vec2 seen = uv;
  seen.x += glitchShift(uv, seconds, .07 * burst);
  float wet = rain * openAir;
  float down = max(floorLine - uv.y, 0.0);
  if (wet > 0.0 && down > 0.0) {
    vec2 puddle = vec2((uv.x - .6) * aspect, 1.3) / (down + .06);
    seen += s3RainSlope(vec2(0.0), puddle, rain, seconds, 1.0) * .05 * smoothstep(0.0, .05, down);
  }

  vec2 split = s3LensShift(uv, .012 * glitch) + vec2(.007 * burst, 0.0);
  vec3 wipe = materialize(vec2(point.x * 1.4, uv.y), sceneChange, sceneStyle);
  vec3 scene = sampleScene(sceneMap, sceneAspect, sceneKind, seen + vec2(wipe.x * .4, 0.0), split);
  if (sceneChange < 1.0) {
    scene = mix(sampleScene(oldSceneMap, oldSceneAspect, oldSceneKind, seen, split), scene, wipe.y);
    scene += mix(lightA, vec3(1.0), .3) * min(wipe.z, 1.0) * .35;
  }
  scene *= 1.0 + level * .75;

  if (traffic > 0.0) {
    vec2 lanes = airTraffic(point, seconds) * openAir;
    scene += (lightA * lanes.x + mix(lightB, vec3(1.0), .35) * lanes.y) * traffic * 1.5;
    scene = flyDrone(scene, point, aspect);
  }
  if (beams > 0.0) {
    vec2 light = searchBeams(point, seconds, level) * beams;
    scene += lightA * light.x + lightB * light.y;
  }
  scene = addWeather(scene, uv, point);
  if (leaving > 0.0) scene = projectCharacter(leavingMap, scene, point, aspect, 1.0 - smoothstep(0.0, .55, change));
  if (character > 0.0) scene = projectCharacter(characterMap, scene, point, aspect, smoothstep(.35, 1.0, change));

  vec2 above = vec2(uv.x, uv.y - ground);
  vec2 bars = equalizer(above) * meter;
  scene += mix(lightB, lightA, above.y * 4.0) * bars.x + mix(lightA, vec3(1.0), .4) * bars.y;

  if (scanlines > 0.0) {
    float roll = exp(-abs(fract(uv.y + seconds * .06) - .5) * 30.0);
    scene *= 1.0 - scanlines * (.34 * step(.5, fract(gl_FragCoord.y / 4.0)) - roll * .22);
  }
  scene = s3FilmGrain(scene, gl_FragCoord.xy, seconds, .035);
  color = vec4(max(scene * s3Vignette(uv, aspect, .8) + base * .35, 0.0), 1.0);
}`;
