/**
 * Eight holes on a clock. Each could fire anywhere in its band; blocks stack where two could share 8 ms.
 * What the shot does to the ground is worked out here once a round, and the scene and the seismograph both
 * draw that one record.
 */
import { latest } from "../client/engine";
import { OPEN } from "../client/open";
import type { Shot } from "../client/ops";
import type { Bench } from "./_bench3d";
import { LONG, reading, type Reading, strip } from "./_seis";
import { type Felt, felt, line, Shake, sound } from "./_shake";
import { $, clamp, failed, finding, fit, fmt, INK, judge, loop, mix, mono, range, reader, reduced, rng, script, stage } from "./lib";

const TIMES = OPEN.shot.times;
const SPAN = [-11, 126] as const;
const WINDOW = 8;
declare const GROUND_WAVES: string;
/**
 * One pass of the shot clock: these milliseconds, 80 times slower than they happen; then 16 times slower
 * until the waves have gone by the house; then the rock falls, two and a half times slower than it would;
 * then a pause.
 */
const [FROM, UNTIL, SLOW, PASSED, PASS, FALLS, FALL, REST] = [-9, 124, 80, 430, 16, 2900, 2.5, 2.2] as const;
/** The most holes that went off within any 8 ms of each other. */
const together = (fired: number[]) => Math.max(...fired.map((a) => fired.filter((b) => b >= a && b < a + WINDOW).length));

