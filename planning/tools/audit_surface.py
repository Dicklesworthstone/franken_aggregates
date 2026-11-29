#!/usr/bin/env python3
"""Audit the Markdown surface contracts. Run with python3 -I.

Exit 3 reports findings, exit 0 reports a clean audit, and exit 2 denotes bad
arguments or missing inputs. --format json includes the extracted inventory.
Only source documents are read. No CLI example or external command is run.
"""

import argparse
from collections import defaultdict
from dataclasses import asdict, dataclass, replace
from hashlib import sha256
import json
from pathlib import Path
import re
import sys


REF = re.compile(r"\bFQUARRY-REF-\d{3}\b")
FLAG = re.compile(r"(?<![\w-])--[a-z][a-z0-9-]*")
WORD = re.compile(r"[a-z][a-z0-9-]*(?=\s|$)")
ROOT = re.compile(r"(?<![\w.-])fquarry(?=\s|$|[.,;)])")
SHELL_SEPARATOR = re.compile(r"""(?:'[^']*'|"[^"]*"|<[^>]+>)|(&&|\|\||[;|])""")
HOME = re.compile(r"^\d+\.\d+\s+(?:verbs\b|agent surface\b|refusals and verbs\b)", re.I)
INLINE = re.compile(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)", re.S)
EXIT = re.compile(
    r'\bexit(?:s|[ _-]+(?:codes?|status))?(?:\s+of)?(?:-(?=\d))?["`\s:=/]*'
    r'(-?\d+(?:(?:\s*[/,–—-]\s*|\s+or\s+|\s+through\s+)\d+)*)\b',
    re.I,
)
WORLDS = {"Sim", "Replay", "Shadow", "Reality"}
PRESENTATION = {
    "--json", "--explain", "--all-stages", "--check-absences",
    "--check-parity", "--require-noncircular", "--validate",
}
REQUIRED_MODES = {"--draft", "--synthetic", "--dry-run", "--save-draft"}


@dataclass(frozen=True, order=True)
class Source:
    file: str
    line: int
    section: str
    text: str

    def __str__(self):
        return f"{self.file}:{self.line}"


@dataclass(frozen=True)
class Command:
    source: Source
    path: str
    argv: str
    flags: tuple[str, ...]
    required: tuple[str, ...]
    groups: tuple[tuple[str, ...], ...]
    positional: int
    audience: tuple[str, ...]
    kind: str


@dataclass(frozen=True)
class RefUse:
    source: Source
    code: str
    kind: str
    exit: int | None = None
    meaning: str = ""
    owner: str = ""
    section: str = ""


@dataclass(frozen=True)
class Finding:
    category: str
    subject: str
    severity: str
    uses: tuple[Source, ...]
    contract: tuple[Source, ...]
    fix: str


def cells(line):
    """Split Markdown rows without splitting pipes inside code or escapes."""
    if not line.strip().startswith("|"):
        return []
    row = line.strip().strip("|")
    fields = re.split(r"(?<!\\)\|", INLINE.sub(lambda m: m[0].replace("|", r"\|"), row))
    return [field.strip().replace(r"\|", "|") for field in fields]


class Document:
    def __init__(self, path):
        self.name = path.name
        data = path.read_bytes()
        self.digest = sha256(data).hexdigest()
        self.lines = data.decode("utf-8").splitlines()
        self.sources = []
        self.fences = []
        self.tables = {}
        section = fence = ""
        header = []
        for n, line in enumerate(self.lines, 1):
            if not fence and line.startswith("#"):
                section = line.lstrip("# ")
            self.sources.append(Source(self.name, n, section, line.strip()))
            old_fence = fence
            if line.strip().startswith("```"):
                fence = "" if fence else line.strip()[3:] or "plain"
            self.fences.append(old_fence or fence)
            fields = [] if old_fence else cells(line)
            if not fields:
                header = []
            elif n < len(self.lines) and re.match(r"^\s*\|\s*:?-", self.lines[n]):
                header = [field.lower() for field in fields]
            elif header and not re.match(r"^\s*\|\s*:?-", line):
                self.tables[n] = (header, fields)

    def chunks(self):
        """Yield inline-code paragraphs and fences without crossing boundaries."""
        at = 0
        while at < len(self.lines):
            fence = self.fences[at]
            if self.lines[at].strip().startswith("```") or not self.lines[at].strip():
                at += 1
                continue
            if fence:
                end = at + 1
                while (end < len(self.lines) and self.lines[end - 1].rstrip().endswith("\\")
                       and self.fences[end] == fence):
                    end += 1
                yield at, " ".join(line.rstrip().removesuffix("\\") for line in self.lines[at:end]), True
                at = end
                continue
            end = at + 1
            if not self.lines[at].lstrip().startswith("|"):
                while end < len(self.lines) and (
                    self.lines[end].strip()
                    and not self.fences[end]
                    and not self.lines[end].lstrip().startswith(("|", "#", "- "))
                ):
                    end += 1
            yield at, "\n".join(self.lines[at:end]), False
            at = end


