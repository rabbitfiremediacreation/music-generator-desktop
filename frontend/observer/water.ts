import { Mesh, PlaneGeometry, ShaderMaterial, Texture, Vector2, Vector3 } from "three";

/** Composite the live silhouette and its reflection over a single exposure of the hall. */
export function reservoir(figure: Texture) {
  const uniforms = {
    figure: { value: figure }, morning: { value: null as Texture | null }, hall: { value: new Texture() },
    page: { value: 0 }, dawn: { value: 0 }, axis: { value: .5 }, time: { value: 0 }, aspect: { value: 1 }, sun: { value: 0 }, foot: { value: 0 },
    pulse: { value: 0 }, core: { value: new Vector3() }, crop: { value: new Vector2() },
  };
  const shader = new ShaderMaterial({
    uniforms,
    vertexShader: `
      varying vec2 point;
      void main() {
        point = uv;
        gl_Position = vec4(position.xy, 0., 1.);
      }`,
    fragmentShader: `
      varying vec2 point;
      uniform sampler2D hall, figure, morning;
      uniform float page, axis, aspect, time, sun, dawn, foot, pulse;
      uniform vec3 core;
      uniform vec2 crop;

      float noise(vec2 cell) {
        vec3 p = fract(cell.xyx * vec3(.1031, .11369, .13787));
        p += dot(p, p.yzx + 19.19);
        return fract((p.x+p.y)*p.z);
      }

      float rain(vec2 p, float scale) {
        p.x += .048*p.y;
        vec2 uv = p * vec2(87., 2.8) * scale;
        float offset = noise(vec2(floor(uv.x), scale));
        uv.y += time * (2.1 + 1.8*offset) + offset*19.;
        vec2 d = fract(uv) - vec2(.15+.7*offset,.5);
        return step(.67,noise(floor(uv))) * max(0.,1.-abs(d.x)*14.) *
          max(0.,1.-abs(d.y)*15.) * (.13 + offset*.11);
      }

      vec4 actor(vec2 uv) {
        vec4 surface = texture2D(figure, uv);
        float coverage = page > 0. ? max(.001, surface.a) : 1.;
        vec3 mapped = toneMapping(surface.rgb / coverage);
        return vec4(linearToOutputTexel(vec4(mapped,1.)).rgb * coverage, surface.a);
      }

      void main() {
        vec2 p = (point-.5) * vec2(aspect,1.);
        vec2 uv = (point-.5)*crop+.5;
        uv.x += clamp((.5-axis)*crop.x, -.5*(1.-crop.x), .5*(1.-crop.x));
        float pool = 1.-smoothstep(.325,.399,uv.y);
        float radius = length(vec2((point.x-axis)*aspect,(point.y-max(.17,foot))*2.));
        float waves = sin(92.*radius-5.*time)*exp(-4.*radius);
        float chop = sin(uv.y*422.+time*1.7+sin(uv.x*64.+time)) +
          .55*sin(uv.y*763.-time*2.7+uv.x*85.);
        vec2 delta = vec2(chop*.0016, sin(uv.x*90.+time)*.0009 + waves*(.002+pulse*.011));
        vec3 color = texture2D(hall,uv+delta*pool).rgb;
        if (sun > 0.) {
          vec3 night = color;
          color = texture2D(morning,uv+delta*pool).rgb;
          if (dawn > 0.) {
            vec3 warm = vec3(.54,.305,.16);
            vec3 light = color * (1.72 - .72 * color);
            color = mix(warm, vec3(1.,.965,.90), light);
            color += vec3(.08,.02,0.) * smoothstep(.34,.8,light.r);
          }
          color = mix(night, color, sun);
        }
        if (page > 0.) {
          vec3 paper = mix(vec3(.027,.082,.086), vec3(1.,.973,.914), sun);
          float drift = .025*sin(uv.y*8.) + .012*sin(uv.y*15.+uv.x*9.);
          float distanceToLight = length(vec2((point.x-.5+drift)*max(aspect,1.), (point.y-.53)*.47));
          float edge = smoothstep(.33,.5,abs(point.x-.5));
          float detail = 1.-smoothstep(.035,.46,distanceToLight);
          color = mix(paper, color, (.24+.69*detail)*(1.-edge));
        }
        float water = pool;
        if (point.y < foot) {
          vec4 mirror = actor(vec2(point.x,2.*foot-point.y)+delta*vec2(4./aspect,3.));
          float strength = page > 0. ? 1.-smoothstep(.0,.24,foot-point.y) : 1.;
          color = mix(color,mirror.rgb*.54,mirror.a*.69*strength);
        } else {
          vec4 body = actor(point);
          color = color * (1.-body.a) + body.rgb;
          water *= 1.-body.a;
        }
        color += vec3(1.,.51,.17) * core.z * .57 * exp(-length((point-core.xy)*vec2(aspect,1.))*17.);
        color += vec3(.75,.85,.82) * (rain(p,1.) + rain(p,1.55)) * (1.-sun);
        color += mix(vec3(.44,.67,.67),vec3(.98,.67,.39),sun)*water*
          (.026+.39*pulse)*max(0.,waves+chop*.24);
        gl_FragColor = vec4(color,1.);
      }`,
  });
  const layer = new Mesh(new PlaneGeometry(2, 2), shader);
  layer.frustumCulled = false;
  return { layer, uniforms };
}
