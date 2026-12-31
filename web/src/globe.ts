// Draws the globe. This is the plain look; step 2.2 of the roadmap gives it its real one.

import type { Place } from "./messages.ts";

type Vector = [number, number, number];

/** Something shown at a place on the globe. */
export interface Mark {
  place: Place;
  /** In cents, or missing for a place where nobody sings now. */
  pitch?: number;
  /** Whether this is where the next note from the keyboard would be sung. */
  cursor?: boolean;
}

/** The land takes about this many seconds to reach a new shape. */
const MORPH = 0.7;
/** The light comes up over this many seconds, once there is land to see. */
const DAWN = 6;
const RADIANS = Math.PI / 180;
/** How far the globe can be tilted, in degrees. */
const STEEPEST = 85;

const GLOBE_VERTEX = `#version 300 es
uniform mat3 turn;
uniform vec2 scale;
uniform float way;
in vec3 place;
in vec4 before;
in vec4 after;
out vec3 point;
out vec4 surface;
void main() {
  surface = mix(before, after, way);
  vec3 seen = turn * place;
  point = place;
  gl_Position = vec4(seen.xy * scale, -0.5 * seen.z, 1.0);
}`;

const GLOBE_FRAGMENT = `#version 300 es
precision highp float;
uniform mat3 turn;
uniform float dawn;
in vec3 point;
in vec4 surface;
out vec4 colour;

vec3 between(float height, float low, vec3 a, float high, vec3 b) {
  return mix(a, b, clamp((height - low) / (high - low), 0.0, 1.0));
}

void main() {
  float height = surface.x;
  // The sea, and then the land from the coast to the peaks.
  vec3 deep = between(height, -3.0, vec3(0.024, 0.063, 0.227), -1.2, vec3(0.047, 0.157, 0.408));
  deep = between(height, -1.2, deep, -0.3, vec3(0.125, 0.361, 0.580));
  deep = between(height, -0.3, deep, 0.0, vec3(0.259, 0.549, 0.675));
  vec3 high = between(height, 0.0, vec3(0.361, 0.533, 0.259), 0.5, vec3(0.541, 0.549, 0.322));
  high = between(height, 0.5, high, 1.2, vec3(0.573, 0.439, 0.322));
  high = between(height, 1.2, high, 2.0, vec3(0.659, 0.580, 0.525));
  high = between(height, 2.0, high, 2.6, vec3(0.965, 0.965, 0.973));
  float edge = max(fwidth(height), 1e-6);
  float land = smoothstep(-0.5 * edge, 0.5 * edge, height);
  vec3 ground = mix(deep, high, land);

  float relief = mix(0.02, 0.11, land);
  vec3 up = normalize(turn * (normalize(point) - relief * surface.yzw));
  float light = 0.35 + 0.8 * max(dot(up, normalize(vec3(-0.45, 0.55, 0.7))), 0.0);
  // Before there is any land, only the edge of the sphere can be made out.
  float rim = pow(1.0 - max((turn * normalize(point)).z, 0.0), 3.0);
  vec3 dark = vec3(0.027, 0.032, 0.063) + 0.16 * rim * vec3(0.45, 0.55, 0.9);
  colour = vec4(mix(dark, ground * light, dawn), 1.0);
}`;

const MARK_VERTEX = `#version 300 es
uniform mat3 turn;
uniform vec2 scale;
uniform float pixel;
in vec3 place;
in vec2 look;
flat out vec2 kind;
out float facing;
void main() {
  vec3 seen = turn * place;
  facing = seen.z;
  kind = look;
  gl_Position = vec4(1.01 * seen.xy * scale, -0.5 * seen.z - 0.02, 1.0);
  gl_PointSize = pixel * look.x;
}`;