def command_path(text):
    rest = text.strip()
    words = []
    while match := WORD.match(rest):
        words.append(match[0])
        rest = rest[match.end():].lstrip()
        if words == ["robot-docs", "verb"]:
            break  # The described command path is a positional argument.
    return " ".join(words), rest


def audiences(row):
    headers, data = row
    roles = set()
    for title, value in zip(headers, data):
        if title in {"audience", "role", "roles", "caller", "callers"}:
            roles.update(term.strip(" `").casefold() for term in re.split(r"[,/·]", value) if term.strip(" `"))
        if "world" not in title:
            continue
        if "all worlds" in value.lower():
            roles.update(WORLDS)
            continue
        if title == "world and return":
            value = value.split(",", 1)[0]
        roles.update(WORLDS.intersection(re.findall(r"[A-Za-z]+", value)))
    return tuple(sorted(roles))


def command(source, text, kind, row=([], [])):
    path, tail = command_path(text.removeprefix("fquarry").strip())
    headers, data = row
    listed = "key flags" in headers and kind == "home"
    if listed:
        tail += " " + data[headers.index("key flags")]
    flags = tuple(sorted(set(FLAG.findall(tail))))
    required = set()
    if not listed:
        for m in FLAG.finditer(tail):
            optional = tail[:m.start()].count("[") > tail[:m.start()].count("]")
            value = re.match(r"(?:\s+|=)(<[^>]+>|[A-Z][\w.:-]*|[^\s,`\[\]]+)", tail[m.end():])
            if not optional and (m[0] in REQUIRED_MODES or value and not value[1].startswith("--")):
                if m[0] not in PRESENTATION and not m[0].startswith("--show-"):
                    required.add(m[0])
    groups = tuple(tuple(sorted(FLAG.findall(m[0]))) for m in
                   re.finditer(r"\(--[a-z0-9-]+(?:\|--[a-z0-9-]+)+\)", tail))
    before_flags = FLAG.split(tail, maxsplit=1)[0].strip(" [`")
    positional = len(re.findall(r"<[^>]+>(?:\.\.\.)?|[^\s,`\[\]]+", before_flags))
    return Command(source, path, text, flags, tuple(sorted(required)), groups, positional, audiences(row), kind)


def command_kind(doc, i, raw, prefix, following, fenced):
    row = doc.tables.get(i + 1, ([], []))
    headers, data = row
    title = doc.sources[i].section
    if len(headers) > 1 and "exit" in headers and headers[0] != "verb":
        return "remedy"
    if not HOME.search(title):
        if raw == "fquarry robot-docs verb" and following.lstrip().startswith("help"):
            return "mention"
        if re.search(r"\b(?:follows|follows the)\s*$", prefix):
            return "mention"
        return "call"
    if headers and headers[0].startswith("verb") and raw in data[0]:
        return "home"
    if re.search(r"\b(?:reuse|see|use|apply)(?: the)?\s*$", prefix, re.I):
        return "mention"
    if re.match(r"\s*(?:\(§[\d.]+\)\s+)?(?:owns|alone)\b", following):
        return "mention"
    if "retain their existing owners" in following:
        return "call"
    if fenced or prefix.strip() in {"", "-", "and", "or"} or re.match(
        r"\s*(?:returns?|exposes?|shows?|describes?|checks?|takes?)\b", following
    ):
        return "home"
    return "call"


