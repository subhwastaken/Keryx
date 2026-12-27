"use client";

import { type ReactNode, useEffect, useRef } from "react";
import s from "./cta.module.css";

const VERT = "attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}";

/* One lamp, one cone of dusty air, one pool on the floor. All lengths are in CSS px, y down. */
const FRAG = `
precision highp float;
uniform vec2 uRes, uLamp;
uniform float uPx, uAngle, uHalf, uFloor, uPower, uTime;
uniform vec3 uBg, uBeam;

float hash(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p){
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1., 0.)), f.x), mix(hash(i + vec2(0., 1.)), hash(i + 1.), f.x), f.y);
}
float fbm(vec2 p){ float a = .5, v = 0.; for (int i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= .5; } return v; }

void main(){
  vec2 px = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y) / uPx;
  vec2 size = uRes / uPx;
  vec2 dir = vec2(sin(uAngle), cos(uAngle));
  vec2 v = px - uLamp;
  float along = dot(v, dir);
  float side = v.x * dir.y - v.y * dir.x;
  float dist = length(v);
  float tanH = tan(uHalf);

  // Pool: where the cone meets the floor, seen almost edge on.
  float drop = uFloor - uLamp.y;
  float hitX = uLamp.x + drop * tan(uAngle);
  float rx = drop * tanH / (cos(uAngle) * cos(uAngle)) * 1.12;
  vec2 e = vec2((px.x - hitX) / rx, (px.y - uFloor) / (rx * .17));
  float d = length(e);
  float floorMask = smoothstep(-rx * .10, rx * .03, px.y - uFloor);

  // Air: soft-edged cone with a few brighter shafts in it.
  float w = max(along, 0.) * tanH + 5.;
  float u = side / w;
  float cone = pow(max(0., 1. - u * u), 1.35) * step(0., along);
  float a = side / max(along, 1.) / tanH;
  float shafts = .52 + .5 * noise(vec2(a * 3.1 + 4., uTime * .05)) + .42 * pow(noise(vec2(a * 8.5 - 2., uTime * .07 + 9.)), 2.);
  float haze = .72 + .56 * fbm(vec2(px.x * .0042 - uTime * .035, px.y * .0032 + uTime * .02));
  float fall = 1. / (1. + along / size.y * 2.7);
  float air = cone * shafts * haze * fall * smoothstep(0., size.y * .05, along);
  // The cone ends on the near edge of the pool.
  float front = uFloor + rx * .17 * sqrt(max(0., 1. - e.x * e.x)) ;
  air *= 1. - smoothstep(uFloor - rx * .12, front, px.y);

  // Floor: worn boards, only visible where the light lands.
  float depth = max(px.y - uFloor + rx * .3, 1.);
  float grain = fbm(vec2((px.x - size.x * .5) / depth * 5., 900. / depth)) ;
  float wear = fbm(vec2(px.x * .012, px.y * .11));
  float pool = exp(-d * d * 1.9) * .82 + exp(-d * 1.5) * .15;
  float boards = pool * floorMask * (.35 + .55 * wear + .45 * grain);

  float glare = exp(-dist / (size.y * .017)) * 1.1 + exp(-dist / (size.y * .075)) * .28;
  float spill = exp(-dist / (size.y * .55)) * .035;

  float l = (air * .62 + boards * .78 + glare + spill) * uPower;
  vec3 c = uBg + uBeam * l * (1. - .25 * l);
  c += (hash(gl_FragCoord.xy + fract(uTime)) - .5) / 128.;
  gl_FragColor = vec4(c, 1.);
}`;

const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));

function compile(gl: WebGLRenderingContext) {
  const prog = gl.createProgram();
  if (!prog) return null;
  for (const [type, src] of [
    [gl.VERTEX_SHADER, VERT],
    [gl.FRAGMENT_SHADER, FRAG],
  ] as const) {
    const sh = gl.createShader(type);
    if (!sh) return null;
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    gl.attachShader(prog, sh);
  }
  gl.linkProgram(prog);
  return gl.getProgramParameter(prog, gl.LINK_STATUS) ? prog : null;
}

/** Any CSS colour to 0..1 rgb. */
function rgb(color: string) {
  const c = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!c) return [0, 0, 0];
  c.fillStyle = color;
  c.fillRect(0, 0, 1, 1);
  return [...c.getImageData(0, 0, 1, 1).data.slice(0, 3)].map((n) => n / 255);
}

