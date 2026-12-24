"""Makes the invented files of gate-data-03-readers from the `made` tables of its cases.toml.

    python3 -I tests/e2e/lib/reader_files.py CASES_TOML FOLDER

FOLDER must not exist. It gets each file, readable for every OS user of a run, and inputs.json with their SHA-256.
Text of MSHA, workbooks of Excel 2007 and Excel 97, PDFs and JSON are written from the rows with nothing but the
standard library, so no program that a case tests has touched them.
"""

import hashlib
import io
import json
import struct
import sys
import tomllib
import zipfile
from pathlib import Path

MAIN = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml"
END, FREE = 0xFFFFFFFE, 0xFFFFFFFF


def lines(rows):
    """Lines as MSHA writes them."""
    return "".join(f"{row}\r\n" for row in rows).encode("latin-1")


def archive(parts):
    """A zip file whose bytes depend only on its parts and on the version of zlib."""
    data = io.BytesIO()
    with zipfile.ZipFile(data, "w") as file:
        for path, content in parts.items():
            file.writestr(zipfile.ZipInfo(path), content, zipfile.ZIP_DEFLATED)
    return data.getvalue()


def cell(at, value):
    match value:
        case {"sum": [first, last], "printed": printed}:
            return f'<c r="{at}"><f>SUM(C{first}:C{last})</f><v>{printed}</v></c>'
        case int():
            return f'<c r="{at}"><v>{value}</v></c>'
    return f'<c r="{at}" t="inlineStr"><is><t>{value}</t></is></c>'


def workbook(rows):
    """One sheet, `2025`, from the rows by their number. An empty text leaves its cell out."""
    body = "".join(
        f'<row r="{number}">'
        + "".join(cell(f"{'ABCD'[at]}{number}", value) for at, value in enumerate(row) if value != "")
        + "</row>"
        for number, row in sorted(rows.items())
    )
    return archive({
        "[Content_Types].xml": f'<Types xmlns="{PACKAGE}/content-types"><Default Extension="rels" '
        'ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        f'<Override PartName="/xl/workbook.xml" ContentType="{TYPE}.sheet.main+xml"/>'
        f'<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{TYPE}.worksheet+xml"/></Types>',
        "_rels/.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="book" '
        f'Type="{OFFICE}/officeDocument" Target="xl/workbook.xml"/></Relationships>',
        "xl/workbook.xml": f'<workbook xmlns="{MAIN}" xmlns:r="{OFFICE}"><sheets>'
        '<sheet name="2025" sheetId="1" r:id="sheet"/></sheets></workbook>',
        "xl/_rels/workbook.xml.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="sheet" '
        f'Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
        "xl/worksheets/sheet1.xml": f'<worksheet xmlns="{MAIN}"><sheetData>{body}</sheetData></worksheet>',
    })


def record(kind, data=b""):
    return struct.pack("<HH", kind, len(data)) + data


def begin(kind):
    return record(0x0809, struct.pack("<4H2I", 0x0600, kind, 0x0DBB, 0x07CC, 0x41, 6))


def entry(name, kind, child, start, size):
    text = name.encode("utf-16-le")
    return struct.pack("<64sHBB3I36xIQ", text, len(text) + 2, kind, 1, FREE, FREE, child, start, size)


def excel97(name, rows):
    """One worksheet as Excel 97 stored it: a stream of records inside a compound file."""
    cells = b""
    for at, row in enumerate(rows):
        for column, value in enumerate(row):
            place = struct.pack("<3H", at, column, 1)
            if isinstance(value, int):
                cells += record(0x0203, place + struct.pack("<d", value))
            else:
                cells += record(0x0204, place + struct.pack("<HB", len(value), 0) + value.encode("latin-1"))
    book = begin(5) + record(0x00E0, struct.pack("<4xH14x", 0xFFF5)) + record(0x00E0, bytes(20))
    # The sheet's own record says where the sheet starts: after that record and the end mark.
    book += record(0x0085, struct.pack("<I4B", len(book) + 12 + len(name) + 4, 0, 0, len(name), 0) + name.encode())
    stream = (book + record(0x000A) + begin(0x10) + cells + record(0x000A)).ljust(4096, b"\0")
    assert len(stream) == 4096
    head = struct.pack("<8s16x5H6x9I", bytes.fromhex("d0cf11e0a1b11ae1"), 0x3E, 3, 0xFFFE, 9, 6, 0, 1, 1, 0, 4096,
                       END, 0, END, 0) + struct.pack("<109I", 0, *[FREE] * 108)
    # Sector 0 is the allocation table, 1 the directory and 2 to 9 the stream.
    table = struct.pack("<128I", 0xFFFFFFFD, END, *range(3, 10), END, *[FREE] * 118)
    folder = entry("Root Entry", 5, 1, END, 0) + entry("Workbook", 2, FREE, 2, len(stream))
    return head + table + folder.ljust(512, b"\0") + stream