def shell_commands(block):
    # Preserve spec alternatives such as "csv|api" and "(--list|--raw)".
    start = 0
    for match in SHELL_SEPARATOR.finditer(block):
        if (match[1] and not (match.start() and block[match.start() - 1] == "\\")
                and (match[1] != "|" or re.match(r"\s+|fquarry\b", block[match.end():]))):
            yield block[start:match.start()]
            start = match.end()
    yield block[start:]


def extract_commands(docs):
    result = []
    shorthand = []
    for doc in docs:
        for at, block, fenced in doc.chunks():
            if fenced:
                for segment in shell_commands(block):
                    match = re.match(r"^\s*(?:\$\s+)?(?:[A-Z_]\w*=[^\s]+\s+)*"
                                     r"(fquarry(?:\s+.*)?$)", segment)
                    if match:
                        raw = match[1].strip()
                        result.append(command(doc.sources[at], raw, command_kind(doc, at, raw, "", "", True)))
                continue
            for m in INLINE.finditer(block):
                i = at + block.count("\n", 0, m.start())
                source = doc.sources[i]
                raw = " ".join(m[2].split())
                prefix = block[block.rfind("\n", 0, m.start()) + 1:m.start()]
                kind = command_kind(doc, i, raw, prefix, block[m.end():], False)
                if ROOT.match(raw):
                    row = doc.tables.get(i + 1, ([], []))
                    if raw.startswith("fquarry <"):
                        kind = "syntax"
                    result.append(command(source, raw, kind, row))
                elif HOME.search(source.section) and kind != "remedy":
                    if re.match(r"^[a-z][a-z0-9 -]*(?=\s+--)", raw) or re.match(
                        r"^[a-z][a-z0-9-]*$", raw
                    ) and re.match(r"\s+(?:returns?|exposes?|checks?|follows?|takes?)\b", block[m.end():]):
                        shorthand.append((source, raw))
                    elif FLAG.match(raw) and prefix.rstrip().endswith("Use"):
                        # An adjacent readout paragraph can advertise optional diagnostic switches.
                        previous = next((h for h in reversed(result) if h.source.file == source.file
                                         and h.source.section == source.section and h.kind == "home"), None)
                        if previous:
                            index = result.index(previous)
                            result[index] = replace(previous, flags=tuple(sorted(set(previous.flags) | set(
                                FLAG.findall(block[m.start():].split(".", 1)[0])
                            ))))
            inline_removed = INLINE.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), block)
            for i, line in enumerate(inline_removed.splitlines(), at):
                match = re.match(r"^\s*(?:\$\s+)?(fquarry\s+(?:[a-z][a-z0-9-]*\b|--).*)$", line)
                if match:
                    raw = match[1].strip()
                    result.append(command(doc.sources[i], raw, command_kind(doc, i, raw, "", "", False)))
    scopes = defaultdict(set)
    for hit in result:
        if hit.path:
            scopes[hit.source.file, hit.source.section].add(hit.path)
    for source, raw in shorthand:
        path, _ = command_path(raw)
        in_scope = scopes[source.file, source.section]
        if " " in path and path.split()[0] in {p.split()[0] for p in in_scope}:
            result.append(command(source, "fquarry " + raw, "home"))
        elif " " not in path:
            matches = {p for p in in_scope if p.split()[-1] == path}
            prefixes = {p.rsplit(" ", 1)[0] for p in in_scope if " " in p}
            if len(matches) == 1:
                prefix = next(iter(matches)).rsplit(" ", 1)[0]
            elif len(prefixes) == 1:
                prefix = next(iter(prefixes))
            else:
                continue
            result.append(command(source, f"fquarry {prefix} {raw}", "home"))
    return sorted(set(result), key=lambda hit: (hit.source, hit.argv))


def numbers(text):
    """Expand slash lists and inclusive ranges in explicit exit fields."""
    result = []
    for value in re.split(r"\s*(?:[/,]|\bor\b)\s*", text):
        span = re.fullmatch(r"(-?\d+)\s*(?:[-–—]|through)\s*(\d+)", value)
        if span:
            lo, hi = map(int, span.groups())
            result.extend(range(lo, hi + 1) if 0 <= hi - lo <= 100 else (lo, hi))
        elif re.fullmatch(r"-?\d+", value):
            result.append(int(value))
    return result