// Your voice has a colour that nothing else has. A dark edge keeps it clear of any land.
const MARK_FRAGMENT = `#version 300 es
precision highp float;
uniform float pixel;
flat in vec2 kind;
in float facing;
out vec4 colour;
void main() {
  if (facing < 0.0) discard;
  float size = 0.5 * kind.x;
  float away = length(gl_PointCoord - 0.5) * kind.x;
  float soft = 1.0 / pixel;
  vec3 voice = vec3(1.0, 0.45, 0.38);
  // 0 is a place that was sung from, 1 one that is sung from now, 2 where the keys point.
  float ring = 1.0 - smoothstep(1.25, 1.25 + soft, abs(away - (size - 3.0)));
  float dark = 1.0 - smoothstep(2.5, 2.5 + soft, abs(away - (size - 3.0)));
  float middle = kind.y == 0.0 ? size - 1.0 : 4.0;
  float core = 1.0 - smoothstep(middle, middle + soft, away);
  float edge = 1.0 - smoothstep(middle + 1.0, middle + 1.0 + soft, away);
  if (kind.y == 0.0) { ring = 0.0; dark = 0.0; }
  if (kind.y == 2.0) { core = 0.0; edge = 0.0; }
  float bright = max(core, ring);
  float whole = max(bright, 0.7 * max(dark, edge));
  colour = vec4(voice * bright, whole) * (kind.y == 0.0 ? 0.8 : 1.0);
}`;

export class Globe {
  /** The middle of the view, in degrees. */
  latitude = 15;
  longitude = 60;

  private readonly canvas: HTMLCanvasElement;
  private readonly gl: WebGL2RenderingContext;
  private globe!: Program;
  private marks!: Program;
  private places: Float32Array = new Float32Array();
  private triangles: Uint32Array = new Uint32Array();
  private surfaces: [Float32Array, Float32Array] = [new Float32Array(), new Float32Array()];
  private changed = -Infinity;
  private dawn = 0;
  private hasLand = false;
  private lastDraw = 0;

