/** After materializeGlsl and the sprite function of the scene shader. */
export const characterGlsl = /* glsl */ `
  /** Project a character as a hologram that rises from the lower edge, breathes and nods to the bass. */
  vec3 projectCharacter(sampler2D image, vec3 scene, vec2 point, float aspect, float shown) {
    vec2 imageSize = vec2(textureSize(image, 0));
    vec2 size = vec2(imageSize.x / imageSize.y, 1.0) * min(.74 * (1.0 - ground), aspect * .62);
    vec2 corner = vec2(aspect - size.x - .03, ground);
    vec2 place = (point - corner) / size;
    float height = clamp(place.y, 0.0, 1.0);
    vec3 progress = materialize(place, shown, changeStyle);
    vec2 posed = point;
    posed.x += sin(seconds * .7) * .007 * height * height + progress.x * size.x;
    posed.y = ground + (point.y - ground) * (1.0 + sin(seconds * 1.5) * .003 + level * .022 * height);
    float unstable = step(.93, s3Noise(vec2(seconds * 3.0, 4.0)));
    float row = floor(point.y * 150.0);
    posed.x += (s3Hash(vec2(row, floor(seconds * 12.0))) - .5) * .025 * unstable;
    vec4 figure = sprite(image, posed, corner, size) * smoothstep(0.0, .16, height) * progress.y;
    float lines = .78 + .22 * sin(point.y * 560.0 - seconds * 5.0);
    float sweep = exp(-abs(fract(point.y * 1.4 - seconds * .13) - .5) * 24.0);
    float middle = abs(place.x - .5) / (.3 + height * .25);
    float cone = step(0.0, place.y) * step(place.y, 1.02) * (1.0 - smoothstep(.5, 1.0, middle));
    float glow = cone * exp(-height * 4.5) * shown;
    vec3 light = figure.rgb * (lines * 1.7 + sweep) + lightB * figure.a * (.1 + sweep * .35) * lines;
    light += mix(lightA, vec3(1.0), .3) * progress.z * (figure.a * .9 + cone * .16);
    return mix(scene, scene * .12, figure.a * .9) + (light + lightB * glow * .22) * (1.0 + level * .5);
  }
`;