def explicit_exit(text):
    match = EXIT.search(text)
    if match:
        values = numbers(match[1])
        if len(values) == 1:
            return values[0]
    return None


def outcome_column(headers):
    return next((n for n, col in enumerate(headers) if col in {"exit", "exit code", "exit status"}), None)


def extract_refusals(docs, generated):
    result = []
    for doc in [*docs, generated]:
        for source, fence in zip(doc.sources, doc.fences):
            line = source.text
            found = list(REF.finditer(line))
            if not found:
                continue
            fields = line.split("|") if fence == "PART-REGISTERS" else cells(line)
            if fence == "PART-REGISTERS" and len(fields) >= 3 and REF.fullmatch(fields[0].strip()):
                code, meaning, section = (x.strip() for x in fields[:3])
                result.append(RefUse(source, code, "register", explicit_exit(meaning), meaning, doc.name, section))
                continue
            if doc is generated or doc.name == "PI_lead.md":
                if len(fields) >= 3 and REF.fullmatch(fields[0].strip("` ")):
                    owner = fields[3] + ".md" if len(fields) > 3 else ""
                    result.append(RefUse(source, fields[0].strip("` "), "projection",
                                         explicit_exit(fields[1]), fields[1], owner, fields[2]))
                    continue
            headers, data = doc.tables.get(source.line, ([], []))
            col = outcome_column(headers)
            table_codes = REF.findall(data[0]) if col is not None else []
            exits = numbers(data[col].strip("` ")) if col is not None else []
            meaning = ""
            if table_codes:
                trigger = next((i for i, h in enumerate(headers) if "trigger" in h or "condition" in h), None)
                if trigger is not None:
                    meaning = re.sub(r"`fquarry.*", "", data[trigger]).strip()
            for occurrence, match in enumerate(found):
                code = match[0]
                kind = "citation"
                value = None
                label = ""
                if occurrence < len(table_codes) and code == table_codes[occurrence]:
                    kind = "refusal row"
                    if len(exits) == len(table_codes):
                        value = exits[occurrence]
                    elif len(exits) == 1:
                        value = exits[0]
                    symbol = re.search(re.escape(code) + r"\s+`([A-Z][a-z]+[A-Z]\w+)`", data[0])
                    label = f"[{symbol[1]}] {meaning}" if symbol else meaning
                else:
                    next_ref = found[occurrence + 1].start() if occurrence + 1 < len(found) else len(line)
                    tail = line[match.end():next_ref]
                    if not tail.strip("` .,"):
                        following = doc.lines[source.line] if source.line < len(doc.lines) else ""
                        if re.match(r"^\s*(?:\(\s*)?exit\s+\d", following, re.I):
                            tail += " " + following
                    nearby = re.match(r"^[`*\s]*(?:[,;]\s*|\(\s*)?(?:exit(?:s| code)?\s*)(-?\d+)\b", tail, re.I)
                    paren = re.match(r"^[`*\s]*\(\s*(-?\d+)\s*\)", tail)
                    if nearby or paren:
                        value = int((nearby or paren)[1])
                result.append(RefUse(source, code, kind, value, label))
    return result


def extract_exits(docs, refs):
    results = {(ref.source, ref.exit, False) for ref in refs if ref.exit is not None}
    for doc in docs:
        for source in doc.sources:
            for m in EXIT.finditer(source.text):
                before = source.text[:m.start()]
                after = source.text[m.end():]
                forbidden = bool(re.search(r"\b(?:reject|never|forbid)\s*$", before, re.I) or
                                 re.match(r"\s+(?:is|are)\s+(?:never|unassigned|forbidden|reserved)", after, re.I))
                for value in numbers(m[1]):
                    results.add((source, value, forbidden))
            head, row = doc.tables.get(source.line, ([], []))
            col = outcome_column(head)
            if col is not None:
                # The disposition column may spell a list as "0 pass · 4 pending".
                for m in re.finditer(r"(?:^|[·/,])\s*(-?\d+)\b", row[col]):
                    results.add((source, int(m[1]), False))
    return sorted(results)