export function Spotlight({ children }: { children: ReactNode }) {
  const stage = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const root = stage.current;
    const cv = canvas.current;
    if (!root || !cv) return;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const lit = [...root.querySelectorAll<HTMLElement>("[data-lit]")];

    const gl = cv.getContext("webgl", { antialias: false, alpha: false });
    const prog = gl && compile(gl);
    const loc: Record<string, WebGLUniformLocation | null> = {};
    if (gl && prog) {
      // biome-ignore lint/correctness/useHookAtTopLevel: WebGL call, not a React hook
      gl.useProgram(prog);
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const p = gl.getAttribLocation(prog, "p");
      gl.enableVertexAttribArray(p);
      gl.vertexAttribPointer(p, 2, gl.FLOAT, false, 0, 0);
      for (const n of "uRes uLamp uPx uAngle uHalf uFloor uPower uTime uBg uBeam".split(" "))
        loc[n] = gl.getUniformLocation(prog, n);
      const css = getComputedStyle(root);
      gl.uniform3fv(loc.uBg, rgb(css.getPropertyValue("--sec-bg")));
      gl.uniform3fv(loc.uBeam, rgb(css.getPropertyValue("--sec-beam")));
      cv.dataset.on = "";
    }

    // ---- geometry
    let W = 1;
    let H = 1;
    let lampX = 0;
    let lampY = 0;
    let half = 0.2;
    let home = 0;
    const px = 1; // the picture is soft, device resolution would be wasted

    function measure() {
      if (!root || !cv) return;
      W = root.clientWidth;
      H = root.clientHeight;
      cv.width = Math.round(W * px);
      cv.height = Math.round(H * px);
      const narrow = W < 700;
      lampX = W * (narrow ? 0.66 : 0.57);
      lampY = H * 0.045;
      const box = root.getBoundingClientRect();
      const t = lit[0].getBoundingClientRect();
      const cy = t.top - box.top + t.height / 2;
      const at = (x: number) => Math.atan2(x - box.left - lampX, cy - lampY);
      // Aim between the two ends of the heading, wide enough to hold it whatever its length.
      home = (at(t.left) + at(t.right)) / 2;
      half = clamp((at(t.right) - at(t.left)) / 2 / 0.74, 0.22, 0.56);
      for (const el of lit) {
        const r = el.getBoundingClientRect();
        el.style.setProperty("--lx", `${(lampX - (r.left - box.left)).toFixed(1)}px`);
        el.style.setProperty("--ly", `${(lampY - (r.top - box.top)).toFixed(1)}px`);
        el.style.setProperty("--half", `${half.toFixed(4)}rad`);
      }
    }

    // ---- state
    let angle = home;
    let vel = 0;
    let aim: number | null = null;
    let power = 1;
    let raf = 0;
    let last = 0;
    let time = 0;
    let visible = true;

    function draw() {
      if (!root) return;
      root.style.setProperty("--angle", `${angle.toFixed(4)}rad`);
      root.style.setProperty("--power", power.toFixed(3));
      if (!gl || !prog || !cv) return;
      gl.viewport(0, 0, cv.width, cv.height);
      gl.uniform2f(loc.uRes, cv.width, cv.height);
      gl.uniform2f(loc.uLamp, lampX, lampY);
      gl.uniform1f(loc.uPx, px);
      gl.uniform1f(loc.uAngle, angle);
      gl.uniform1f(loc.uHalf, half);
      gl.uniform1f(loc.uFloor, H * 0.845);
      gl.uniform1f(loc.uPower, power);
      gl.uniform1f(loc.uTime, time);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }

    /** The cue: half-power swing in from the wings, one stutter, then full. */
    const SWEEP = 1.25;
    function cue(t: number) {
      const k = t - SWEEP;
      if (k < 0) return 0.34 * clamp(t / 0.35, 0, 1);
      if (k < 0.07) return 0.95;
      if (k < 0.17) return 0.06;
      if (k < 0.23) return 0.7;
      if (k < 0.33) return 0.22;
      return 1 - 0.78 * Math.exp(-(k - 0.33) / 0.12);
    }

    function tick(now: number) {
      const dt = Math.min(0.034, (now - last) / 1000);
      last = now;
      time += dt;
      power = time < SWEEP + 1.4 ? cue(time) : 1;
      const free = aim !== null && time > SWEEP;
      const target = free ? (aim as number) : home;
      const k = time < SWEEP + 0.4 ? 17 : 42;
      const c = time < SWEEP + 0.4 ? 7 : 10.5;
      vel += ((target - angle) * k - vel * c) * dt;
      angle += vel * dt;
      draw();
      raf = visible ? requestAnimationFrame(tick) : 0;
    }

    measure();
    if (still) {
      angle = home;
      time = 4;
      draw();
    } else {
      angle = home - 0.95;
      draw();
      last = performance.now();
      raf = requestAnimationFrame(tick);
    }
    root.dataset.live = "";

    const ro = new ResizeObserver(() => {
      measure();
      if (still) angle = home;
      draw();
    });
    ro.observe(root);
    for (const el of lit) ro.observe(el);

    const io = new IntersectionObserver(([e]) => {
      visible = e.isIntersecting;
      if (visible && !raf && !still) {
        last = performance.now();
        raf = requestAnimationFrame(tick);
      }
    });
    io.observe(root);

    function point(e: PointerEvent) {
      if (!root) return;
      const b = root.getBoundingClientRect();
      const y = Math.max(e.clientY - b.top - lampY, H * 0.24);
      aim = clamp(Math.atan2(e.clientX - b.left - lampX, y), -0.98, 0.98);
    }
    const leave = () => {
      aim = null;
    };
    root.addEventListener("pointermove", point);
    root.addEventListener("pointerdown", point);
    root.addEventListener("pointerleave", leave);
    root.addEventListener("pointercancel", leave);
    root.addEventListener("focusin", leave);

    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      io.disconnect();
      root.removeEventListener("pointermove", point);
      root.removeEventListener("pointerdown", point);
      root.removeEventListener("pointerleave", leave);
      root.removeEventListener("pointercancel", leave);
      root.removeEventListener("focusin", leave);
    };
  }, []);

  return (
    <div className={s.stage} ref={stage}>
      <canvas ref={canvas} className={s.canvas} />
      <div className={s.content}>{children}</div>
    </div>
  );
}
