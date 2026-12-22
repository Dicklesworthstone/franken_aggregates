/** Checks the built pages before they ship: one h1, a title, unique ids, no leaked `undefined`, and links that resolve. */
import { existsSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { out } from "./serve";

const problems: string[] = [];
const pages = (readdirSync(out, { recursive: true }) as string[]).filter((f) => f.endsWith(".html"));
const resolves = (url: string) => {
  const target = join(out, decodeURI(url.split(/[?#]/)[0]!));
  return existsSync(target) && (statSync(target).isFile() || existsSync(join(target, "index.html")));
};
for (const name of pages) {
  const html = await Bun.file(join(out, name)).text();
  const markup = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, "");
  const h1 = markup.match(/<h1\b/g)?.length ?? 0;
  if (h1 !== 1) problems.push(`${name}: ${h1} h1 elements`);
  if (!/<title>[^<]+<\/title>/.test(html)) problems.push(`${name}: no title`);
  const words = markup.replace(/<[^>]+>/g, " ");
  for (const bad of ["undefined", "NaN", "[object"]) if (words.includes(bad) || markup.includes(`="${bad}`)) problems.push(`${name}: "${bad}" in the page`);
  if (/[—]/.test(words)) problems.push(`${name}: an em dash in the copy`);
  const ids = [...markup.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!);
  for (const id of new Set(ids)) if (ids.filter((i) => i === id).length > 1) problems.push(`${name}: duplicate id #${id}`);
  for (const [, url] of markup.matchAll(/\s(?:href|src)="([^"]+)"/g)) {
    if (url!.startsWith("#")) {
      if (url!.length > 1 && !ids.includes(url!.slice(1))) problems.push(`${name}: ${url} has no target`);
    } else if (!/^(?:[a-z]+:|\/\/)/i.test(url!) && !resolves(url!)) problems.push(`${name}: ${url} does not resolve`);
  }
}
if (problems.length) {
  console.error([...new Set(problems)].map((p) => `  ✗ ${p}`).join("\n"));
  process.exit(1);
}
console.log(`Checked ${pages.length} pages: every link and id resolves (${relative(process.cwd(), out)}/).`);