def related(verb, homes, registry):
    noun = verb.split(" ", 1)[0]
    neighbors = [where.source for path, entries in homes.items() for where in entries
                 if path.split(" ", 1)[0] == noun]
    if neighbors:
        return (registry, min(neighbors))
    return (registry,)


def add(findings, category, subject, uses, contracts, fix, severity="major"):
    findings.append(Finding(category, subject, severity, tuple(sorted(set(uses))),
                            tuple(sorted(set(contracts))), fix))


def command_findings(commands, registry, docs):
    homes = defaultdict(list)
    for hit in commands:
        if hit.kind == "home" and hit.path:
            homes[hit.path].append(hit)
    # Combine a bare prose definition with its otherwise concrete, same-section recovery form.
    for path, definitions in homes.items():
        for index, home in enumerate(definitions):
            if home.flags or home.positional:
                continue
            remedies = [hit for hit in commands if hit.path == path and hit.kind == "remedy" and
                        hit.source.file == home.source.file and hit.source.section == home.source.section and
                        (hit.flags or hit.positional)]
            if remedies:
                flags = tuple(sorted({flag for hit in remedies for flag in hit.flags}))
                typed = min(remedies, key=lambda hit: (len(hit.required), hit.positional, hit.source))
                definitions[index] = replace(home, flags=flags, required=typed.required,
                                             groups=typed.groups, positional=typed.positional)
    for doc in docs:
        for source in doc.sources:
            m = re.search(r"`([a-z][a-z -]+)` as an alias", source.text)
            if not m:
                continue
            for home in list(homes.get(m[1].split()[0] + " explain", [])):
                homes[m[1]].append(home)
    findings = []
    grouped = defaultdict(list)
    for hit in commands:
        if hit.kind not in {"home", "mention", "syntax"} and hit.path:
            grouped[hit.path].append(hit)
    for path, calls in sorted(grouped.items()):
        definitions = homes.get(path, [])
        if not definitions:
            prefix_only = any(p.startswith(path + " ") for p in homes)
            concrete = [c for c in calls if not prefix_only or c.kind == "remedy" or c.flags]
            if concrete:
                file = ", ".join(sorted({c.source.file for c in concrete}))
                add(findings, "undefined command", path, [c.source for c in concrete],
                    related(path, homes, registry),
                    f"Correct the call in {file} or add one owning verb definition and register its argv in P5.md.",
                    "structural" if any(c.kind == "remedy" for c in concrete) else "major")
            continue
        allowed = set().union(*(home.flags for home in definitions))
        unknown = defaultdict(list)
        missing = defaultdict(list)
        for hit in calls:
            for flag in set(hit.flags) - allowed - {"--json"}:
                unknown[flag].append(hit.source)
            alternatives = []
            for home in definitions:
                need = set(home.required) - set(hit.flags)
                need.update("one of " + " / ".join(group) for group in home.groups
                            if not set(hit.flags).intersection(group))
                if path in {"claim explain", "claim why"} and (
                    "--id" in hit.flags or hit.positional
                ):
                    need.discard("--ref")  # P2 explicitly documents these argument aliases.
                if home.positional > hit.positional:
                    need.add(f"{home.positional - hit.positional} positional argument(s)")
                alternatives.append(tuple(sorted(need)))
            best = min(alternatives, key=lambda need: (len(need), need))
            if best:
                missing[best].append(hit.source)
        if unknown:
            flags = ", ".join(sorted(unknown))
            uses = {s for locations in unknown.values() for s in locations}
            file = ", ".join(sorted({s.file for s in uses}))
            add(findings, "flags absent from home", f"{path} ({flags})", uses,
                [h.source for h in definitions],
                f"Fix {file} to use an admitted form, or declare and test the alternative in the owning section.")
        for need, uses in sorted(missing.items()):
            file = ", ".join(sorted({s.file for s in uses}))
            add(findings, "missing documented arguments", f"{path} ({', '.join(need)})", uses,
                [h.source for h in definitions],
                f"Supply the documented inputs in {file} or explicitly document the authorized defaults in the home.")
    for path, definitions in sorted(homes.items()):
        locations = defaultdict(list)
        for home in definitions:
            locations[home.source.file, home.source.section].append(home)
        scopes = list(locations.values())
        for i, first in enumerate(scopes):
            left = {flag for h in first for flag in h.flags} - {"--json"}
            left_worlds = {world for h in first for world in h.audience}
            for second in scopes[i + 1:]:
                right = {flag for h in second for flag in h.flags} - {"--json"}
                right_worlds = {world for h in second for world in h.audience}
                different_flags = left != right
                different_worlds = bool(left_worlds and right_worlds and left_worlds != right_worlds)
                if different_flags or different_worlds:
                    subject = path + (" (flags and audiences)" if different_flags and different_worlds
                                      else " (flags)" if different_flags else " (audiences)")
                    add(findings, "divergent homes", subject, [h.source for h in second], [h.source for h in first],
                        f"Choose one owning entry for {path}. Align {first[0].source.file} and {second[0].source.file} "
                        "or mark a deliberate alternate form/context.")
        # The central help table must declare the default of a command group used as an executable remedy.
        if any(p.startswith(path + " ") for p in homes) and not any(
            h.source.file == registry.file and h.source.section.startswith("34.") for h in definitions
        ):
            repairs = [h.source for h in grouped.get(path, []) if h.kind == "remedy" and not h.flags]
            if repairs:
                add(findings, "bare command group default absent", path, repairs,
                    [registry, *(h.source for h in definitions)],
                    f"Declare the bare {path} handler in P5.md §34 or use a documented child in the refusal rows.")
    return findings, homes