def pdf(pages):
    """A PDF whose pages hold (left, top, text) in ten-point type. Every letter is five points wide."""
    widths = " ".join(["500"] * 95)
    kids = " ".join(f"{4 + 2 * index} 0 R" for index in range(len(pages)))
    objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        f"<< /Type /Pages /Kids [{kids}] /Count {len(pages)} >>",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding "
        f"/FirstChar 32 /LastChar 126 /Widths [{widths}] >>",
    ]
    for index, words in enumerate(pages):
        shown = "".join(
            "BT /F1 10 Tf 1 0 0 1 %d %d Tm (%s) Tj ET\n"
            % (left, 792 - top, text.replace("(", r"\(").replace(")", r"\)"))
            for left, top, text in words
        )
        objects.append(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> "
            f"/Contents {5 + 2 * index} 0 R >>"
        )
        objects.append(f"<< /Length {len(shown)} >>\nstream\n{shown}endstream")
    body, offsets = "%PDF-1.4\n", []
    for number, content in enumerate(objects, 1):
        offsets.append(len(body))
        body += f"{number} 0 obj\n{content}\nendobj\n"
    table = "".join(f"{offset:010d} 00000 n \n" for offset in offsets)
    size = len(objects) + 1
    body += f"xref\n0 {size}\n0000000000 65535 f \n{table}trailer\n<< /Size {size} /Root 1 0 R >>\n"
    return (body + f"startxref\n{body.index('xref')}\n%%EOF\n").encode("ascii")


def tonnage(rows, heading):
    words = [(40, 60, heading), (40, 80, "Mineral First Second Third Total")]
    for index, row in enumerate(rows):
        words += [(at, 100 + 12 * index, text) for at, text in zip((40, 200, 260, 320, 380), row)]
    return words + [(40, 100 + 12 * len(rows), "* All figures are invented.")]


def catalog(number, rows):
    """A page of ratings. Each name stands on two lines, and its codes between them."""
    words = [(40, 60, f"Table {number}. Invented ratings"), (40, 80, "Pit Producer Material Rating")]
    for index, (name, *cells) in enumerate(rows):
        top = 110 + 30 * index
        words += [(40, top - 6, name), (40, top + 6, "Pit")]
        words += [(at, top, text) for at, text in zip((200, 260, 320), cells)]
    return words + [(40, 300, "* means that somebody else measured it")]


def printed_table(values, withheld):
    """What a publisher prints: every total, and the cells without the withheld ones."""
    hidden = set(map(tuple, withheld))
    return {
        "cells": [[None if (r, c) in hidden else value for c, value in enumerate(row)]
                  for r, row in enumerate(values)],
        "row_totals": list(map(sum, values)), "col_totals": [sum(column) for column in zip(*values)], "released": [],
    }


def one_case(made, given):
    """The ending and the bytes of a case's file."""
    match made:
        case {"rows": list(rows)}:
            return "txt", lines([given["mine_header"], *rows])
        case {"text": text}:
            return "txt", text.encode()
        case {"rows": dict(rows)}:
            return "xlsx", workbook({int(number): row for number, row in (given["counties"] | rows).items()})
        case {"page": rows}:
            return "pdf", pdf([tonnage(rows, made.get("heading", "Invented tonnage by quarter"))])
        case {"catalog": pages}:
            return "pdf", pdf([catalog(number, rows) for number, rows in enumerate(pages, 1)])
        case {"values": values, "withheld": withheld}:
            return "json", json.dumps(printed_table(values, withheld)).encode()
        case {"json": text}:
            return "json", text.encode()
        case {"width": width}:
            empty = {"cells": [[None] * width], "row_totals": [None], "col_totals": [None] * width, "released": []}
            return "json", json.dumps(empty).encode()
    raise SystemExit(f"reader_files: nothing makes {sorted(made)}")


def files(cases):
    made = cases["made"]
    pages, selections = made["pages"], made["selections"]
    for name, selection in selections.items():
        if "like" in selection:
            other = {key: value for key, value in selections[selection["like"]].items() if key != "totals"}
            selection = other | {key: value for key, value in selection.items() if key != "like"}
        yield f"{name}.json", json.dumps(selection).encode()
    yield "terms", pages["terms"].encode()
    yield "msha.mines", archive({"Mines.txt": lines(pages["msha.mines"])})
    yield "pa.dep_im", workbook(dict(enumerate(pages["pa.dep_im"], 1)))
    yield "va.dmm", excel97("2025", pages["va.dmm"])
    for case in cases["cases"]:
        if "made" in case:
            ending, content = one_case(case["made"], made)
            yield f"{case['name']}.{ending}", content


def main(source, folder):
    folder = Path(folder)
    folder.mkdir(mode=0o755)
    folder.chmod(0o755)
    digests = {}
    for name, content in files(tomllib.loads(Path(source).read_text())):
        assert name not in digests, name
        digests[name] = hashlib.sha256(content).hexdigest()
        (folder / name).write_bytes(content)
        (folder / name).chmod(0o644)
    inputs = folder / "inputs.json"
    inputs.write_text(json.dumps(digests, indent=1) + "\n")
    inputs.chmod(0o644)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
