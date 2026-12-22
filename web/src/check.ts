/** Checks the built pages before they ship: one h1, a title, unique ids, no leaked `undefined`, links that resolve, and link previews that exist at the size they claim. */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { out } from "./serve";

const problems: string[] = [];
const pages = (readdirSync(out, { recursive: true }) as string[]).filter((f) => f.endsWith(".html"));
const resolves = (url: string) => {
  const target = join(out, decodeURI(url.split(/[?#]/)[0]!));
  return existsSync(target) && (statSync(target).isFile() || existsSync(join(target, "index.html")));
};
/** Width and height from a JPEG's frame header. */
const jpeg = (file: string) => {
  const b = readFileSync(file);
  for (let i = 2; i < b.length; i += 2 + b.readUInt16BE(i + 2)) {
    const kind = b[i + 1]!;
    if (kind >= 0xc0 && kind <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(kind)) return `${b.readUInt16BE(i + 7)}x${b.readUInt16BE(i + 5)}`;
  }
  return "no size";
};
const previews = new Map<string, string>();
for (const name of pages) {
  const html = await Bun.file(join(out, name)).text();
  const markup = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, "");
  const h1 = markup.match(/<h1\b/g)?.length ?? 0;
  if (h1 !== 1) problems.push(`${name}: ${h1} h1 elements`);
  if (!/<title>[^<]+<\/title>/.test(html)) problems.push(`${name}: no title`);
  for (const [tag, size] of [["og:image", "1200x630"], ["twitter:image", "1200x600"]] as const) {
    const url = html.match(new RegExp(`"${tag}" content="([^"]+)"`))?.[1];
    const file = url && join(out, new URL(url).pathname);
    if (!url?.includes("?v=") || !file || !existsSync(file)) problems.push(`${name}: ${tag} has no picture`);
    else if (jpeg(file) !== size) problems.push(`${name}: ${tag} is ${jpeg(file)}, not ${size}`);
    else if (name !== "404.html" && previews.has(url)) problems.push(`${name}: ${tag} is the one ${previews.get(url)} uses`);
    if (url && name !== "404.html") previews.set(url, name);
  }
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
// A class styled twice under its bare name is two things that share it, and the later one restyles the earlier.
const bare = [...readFileSync(process.env.CSS ?? join(import.meta.dir, "../static/site.css"), "utf8").matchAll(/(?<=\}\n|\*\/\n|\n\n)(\.[\w-]+) \{\n/g)].map((m) => m[1]!);
for (const name of new Set(bare)) if (bare.filter((n) => n === name).length > 1) problems.push(`site.css: ${name} is styled twice`);
if (problems.length) {
  console.error([...new Set(problems)].map((p) => `  ✗ ${p}`).join("\n"));
  process.exit(1);
}
console.log(`Checked ${pages.length} pages: every link, id and preview resolves (${relative(process.cwd(), out)}/).`);