def ref_findings(refs, catalogue, generated, exit_contract):
    findings = []
    by_code = defaultdict(list)
    for record in refs:
        by_code[record.code].append(record)
    for code, records in sorted(by_code.items()):
        originals = [u for u in records if u.kind == "register"]
        mirrors = [u for u in records if u.kind == "projection"]
        uses = [u for u in records if u.kind in {"refusal row", "citation"}]
        if not originals:
            files = ", ".join(sorted({u.source.file for u in uses + mirrors}))
            add(findings, "undefined refusal", code, [u.source for u in uses + mirrors],
                [catalogue, generated],
                f"Correct {files} to use the owning code, or define it once in the proper PART-REGISTERS block.",
                "structural")
            continue
        projected_owners = {u.owner for u in mirrors if u.owner}
        canonical = next((u for u in originals if u.owner in projected_owners), originals[0])
        canonical_rows = [u for u in uses if u.kind == "refusal row" and u.source.file == canonical.owner
                          and u.source.section.startswith(canonical.section.lstrip("§") + " ")]
        definition = [canonical.source, *(u.source for u in canonical_rows)]
        if len(originals) > 1:
            other = [u.source for u in originals if u != canonical]
            files = ", ".join(sorted({source.file for source in other}))
            add(findings, "duplicate refusal definition", code, other, definition,
                f"Keep the definition in {canonical.owner} and make {files} cite it.", "structural")
        if len(canonical_rows) > 1:
            add(findings, "duplicate home refusal row", code, [u.source for u in canonical_rows[1:]],
                definition[:2], f"Keep one home row in {canonical.owner}.", "structural")
        if not canonical_rows:
            add(findings, "missing home refusal row", code, [canonical.source],
                mirrors and [mirrors[0].source] or [catalogue],
                f"Make {canonical.owner} {canonical.section} contain the trigger and exact exit, "
                "or correct the registered section reference.")
        if not mirrors:
            add(findings, "unprojected refusal", code, [canonical.source], [generated, catalogue],
                f"Regenerate GEN_registers.md and Appendix I from {canonical.owner}.")
        projections = defaultdict(list)
        for mirror in mirrors:
            projections[mirror.source.file].append(mirror)
            if mirror.section != canonical.section or (mirror.owner and mirror.owner != canonical.owner):
                add(findings, "refusal projection drift", code, [mirror.source], definition,
                    f"Regenerate the projection from {canonical.owner} {canonical.section}.")
            elif mirror.meaning != canonical.meaning.replace("|", "/"):
                add(findings, "refusal meaning projection drift", code, [mirror.source], definition,
                    f"Regenerate the catalogue text from {canonical.owner} and keep trigger wording in one source.")
        for file, copies in projections.items():
            if len(copies) > 1:
                add(findings, "duplicate refusal projection", f"{code} in {file}", [u.source for u in copies],
                    definition, f"Deduplicate projection rows for {code} using {canonical.owner}.")
        mismatches = [u for u in records if u.exit is not None and u.exit != canonical.exit]
        if mismatches:
            file = ", ".join(sorted({u.source.file for u in mismatches}))
            add(findings, "refusal exit mismatch", f"{code} (registered exit {canonical.exit})",
                [u.source for u in mismatches], definition,
                f"Align the exit in {file} with the owning refusal in {canonical.owner}.", "structural")
        if canonical.exit is None:
            add(findings, "missing refusal exit", code, [canonical.source], [exit_contract],
                f"Give the refusal an explicit local exit in {canonical.owner}.")
        names = defaultdict(list)
        for u in uses:
            if u.meaning.startswith("["):
                names[u.meaning.split("]", 1)[0]].append(u.source)
        if len(names) > 1:
            add(findings, "refusal kind mismatch", code, [s for group in names.values() for s in group], definition,
                f"Use the single symbolic refusal kind from {canonical.owner} in all projections.")
        # Exit 9 is for uncertainty after possible commit, not known downstream work awaiting settlement.
        if canonical.exit == 9:
            settlement = [u.source for u in uses if u.meaning and re.search(
                r"\b(?:unsettled effect|awaiting settlement|settlement pending)\b", u.meaning, re.I
            )]
            if settlement:
                files = ", ".join(sorted({s.file for s in settlement}))
                add(findings, "refusal meaning drift", code, settlement, definition,
                    f"Narrow {files} to a possibly committed action whose disposition is unverified. "
                    "Keep an independently known unsettled transaction in its normal settlement state.")
    return findings