  /** Returns nothing if the browser can't draw it. */
  static on(canvas: HTMLCanvasElement): Globe | undefined {
    canvas.addEventListener("webglcontextcreationerror", (event) => {
      console.error("no WebGL2:", (event as WebGLContextEvent).statusMessage);
    });
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: true });
    return gl ? new Globe(canvas, gl) : undefined;
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    this.setUp();
    // A phone can take the graphics away while the page is hidden, and give them back empty.
    canvas.addEventListener("webglcontextlost", (event) => event.preventDefault());
    canvas.addEventListener("webglcontextrestored", () => this.setUp());
  }

  private setUp(): void {
    const { gl } = this;
    this.globe = new Program(gl, GLOBE_VERTEX, GLOBE_FRAGMENT, { place: 3, before: 4, after: 4 });
    this.marks = new Program(gl, MARK_VERTEX, MARK_FRAGMENT, { place: 3, look: 2 });
    gl.clearColor(5 / 255, 6 / 255, 14 / 255, 1);
    gl.enable(gl.DEPTH_TEST);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.globe.fill("place", this.places);
    this.globe.fill("before", this.surfaces[0]);
    this.globe.fill("after", this.surfaces[1]);
    gl.bindVertexArray(this.globe.arrays);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, this.triangles, gl.STATIC_DRAW);
  }

  shape(places: Float32Array, triangles: Uint32Array): void {
    this.places = places;
    this.triangles = triangles;
    this.clear();
    this.setUp();
  }

  /** Back to the dark sphere before the song. */
  clear(): void {
    const flat = () => new Float32Array((4 * this.places.length) / 3);
    this.surfaces = [flat(), flat()];
    this.globe.fill("before", this.surfaces[0]);
    this.globe.fill("after", this.surfaces[1]);
    this.changed = -Infinity;
    this.dawn = 0;
    this.hasLand = false;
  }

  /** The land moves smoothly from where it is now to this. */
  land(surface: Float32Array): void {
    const now = performance.now() / 1000;
    if (!this.hasLand) {
      // Out of the dark, there is nothing to move from.
      this.surfaces = [surface, surface];
    } else {
      const way = this.way(now);
      const [older, newer] = this.surfaces;
      this.surfaces = [older.map((old, i) => old + way * (newer[i]! - old)), surface];
    }
    this.hasLand = true;
    this.changed = now;
    this.globe.fill("before", this.surfaces[0]);
    this.globe.fill("after", this.surfaces[1]);
  }

  private way(now: number): number {
    const x = Math.min(1, (now - this.changed) / MORPH);
    return x * x * (3 - 2 * x);
  }

  /** In the page's pixels, like the pointer. */
  private outline(): { x: number; y: number; radius: number } {
    const { left, top, width, height } = this.canvas.getBoundingClientRect();
    const radius = Math.min(0.46 * width, 0.46 * height, Math.max(0.5 * height - 130, 0.4 * height));
    return { x: left + width / 2, y: top + height / 2, radius };
  }

  get radius(): number {
    return this.outline().radius;
  }

  /** The place under a point of the page, or nothing beside the globe. */
  placeAt(pageX: number, pageY: number): Place | undefined {
    const { x: middleX, y: middleY, radius } = this.outline();
    let x = (pageX - middleX) / radius;
    let y = (middleY - pageY) / radius;
    const away = Math.hypot(x, y);
    // Fingers are wide, so a touch just beside the globe still counts.
    if (away > 1.06) return undefined;
    if (away > 0.999) [x, y] = [(0.999 * x) / away, (0.999 * y) / away];
    const seen: Vector = [x, y, Math.sqrt(1 - x * x - y * y)];
    const rows = this.turn();
    const point = [0, 1, 2].map((k) => rows[0]![k]! * seen[0] + rows[1]![k]! * seen[1] + rows[2]![k]! * seen[2]);
    return placeOf(point as Vector);
  }

  /** Turns the view, but never over the poles. */
  turnBy(east: number, north: number): void {
    this.longitude = (((this.longitude + east) % 360) + 360) % 360;
    this.latitude = Math.max(-STEEPEST, Math.min(STEEPEST, this.latitude + north));
  }

  /** The directions right, up and towards the viewer. */
  private turn(): [Vector, Vector, Vector] {
    const [lat, lon] = [this.latitude * RADIANS, this.longitude * RADIANS];
    const [sinLat, cosLat, sinLon, cosLon] = [Math.sin(lat), Math.cos(lat), Math.sin(lon), Math.cos(lon)];
    return [
      [-sinLon, cosLon, 0],
      [-sinLat * cosLon, -sinLat * sinLon, cosLat],
      [cosLat * cosLon, cosLat * sinLon, sinLat],
    ];
  }

  draw(marks: readonly Mark[]): void {
    const { gl, canvas } = this;
    const now = performance.now() / 1000;
    const passed = Math.min(0.1, now - this.lastDraw);
    this.lastDraw = now;
    if (this.hasLand) this.dawn = Math.min(1, this.dawn + passed / DAWN);

    // More than two pixels for each of the page's costs a lot and shows little.
    const pixel = Math.min(2, devicePixelRatio);
    const [width, height] = [Math.round(canvas.clientWidth * pixel), Math.round(canvas.clientHeight * pixel)];
    if (canvas.width !== width || canvas.height !== height) [canvas.width, canvas.height] = [width, height];
    gl.viewport(0, 0, width, height);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (this.triangles.length === 0 || gl.isContextLost()) return;

    const { radius } = this.outline();
    const scale: [number, number] = [(2 * radius) / canvas.clientWidth, (2 * radius) / canvas.clientHeight];
    const rows = this.turn();
    const turn = [0, 1, 2].flatMap((column) => rows.map((row) => row[column]!));

    this.globe.use();
    gl.uniformMatrix3fv(this.globe.uniform("turn"), false, turn);
    gl.uniform2fv(this.globe.uniform("scale"), scale);
    gl.uniform1f(this.globe.uniform("way"), this.way(now));
    gl.uniform1f(this.globe.uniform("dawn"), this.dawn);
    gl.drawElements(gl.TRIANGLES, this.triangles.length, gl.UNSIGNED_INT, 0);

    if (marks.length === 0) return;
    this.marks.fill("place", new Float32Array(marks.flatMap(({ place }) => vectorOf(place))));
    this.marks.fill("look", new Float32Array(marks.flatMap(lookOf)));
    this.marks.use();
    gl.uniformMatrix3fv(this.marks.uniform("turn"), false, turn);
    gl.uniform2fv(this.marks.uniform("scale"), scale);
    gl.uniform1f(this.marks.uniform("pixel"), pixel);
    gl.enable(gl.BLEND);
    gl.drawArrays(gl.POINTS, 0, marks.length);
    gl.disable(gl.BLEND);
  }
}

