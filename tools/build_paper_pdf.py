#!/usr/bin/env python3
"""Render the canonical "Your Face Is a Bearer Bond" draft (markdown) as a
print-ready HTML document: a title page followed by the full draft.

Used by tools/build-paper-pdf.sh to produce
services/likeness-agent/bearer-bond/paper.pdf. The draft itself is the
canonical paper (goal workspace, research-paper-draft.md) and is never
modified by this script — it is only read.

The converter intentionally supports only the subset the draft uses:
# / ## / ### headings, paragraphs, **bold**, *italic*, \\* \\~ \\_ escapes,
bare URLs (linkified), --- rules, one pipe table style, and the numbered
reference list (each "N. ..." line becomes one hanging-indent paragraph).
"""

import argparse
import html
import re
import sys

TITLE = "Your Face Is a Bearer Bond"
SUBTITLE = "Verified Origin in the Age of Free Copies"

CSS = """
@page { size: letter; margin: 2cm; }
* { box-sizing: border-box; }
body {
  font-family: Merriweather, Georgia, 'DejaVu Serif', serif;
  font-size: 10pt; line-height: 1.45; color: #1a1a1a; margin: 0;
}
.title-page { text-align: center; padding-top: 26vh; page-break-after: always; }
.title-page .brand {
  font-family: Inter, 'DejaVu Sans', sans-serif; font-weight: 700;
  letter-spacing: .32em; font-size: 10pt; color: #92400e; margin-bottom: 26pt;
}
.title-page h1 { font-size: 30pt; line-height: 1.2; margin: 0 0 14pt; }
.title-page .subtitle { font-size: 14pt; font-style: italic; color: #444; margin: 0 0 40pt; }
.title-page .version {
  font-family: Inter, 'DejaVu Sans', sans-serif; font-size: 11pt; color: #333;
}
h1 { font-size: 19pt; line-height: 1.25; margin: 0 0 10pt; }
h2 {
  font-size: 14.5pt; line-height: 1.3; margin: 0 0 10pt;
  page-break-before: always; page-break-after: avoid;
}
h2:first-of-type { page-break-before: auto; }
h3 { font-size: 11.5pt; margin: 16pt 0 6pt; page-break-after: avoid; }
p { margin: 0 0 9pt; }
hr { border: none; border-top: 0.5pt solid #bbb; margin: 16pt 0; }
a { color: #1a1a1a; text-decoration: none; }
p.ref {
  font-size: 8.5pt; line-height: 1.4; margin: 0 0 3pt;
  padding-left: 2.4em; text-indent: -2.4em;
}
p.ref a { word-break: break-all; }
table { border-collapse: collapse; width: 100%; font-size: 8pt; line-height: 1.35; margin: 10pt 0; }
th, td { border: 0.5pt solid #999; padding: 4pt 5pt; vertical-align: top; text-align: left; }
th { background: #f0ead9; }
thead { display: table-header-group; }
"""


def inline(text: str) -> str:
    # Protect backslash escapes used by the draft (\* \~ \_).
    text = text.replace("\\*", "\x00S").replace("\\~", "\x00T").replace("\\_", "\x00U")
    text = html.escape(text, quote=False)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"\*([^*]+)\*", r"<em>\1</em>", text)

    def link(m: "re.Match[str]") -> str:
        url = m.group(0)
        trail = ""
        while url and url[-1] in ".,;:":
            trail = url[-1] + trail
            url = url[:-1]
        if url.endswith(")") and "(" not in url:
            trail = ")" + trail
            url = url[:-1]
        return f'<a href="{url}">{url}</a>{trail}'

    text = re.sub(r"https?://[^\s<]+", link, text)
    return text.replace("\x00S", "*").replace("\x00T", "~").replace("\x00U", "_")


REF_RE = re.compile(r"^\d+[a-z]?\. ")


def render(md: str) -> str:
    lines = md.split("\n")
    out: list[str] = []
    para: list[str] = []

    def flush_para() -> None:
        if para:
            out.append(f"<p>{inline(' '.join(para))}</p>")
            para.clear()

    i = 0
    while i < len(lines):
        line = lines[i]
        t = line.strip()
        if not t:
            flush_para()
            i += 1
            continue
        if t.startswith("|"):
            flush_para()
            rows: list[str] = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                rows.append(lines[i].strip())
                i += 1
            cells = [
                [c.strip() for c in r.strip().strip("|").split("|")] for r in rows
            ]
            body_rows = cells[1:]
            if body_rows and all(set(c) <= set("-: ") for c in body_rows[0]):
                body_rows = body_rows[1:]
            tbl = ["<table><thead><tr>"]
            tbl += [f"<th>{inline(c)}</th>" for c in cells[0]]
            tbl.append("</tr></thead><tbody>")
            for r in body_rows:
                tbl.append("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r) + "</tr>")
            tbl.append("</tbody></table>")
            out.append("".join(tbl))
            continue
        if t == "---":
            flush_para()
            out.append("<hr>")
            i += 1
            continue
        if t.startswith("### "):
            flush_para()
            out.append(f"<h3>{inline(t[4:])}</h3>")
            i += 1
            continue
        if t.startswith("## "):
            flush_para()
            out.append(f"<h2>{inline(t[3:])}</h2>")
            i += 1
            continue
        if t.startswith("# "):
            flush_para()
            out.append(f"<h1>{inline(t[2:])}</h1>")
            i += 1
            continue
        if REF_RE.match(t):
            flush_para()
            out.append(f'<p class="ref">{inline(t)}</p>')
            i += 1
            continue
        para.append(t)
        i += 1
    flush_para()
    return "\n".join(out)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("draft", help="path to research-paper-draft.md")
    ap.add_argument("--version", default="5", help="paper version (default: 5)")
    ap.add_argument(
        "--version-date",
        default="8 December 2026",
        help="version date line (default: 8 December 2026)",
    )
    args = ap.parse_args()

    with open(args.draft, encoding="utf-8") as fh:
        md = fh.read()

    doc = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<title>{TITLE} — {SUBTITLE}</title>
<style>{CSS}</style></head><body>
<div class="title-page">
<div class="brand">AUTHENTIC HUMAN &middot; RESEARCH</div>
<h1>{TITLE}</h1>
<p class="subtitle">{SUBTITLE}</p>
<p class="version">Version {args.version} &mdash; {args.version_date}</p>
</div>
<main>
{render(md)}
</main>
</body></html>
"""
    sys.stdout.write(doc)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