def find_anchor(doc, phrase):
    return next((source for source in doc.sources if phrase in source.text), doc.sources[0])


def audit(parts):
    docs = [Document(path) for path in sorted(parts.glob("P*.md"))]
    by_name = {doc.name: doc for doc in docs}
    generated = Document(parts / "GEN_registers.md")
    p5 = by_name["P5.md"]
    pi = by_name["PI_lead.md"]
    registry = find_anchor(p5, "### 34.7 Verbs")
    catalogue = find_anchor(pi, "GEN:REFUSALS")
    exit_contract = find_anchor(p5, "Exit 0 means success")
    commands = extract_commands(docs)
    refs = extract_refusals(docs, generated)
    exits = extract_exits([*docs, generated], refs)
    findings, homes = command_findings(commands, registry, docs)
    findings.extend(ref_findings(refs, catalogue, find_anchor(generated, "### Refusal codes"), exit_contract))
    invalid = defaultdict(list)
    for source, code, forbidden in exits:
        if code not in {0, *range(2, 10)} and not forbidden:
            invalid[code].append(source)
    for code, sources in sorted(invalid.items()):
        files = ", ".join(sorted({source.file for source in sources}))
        add(findings, "invalid local exit", str(code), sources, [exit_contract],
            f"Map the emitted exit in {files} into §12's 0 and 2–9 table.", "structural")
    inputs = {doc.name: doc.digest for doc in [*docs, generated]}
    ordered = sorted(set(findings), key=lambda f: (f.category, f.subject, f.uses, f.contract))
    return docs, commands, refs, exits, homes, ordered, inputs


