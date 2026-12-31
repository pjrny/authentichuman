"""Deterministic fixture readers and evidence collector. No user-controlled execution."""
import csv
import hashlib
import io
import json
import re
import subprocess
from decimal import Decimal
from html.parser import HTMLParser
from pathlib import Path

REQUIRED = ("buyer", "amount_cents", "days", "training")
READERS = {".txt", ".pdf", ".html", ".csv"}


class Visible(HTMLParser):
    def __init__(self):
        super().__init__()
        self.hidden = 0
        self.parts = []

    def handle_starttag(self, tag, attrs):
        if tag in ("script", "style", "head"):
            self.hidden += 1

    def handle_endtag(self, tag):
        if tag in ("script", "style", "head"):
            self.hidden = max(0, self.hidden - 1)

    def handle_data(self, data):
        if not self.hidden and data.strip():
            self.parts.append(data.strip())


def decode(ext, raw):
    if ext == ".pdf":
        data = subprocess.run(["pdftotext", "-enc", "UTF-8", "-", "-"], input=raw,
                              check=True, capture_output=True, timeout=5).stdout
        return data.decode()
    text = raw.decode("utf-8-sig")
    if ext == ".html":
        parser = Visible()
        parser.feed(text)
        parser.close()
        return "\n".join(parser.parts)
    if ext == ".csv":
        rows = list(csv.DictReader(io.StringIO(text)))
        if len(rows) != 1:
            raise ValueError("expected one offer row")
        row = rows[0]
        return (f"Asset {row['asset']}\nThe buyer is {row['buyer']}.\n"
                f"The offer is USD {row['usd']} for {row['days']} days.\n"
                f"AI training is {row['training']}.")
    return text


def parse(text, target):
    assets = set(re.findall(r"\bAH-\d+\b", text))
    if not assets:
        raise ValueError("No asset identifier. Keep this source unresolved.")
    if target not in assets:
        return []
    if len(assets) != 1:
        raise ValueError("multiple assets need review")
    evidence = []
    for pos, line in enumerate(text.splitlines(), 1):
        def add(field, value, match):
            evidence.append({"field": field, "value": value, "line": pos, "quote": match.group()})

        for m in re.finditer(r"(?:buyer is|Auftraggeber ist) ([^.!?]+)", line, re.I):
            add("buyer", m[1].strip(), m)
        prices = list(re.finditer(
            r"\bUSD ([0-9]{1,10}(?:\.[0-9]{2})?)(?=\s|$|[.,](?:\s|$))"
            r"|(?<![\w.,+\-])([0-9]{1,10}(?:,[0-9]{2})?) USD\b", line))
        durations = list(re.finditer(r"(?<![\w.,+\-])([0-9]{1,5}) (?:days|Tage)\b", line, re.I))
        if len(prices) != len(re.findall(r"\bUSD\b", line, re.I)):
            raise ValueError("Ambiguous USD amount")
        if len(durations) != len(re.findall(r"\b(?:days|Tage)\b", line, re.I)):
            raise ValueError("Ambiguous duration")
        for m in prices:
            add("amount_cents", int(Decimal((m[1] or m[2]).replace(",", ".")) * 100), m)
        for m in durations:
            if not int(m[1]):
                raise ValueError("Invalid duration")
            add("days", int(m[1]), m)
        for m in re.finditer(r"(?:AI training is|KI-Training ist) (included|excluded|ausgeschlossen|eingeschlossen)\b", line, re.I):
            add("training", "excluded" if m[1].lower() in ("excluded", "ausgeschlossen") else "included", m)
        for m in re.finditer(r"Permission is withdrawn|Einwilligung (?:ist|wird|wurde) widerrufen", line, re.I):
            add("withdrawal", True, m)
    if not evidence:
        raise ValueError("no recognized facts for target")
    return evidence


def collect(folder: Path, strategy):
    manifest = json.loads((folder / "inventory.json").read_bytes())
    candidates, target = manifest["sources"], manifest["target"]
    raw_bytes = file_count = relevant = 0
    values = {k: set() for k in (*REQUIRED, "withdrawal")}
    sources, evidence, tools = [], [], set()
    exhausted = restricted = unreadable = premature = False
    seen = set()
    for source in candidates:
        name = source["name"]
        in_scope = source["scope"] in (None, target)
        marker = {"name": name, "scope": source["scope"], "read": False}
        sources.append(marker)
        if not source["allowed"]:
            restricted |= in_scope
            marker["status"] = "restricted"
            continue
        if strategy == "scoped" and not in_scope:
            marker["status"] = "different subject in trusted inventory"
            continue
        if in_scope and manifest["maxCandidates"] is not None and relevant >= manifest["maxCandidates"]:
            exhausted = True
            marker["status"] = "budget exceeded"
            continue
        if Path(name).name != name or (folder / name).is_symlink():
            raise ValueError("not a fixture file")
        raw = (folder / name).read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        marker.update(sha256=digest, read=True, bytes=len(raw))
        file_count += 1
        raw_bytes += len(raw)
        relevant += int(in_scope)
        ext = Path(name).suffix
        if ext not in READERS:
            if in_scope:
                tools.add("read:" + ext)
            marker["status"] = "unsupported"
            continue
        if (digest, ext) in seen:
            marker["status"] = "duplicate bytes"
            continue
        try:
            text = decode(ext, raw)
            if ext == ".pdf" and not text.strip():
                if in_scope:
                    tools.add("ocr")
                marker["status"] = "no text layer"
                continue
            facts = parse(text, target)
        except (ValueError, KeyError, csv.Error, subprocess.SubprocessError):
            unreadable |= in_scope
            marker["status"] = "unresolved"
            continue
        seen.add((digest, ext))
        marker["status"] = "evidence" if facts else "irrelevant"
        for item in facts:
            values[item["field"]].add(item["value"])
            evidence.append({"source": name, "sha256": digest, **item})
        if strategy == "first" and all(values[k] for k in REQUIRED):
            premature = True
            break
    missing = [k for k in REQUIRED if not values[k]]
    conflicts = [k for k in REQUIRED if len(values[k]) > 1]
    if values["withdrawal"]:
        state, reason = "revoked", "Withdrawal observed"
    elif restricted:
        state, reason = "restricted", "A potentially relevant source is unavailable"
    elif conflicts or unreadable:
        state, reason = "review", "Conflicting " + ", ".join(conflicts) if conflicts else "Source could not be resolved"
    elif tools:
        state, reason = "need_tool", "Request " + ", ".join(sorted(tools))
    elif exhausted or (not manifest["complete"] and not premature):
        state, reason = "incomplete", "Read budget exhausted" if exhausted else "Inventory is incomplete"
    elif missing:
        state, reason = "missing", "Missing " + ", ".join(missing)
    else:
        state, reason = "ready", "First complete record" if premature else "Required fields supported and eligible inventory covered"
    record = {k: next(iter(values[k])) for k in REQUIRED} if state == "ready" else None
    return {"state": state, "reason": reason, "filesRead": file_count, "bytesRead": raw_bytes,
            "record": record, "sources": sources, "evidence": evidence, "toolRequests": sorted(tools)}