export default function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, ".shot-view canvas");
  const view = $(root, "[data-scene]");
  const title = finding(root);
  const worst = reader(root, "worst");
  const limit = reader(root, "limit");
  const meter = $(root, "[data-meter]");
  const dial = $(root, "[data-clock] b");
  const pace = $(root, "[data-clock] span");
  const note = $(root, ".scene-note");
  const verdict = judge(root);
  const peak = reader(root, "peak");
  const walls = reader(root, "walls");
  const heard = reader(root, "heard");
  let bench: Bench | undefined;
  let shake: Shake | undefined;
  let house: Felt | undefined;
  let written: Reading | undefined;
  let shot: Shot | undefined;
  let [w, h] = [0, 0];
  const now = { scatter: OPEN.shot.scatter, charge: OPEN.shot.charge, limit: 82.6 };
  const goal = { ...now };

  // Each pass, every hole fires a little early or late, by lot, inside its band.
  const lots = rng(17);
  let luck = TIMES.map(() => lots() * 2 - 1);
  let clock: number = FROM;
  let still = 0;
  let round = 0;
  let fired = TIMES.map((t, i) => t + luck[i]! * now.scatter);

  const ask = latest("shot", (reply, q: { charge: number; distance: number; scatter: number }) => {
    if (!reply.ok) return failed(root, reply.error);
    shot = reply.data;
    goal.limit = Number(shot.limit);
    const over = shot.refusal !== null;
    const share = `${fmt(Number(shot.share) * 100)}%`;
    const holes = Math.round(Number(shot.worst) / q.charge);
    worst(`${fmt(shot.worst)} lb`, undefined, over ? "bad" : "good");
    limit(`${shot.limit} lb`);
    meter.style.setProperty("--at", `${Math.min(100, Number(shot.share) * 100).toFixed(1)}%`);
    meter.classList.toggle("over", over);
    title(`The worst 8 ms holds *${fmt(shot.worst)} lb* against a limit of ${shot.limit}`);
    if (!over) verdict("yes", "Within the limit", `The worst window uses ${share} of what’s allowed.`);
    else verdict("no", `Refused, ${shot.refusal!.code}`, holes > 1 ? `${holes} holes could fire in the same 8 milliseconds. That’s ${share} of what’s allowed.` : `One hole alone is ${share} of what’s allowed.`);
    bench?.set(q.charge, q.distance, over);
    frame.poke();
  });
  /** Works out what the house feels in this round, for where the sliders stand. */
  const listen = () => {
    if (!shake) return;
    house = felt(shake, distance.value, fired);
    written = reading(house);
    const most = together(fired) * charge.value;
    peak(`${written.most.toFixed(2)} in/s`, `the Bureau of Mines line gives ${line(distance.value, most).toFixed(2)}`, written.most >= 1 ? "bad" : "good");
    walls(`${written.strain < 9.95 ? written.strain.toFixed(1) : fmt(written.strain)} millionths`, "wallboard cracks at 300");
    heard(`${fmt(sound(distance.value, most))} dB`, "the federal limit is 133");
  };
  const send = () => {
    shake?.charge(charge.value);
    listen();
    goal.scatter = scatter.value;
    goal.charge = charge.value;
    ask({ ...OPEN.shot, distance: distance.value, charge: charge.value, scatter: scatter.value });
  };
  const scatter = range(root, "scatter", (v) => `±${v} ms`, send);
  const charge = range(root, "charge", (v) => `${v} lb`, send);
  const distance = range(root, "distance", (v) => `${fmt(v)} ft`, send);

  const ctx = fit(canvas, (a, b) => {
    [w, h] = [a, b];
    frame.poke();
  });
  const write = strip($<HTMLCanvasElement>(root, ".seis-view canvas"), () => frame.poke());
  const frame = loop(root, (dt) => {
    if (!w) return;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 10);
    for (const key of ["scatter", "charge", "limit"] as const) now[key] = mix(now[key], goal[key], k);
    // Once the last hole has fired time runs faster, and faster again when the house has come to rest.
    const rate = clock < PASSED ? Math.min(1000 / PASS, 1000 / SLOW + Math.max(0, clock - UNTIL) * 0.7) : Math.min(1000 / FALL, 1000 / PASS + (clock - PASSED) * 3.2);
    clock = Math.min(UNTIL + FALLS, clock + dt * rate);
    if (clock >= UNTIL + FALLS && (still += dt) > REST) {
      [clock, still] = [FROM, 0];
      round++;
      luck = TIMES.map(() => lots() * 2 - 1);
    }
    // What a slider changes takes hold with the next shot, as it would in the pit.
    if (clock <= FROM + dt * rate || reduced) {
      fired = TIMES.map((t, i) => t + luck[i]! * goal.scatter);
      listen();
    }
    // Held still for anyone who has asked for less motion.
    const ms = reduced ? 46 : clock;
    if (house) bench?.at(ms, fired, round, house);
    write(written, reduced ? LONG : ms);
    const slow = `slowed ${ms > PASSED + 60 ? FALL : ms > UNTIL + 40 ? PASS : SLOW} times`;
    if (pace.textContent !== slow) pace.textContent = slow;
    const said = ms > 999 ? `${(ms / 1000).toFixed(1)} s` : `${fmt(Math.max(0, ms))} ms`;
    note.style.opacity = ms > PASSED ? "0" : "";
    if (dial.textContent !== said) dial.textContent = said;
    paint(ms, fired);
  });

  function paint(ms: number, fired: number[]) {
    const small = w < 560;
    const x = (t: number) => ((t - SPAN[0]) / (SPAN[1] - SPAN[0])) * w;
    const px = w / (SPAN[1] - SPAN[0]);
    const axis = h - 24;
    const top = 54;
    ctx.clearRect(0, 0, w, h);
    ctx.textBaseline = "alphabetic";

    // How much could fire in the 8 ms around each moment
    const half = WINDOW / 2 + now.scatter;
    const cuts = TIMES.flatMap((t) => [t - half, t + half]).sort((a, b) => a - b);
    const most = Math.max(now.limit * 1.12, now.charge * 2.1, 60);
    const y = (lb: number) => mix(axis, top, lb / most);
    for (let i = 0; i + 1 < cuts.length; i++) {
      const [a, b] = [cuts[i]!, cuts[i + 1]!];
      if (b - a < 1e-6) continue;
      const count = TIMES.filter((t) => Math.abs((a + b) / 2 - t) <= half).length;
      if (!count) continue;
      const lb = count * now.charge;
      const legal = Math.min(lb, now.limit);
      const g = ctx.createLinearGradient(0, y(legal), 0, axis);
      g.addColorStop(0, "rgba(255,138,61,0.95)");
      g.addColorStop(1, "rgba(255,138,61,0.4)");
      ctx.fillStyle = g;
      ctx.fillRect(x(a), y(legal), (b - a) * px + 0.5, axis - y(legal));
      if (lb > now.limit + 0.05) {
        ctx.fillStyle = INK.no;
        ctx.fillRect(x(a), y(lb), (b - a) * px + 0.5, y(legal) - y(lb));
      }
    }

    // Each hole, where it was meant to fire and where it did this time
    TIMES.forEach((t, i) => {
      const age = ms - fired[i]!;
      const lit = !reduced && age >= 0 ? Math.exp(-age / 6) : 0;
      ctx.fillStyle = "rgba(13,12,8,0.42)";
      ctx.fillRect(x(t) - 0.75, y(now.charge), 1.5, axis - y(now.charge));
      ctx.fillStyle = age >= 0 ? `rgba(255,243,214,${0.35 + 0.65 * lit})` : "rgba(255,243,214,0.35)";
      ctx.beginPath();
      ctx.arc(x(fired[i]!), axis - 7, 3 + lit * 3, 0, 7);
      ctx.fill();
      ctx.fillStyle = "rgba(20,16,10,0.85)";
      ctx.font = mono(small ? 11 : 12.5, 700);
      ctx.textAlign = "center";
      ctx.fillText(String(i + 1), x(t), y(now.charge) + 16);
    });

    // The limit
    ctx.strokeStyle = "#fffdf6";
    ctx.lineWidth = 2;
    ctx.setLineDash([7, 5]);
    ctx.beginPath();
    ctx.moveTo(0, y(now.limit));
    ctx.lineTo(w, y(now.limit));
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.font = `650 ${small ? 12 : 13}px Inter, sans-serif`;
    ctx.textAlign = "right";
    ctx.lineWidth = 4;
    ctx.strokeStyle = "#12110d";
    ctx.lineJoin = "round";
    ctx.strokeText(`Limit ${now.limit.toFixed(1)} lb`, w - 2, y(now.limit) - 8);
    ctx.fillStyle = "#fffdf6";
    ctx.fillText(`Limit ${now.limit.toFixed(1)} lb`, w - 2, y(now.limit) - 8);
    ctx.font = `500 ${small ? 11.5 : 13}px Inter, sans-serif`;
    ctx.fillStyle = INK.muted;
    ctx.textAlign = "left";
    ctx.fillText(small ? "Pounds in the 8 ms around each moment" : "Pounds that could fire in the 8 ms around each moment", 0, 13);

    // The clock
    ctx.fillStyle = INK.line2;
    ctx.fillRect(0, axis, w, 1);
    ctx.fillStyle = INK.muted;
    ctx.font = mono(12);
    ctx.textAlign = "center";
    for (const t of [0, 25, 50, 75, 100]) {
      ctx.fillText(t === 0 ? "0 ms" : String(t), x(t), h - 5);
      ctx.fillRect(x(t), axis, 1, 5);
    }
    if (!reduced && ms < UNTIL) {
      ctx.fillStyle = "rgba(255,253,246,0.12)";
      ctx.fillRect(x(ms - WINDOW), top - 6, WINDOW * px, axis - top + 6);
      ctx.fillStyle = "#fffdf6";
      ctx.fillRect(x(ms) - 0.75, top - 6, 1.5, axis - top + 6);
    }

    // The worst window, from the engine
    if (shot) {
      const [a, b] = shot.window.map(Number) as [number, number];
      ctx.strokeStyle = shot.refusal ? INK.no : INK.go;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.roundRect(x(a), top - 12, (b - a) * px, axis - top + 12, 6);
      ctx.stroke();
      ctx.font = `700 ${small ? 11.5 : 12.5}px Inter, sans-serif`;
      ctx.fillStyle = ctx.strokeStyle;
      ctx.fillText("Worst 8 ms", clamp(x((a + b) / 2), 34, w - 34), top - 17);
    }
  }
  const waves = fetch(GROUND_WAVES).then(async (r) => {
    if (!r.ok) throw Error(`The ground waves answered ${r.status}`);
    shake = new Shake(await r.arrayBuffer());
    shake.charge(charge.value);
    listen();
    frame.poke();
    return shake;
  });
  // The scene reports it too, and the check against the limit works without it.
  waves.catch(() => {});
  send();
  void stage(view, async () => {
    const [{ bench: build }, ground] = await Promise.all([script(() => import("./_bench3d")), waves]);
    bench = await build(view, $<HTMLCanvasElement>(view, "canvas"), ground);
    bench.set(charge.value, distance.value, shot?.refusal != null);
    return bench;
  });
}