def markdown(docs, commands, refs, exits, homes, findings, input_digest):
    print("# Round 2 surface seam audit by cod_1\n")
    print("Scope is every `planning/plan_parts/P*.md`, plus `GEN_registers.md` as a refusal projection.")
    print("P5 §34 and the owning verb sections are the documented argv contracts. An omitted unbracketed")
    print("selector or explicit mode is a documentation finding, pending an executable schema or a documented")
    print("default. Bracketed options, policy aliases and namespace mentions are handled separately. P5 §34.3")
    print("specifies a future machine-readable registry. This run checks the written contract and cannot establish")
    print("parser behavior or undocumented defaults.")
    print("Appendix I is generated at assembly. Its marker and the generated refusal projection do not")
    print("constitute separate owners. Automated meaning checks compare projected definitions, explicit kind names")
    print("and the exit-9 distinction between uncertain commit and known settlement. Free-form text still needs review.\n")
    print(f"Scanned {len(docs)} parts, {len(commands)} CLI entries including home forms and references, "
          f"{len(homes)} documented command paths, {len(refs)} refusal entries and {len(exits)} exit mentions.")
    definitions = sum(ref.kind == "register" for ref in refs)
    projections = sum(ref.kind == "projection" for ref in refs)
    excluded_exit_examples = sum(exit_code == 1 and forbidden for _, exit_code, forbidden in exits)
    print(f"Checked {definitions} refusal owner rows against {projections} projection rows and their citations.")
    print(f"Excluded {excluded_exit_examples} explicit prohibitions or rejection fixtures for exit 1.")
    print(f"The input snapshot fingerprint is `{input_digest}`. Source locations are relative to "
          "`planning/plan_parts/`.\n")
    counts = defaultdict(int)
    for finding in findings:
        counts[finding.category] += 1
    print("## Results\n")
    print("| Check | Findings |")
    print("|---|---:|")
    for label in (
        "undefined command", "bare command group default absent",
        "divergent homes", "flags absent from home", "missing documented arguments", "undefined refusal",
        "duplicate refusal definition", "duplicate home refusal row", "refusal exit mismatch",
        "refusal kind mismatch", "refusal meaning drift", "invalid local exit",
    ):
        print(f"| {label} | {counts.pop(label, 0)} |")
    for label, count in sorted(counts.items()):
        print(f"| {label} | {count} |")
    print()
    print("## Findings\n")
    print("| Finding | Category | Severity | Contract or comparison | Proposed change |")
    print("|---|---|---|---|---|")
    for n, finding in enumerate(findings, 1):
        print(f"| surface-{n:02} | {finding.category} | {finding.severity} | "
              f"`{finding.subject}` | {finding.fix} |")
    print("\n## Line evidence\n")
    for n, finding in enumerate(findings, 1):
        print(f"### surface-{n:02} — {finding.subject}\n")
        for label, sides in (("Use", finding.uses), ("Contract", finding.contract)):
            for source in sides:
                line = source.text.replace("`", "'")
                print(f"- {label} `{source}` · `{line}`")
        print()
    print("## Rerun\n")
    print("`python3 -I planning/tools/audit_surface.py` returns exit 3 on findings. "
          "Use `--format json` for the extracted entries and `--format markdown` to regenerate this report.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    default = Path(__file__).resolve().parents[1] / "plan_parts"
    parser.add_argument("--parts", type=Path, default=default, help="directory with plan parts and GEN_registers.md")
    parser.add_argument("--format", choices=("text", "json", "markdown"), default="text")
    args = parser.parse_args()
    try:
        docs, commands, refs, exits, homes, findings, inputs = audit(args.parts)
    except (OSError, KeyError) as e:
        parser.error(str(e))
    if args.format == "json":
        print(json.dumps({
            "parts": [doc.name for doc in docs],
            "input_sha256": inputs,
            "commands": [asdict(c) for c in commands],
            "refusals": [asdict(r) for r in refs],
            "exits": [{"source": asdict(s), "exit": n, "forbidden_example": f} for s, n, f in exits],
            "findings": [asdict(f) for f in findings],
        }, indent=2, ensure_ascii=False))
    elif args.format == "markdown":
        input_digest = sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()
        markdown(docs, commands, refs, exits, homes, findings, input_digest)
    else:
        for f in findings:
            uses = ", ".join(map(str, f.uses))
            definitions = ", ".join(map(str, f.contract))
            print(f"{f.category}: {f.subject} | use {uses} | contract {definitions}")
        structural = sum(f.severity == "structural" for f in findings)
        major = sum(f.severity == "major" for f in findings)
        print(f"parts={len(docs)} commands={len(commands)} refusal_entries={len(refs)} "
              f"exit_mentions={len(exits)} findings={len(findings)} structural={structural} major={major}")
    return 3 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