/** The size of a mark in the page's pixels, and its kind. */
function lookOf({ pitch, cursor }: Mark): [number, number] {
  if (pitch !== undefined) {
    // Low notes draw broad land, so their ring is wide.
    return [Math.max(24, 74 - pitch / 80), 1];
  }
  return cursor ? [30, 2] : [7, 0];
}

function vectorOf({ latitude, longitude }: Place): Vector {
  const [lat, lon] = [(latitude / 100) * RADIANS, (longitude / 100) * RADIANS];
  return [Math.cos(lat) * Math.cos(lon), Math.cos(lat) * Math.sin(lon), Math.sin(lat)];
}

function placeOf([x, y, z]: Vector): Place {
  const latitude = Math.asin(Math.max(-1, Math.min(1, z))) / RADIANS;
  return place(latitude, Math.atan2(y, x) / RADIANS);
}

/** A place in whole hundredths of a degree, from degrees. */
export function place(latitude: number, longitude: number): Place {
  const around = Math.round(100 * longitude) % 36000;
  return { latitude: Math.round(100 * latitude), longitude: (around + 36000) % 36000 };
}

/** A pair of shaders and what they are fed. */
class Program {
  readonly arrays: WebGLVertexArrayObject;
  private readonly gl: WebGL2RenderingContext;
  private readonly program: WebGLProgram;
  private readonly buffers = new Map<string, WebGLBuffer>();
  private readonly uniforms = new Map<string, WebGLUniformLocation | null>();

  constructor(gl: WebGL2RenderingContext, vertex: string, fragment: string, inputs: Record<string, number>) {
    this.gl = gl;
    this.program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(this.program, shader);
    }
    gl.linkProgram(this.program);
    if (!gl.getProgramParameter(this.program, gl.LINK_STATUS)) {
      const shaders = gl.getAttachedShaders(this.program) ?? [];
      const why = shaders.map((shader) => gl.getShaderInfoLog(shader)).join("\n");
      throw new Error(`the globe can't be drawn: ${gl.getProgramInfoLog(this.program)}\n${why}`);
    }
    this.arrays = gl.createVertexArray();
    gl.bindVertexArray(this.arrays);
    for (const [name, size] of Object.entries(inputs)) {
      const buffer = gl.createBuffer();
      this.buffers.set(name, buffer);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      const at = gl.getAttribLocation(this.program, name);
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, size, gl.FLOAT, false, 0, 0);
    }
  }

  fill(input: string, values: Float32Array): void {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffers.get(input)!);
    gl.bufferData(gl.ARRAY_BUFFER, values, gl.DYNAMIC_DRAW);
  }

  use(): void {
    this.gl.useProgram(this.program);
    this.gl.bindVertexArray(this.arrays);
  }

  uniform(name: string): WebGLUniformLocation | null {
    let uniform = this.uniforms.get(name);
    if (uniform === undefined) {
      uniform = this.gl.getUniformLocation(this.program, name);
      this.uniforms.set(name, uniform);
    }
    return uniform;
  }
}
