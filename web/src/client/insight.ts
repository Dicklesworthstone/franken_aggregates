/** One plain sentence about a season, from the engine's answer. The build writes the first one. */
import { grouped, usd } from "../money";
import type { Slate } from "./ops";
import { MARGIN, PRODUCTS } from "./open";

export function insight(s: Slate): string {
  const ton = s.ton.map(Number);
  const over = s.overflow.map(Number);
  const spill = over.indexOf(Math.max(...over));
  const name = (i: number) => PRODUCTS[i]!.toLowerCase();
  if (over[spill]! >= 1) {
    const v = ton[spill]!;
    return `The best plan still makes ${grouped(over[spill]!)} tons of ${name(spill)} nobody will buy this season. ${
      v < 0 ? `Each extra ton of it costs ${usd(-v, 2)}.` : `One more ton of it adds ${usd(v, 2)}.`
    }`;
  }
  if (ton.every((v, i) => Math.abs(v - MARGIN[i]!) < 0.005)) {
    return `Every market has room, so plant hours are the limit. One more hour is worth ${usd(s.hour[0])}.`;
  }
  const best = ton.indexOf(Math.max(...ton));
  if (best !== 0) {
    return `Premium has the best margin, $12 a ton, but one more ton of it adds ${usd(ton[0]!, 2)}. One more ton of ${name(best)} adds ${usd(ton[best]!, 2)}.`;
  }
  return `One more ton of premium adds ${usd(ton[0]!, 2)}, and one more plant hour adds ${usd(s.hour[0])}.`;
}
/** What limits the season: spare hours mean the markets do. */
export const limit = (s: Slate) =>
  Number(s.hours[2]) >= 0.5 ? `${grouped(Math.round(Number(s.hours[2])))} hours idle: the markets are full` : "The plant is running every hour it has";
