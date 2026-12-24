/** The forecasts in registries/day1_tape, sealed on December 23, 2026: what the figure fetches, and its opening state. */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { answer } from "./answers";
import { FIRST, sealedRequest, span, SUBJECTS, type Sealed, type Tape } from "./client/forecasts";
import { repoDir } from "./facts";

const dir = join(repoDir, "registries/day1_tape/commitments");
const read = (id: string, name: string) => readFileSync(join(dir, id, name), "utf8");
/** The forecasts that the figure shows; the tape has gained others since, about other publishers' numbers. */
const drawn = Object.values(SUBJECTS).flatMap((s) => s.times.map(([t]) => s.id(t)));
export const tape: Tape = Object.fromEntries(
  readdirSync(dir)
    .filter((id) => drawn.includes(id))
    .sort()
    .map((id): [string, Sealed] => [
      id,
      { commitment: read(id, "commitment.json"), distribution: read(id, "distribution.bin"), baseline: read(id, "baseline.bin"), inputs: read(id, "as_of_inputs.bin") },
    ]),
);
const text = JSON.stringify(tape);
/** What the figure fetches when it's near the screen. The build writes it. */
export const file: [path: string, data: string] = [`/assets/forecasts-${Bun.hash(text).toString(16).padStart(16, "0").slice(0, 10)}.json`, text];

const subject = SUBJECTS[FIRST.subject]!;
const first = tape[subject.id(FIRST.time)]!;
const range = span(subject, await answer("forecast", sealedRequest(first, 0)));
/** The state the figure opens in. */
export const opening = { subject, range, reply: await answer("forecast", sealedRequest(first, range.start)) };
