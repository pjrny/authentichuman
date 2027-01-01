"""AH/1 ingestion benchmark. Only consumes its own generated fixtures."""
from collections import Counter
from decimal import Decimal
from email import policy
from email.parser import BytesParser
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import re
from statistics import median
import sys
from tempfile import TemporaryDirectory
from time import perf_counter
from xml.etree.ElementTree import ParseError

from openpyxl import load_workbook
try:
    from defusedxml import ElementTree as xml
except ImportError:  # Only local synthetic XML, no externally supplied documents.
    from xml.etree import ElementTree as xml
try:
    from pypdf import PdfReader

    def pdf_text(data):
        return "\n".join(p.extract_text() for p in PdfReader(BytesIO(data)).pages)
except ImportError:
    import subprocess

    def pdf_text(data):
        return subprocess.run(["pdftotext", "-", "-"], input=data, capture_output=True,
                              check=True, timeout=5).stdout.decode()

from fixtures import mail, make

SITES = ("ikt", "connectors")
FIELDS = ("title", "priceCents", "minQty")
WP = "{http://wordpress.org/export/1.2/}"
ROUNDS = 5


def unpack(ext, data):
    """Return tuples of locator, SKU, proposed fields and blocking reason."""
    if ext == "xml":
        for i, post in enumerate(xml.fromstring(data).findall("./channel/item"), 1):
            if post.findtext(WP + "post_type") != "product":
                continue
            meta = {m.findtext(WP + "meta_key"): m.findtext(WP + "meta_value")
                    for m in post.findall(WP + "postmeta")}
            allowed = post.findtext(WP + "status") == "publish"
            yield (f"item/{i}", meta["_sku"], {"title": post.findtext("title")}
                   if allowed else {}, None if allowed else "unpublished")
    elif ext == "xlsx":
        book = load_workbook(BytesIO(data), read_only=True, data_only=False)
        try:
            rows = book["Retail"].values
            headers = [v.strip().lower() for v in next(rows)]
            if len(set(headers)) != len(headers):
                raise ValueError("duplicate column")
            for n, row in enumerate(rows, 2):
                obj = dict(zip(headers, row))
                yield f"Retail!{n}", obj["part no."], {
                    "priceCents": obj["usd"], "minQty": obj["moq"]}, None
        finally:
            book.close()
    elif ext in ("pdf", "eml"):
        if ext == "eml":
            msg = BytesParser(policy=policy.default).parsebytes(data)
            text = msg.get_body(preferencelist=("plain",)).get_content()
        else:
            text = pdf_text(data)
            if not text.strip():
                yield "document", None, {}, "needs-ocr"
                return
        pairs = re.findall(r"^(SKU|USD|Product|MOQ|Withdraw):[ \t]*(.+)$", text, re.M)
        info = dict(pairs)
        if len(info) != len(pairs):
            raise ValueError("ambiguous document")
        if ext == "eml":
            # Notices may hold publication. Email cannot supply public facts.
            yield "body", info["SKU"], {}, "revoked" if "Withdraw" in info else None
        else:
            mapping = {"Product": "title", "USD": "priceCents", "MOQ": "minQty"}
            yield "document", info["SKU"], {mapping[k]: v for k, v in pairs if k in mapping}, None
    else:
        yield "file", None, {}, "missing-reader"


def normalize(raw):
    values = {}
    for field, cell in raw.items():
        s = str(cell).strip()
        if not s or cell is None:
            return {}, "incomplete"
        if s.startswith("="):
            return {}, "formula"
        if field == "title":
            if not re.fullmatch(r"[A-Za-z0-9 &/-]{1,80}", s):
                return {}, "invalid-title"
            values[field] = s
        elif field == "priceCents" and re.fullmatch(r"\$?\d{1,8}(?:\.\d{1,2})?", s):
            values[field] = int(Decimal(s.lstrip("$")) * 100)
        elif field == "minQty" and re.fullmatch(r"[1-9]\d{0,5}", s):
            values[field] = int(s)
        else:
            return {}, "ambiguous-number"
    return values, None


def resolve(sku, evidence):
    problems = {row["hold"] for row in evidence if row["hold"]}
    if problems:
        return ("revoked" if "revoked" in problems else min(problems)), None
    columns = {k: {e["fields"][k] for e in evidence if k in e["fields"]} for k in FIELDS}
    if any(len(v) > 1 for v in columns.values()):
        return "conflict", None
    if not all(columns.values()):
        return "incomplete", None
    return "ready", dict(sku=sku, **{k: v.pop() for k, v in columns.items()})


def permitted(entry):
    permission = "notice" if entry["file"].endswith(".eml") else "public-source"
    return entry["site"] in SITES and entry["access"] == permission


def decode(root, entry, stats):
    file = root / entry["file"]
    data = file.read_bytes()
    stats["filesRead"] += 1
    stats["bytesRead"] += len(data)
    ext = file.suffix[1:]
    try:
        parts = list(unpack(ext, data))
        if not parts:
            raise ValueError("no records")
    except (ParseError, KeyError, ValueError):
        parts = [("file", None, {}, "corrupt")]
    origin = dict(file=file.name, sha256=sha256(data).hexdigest(), parser=ext,
                  site=entry["site"], scope=entry["sku"], access=entry["access"])
    return origin, parts


def request(root, inventory, site, sku, mode, stats, batch=None):
    evidence = []
    if site not in SITES:
        return ("unassigned", None), evidence
    for entry in inventory:
        if entry["site"] != site or not permitted(entry):
            continue
        relevant = entry["sku"] in (None, sku)
        if mode != "full" and not relevant:
            continue
        origin, parts = (batch[(site, entry["file"])] if batch is not None
                         else decode(root, entry, stats))
        if not relevant:
            continue
        for loc, found, raw, reason in parts:
            found = str(found or "").strip().upper()
            if not reason and not re.fullmatch(r"[A-Z]{2}-[0-9]{2}", found):
                reason = "invalid-sku"
            if entry["sku"] and found and found != sku:
                reason = "scope-mismatch"
            if not entry["sku"] and found and found != sku and reason != "invalid-sku":
                continue
            fields, reason = ({}, reason) if reason else normalize(raw)
            evidence.append(dict(origin, locator=loc, fields=fields, hold=reason))
        if mode == "first" and resolve(sku, evidence)[0] == "ready":
            break
    return resolve(sku, evidence), evidence


def trial(root, inventory, key, mode):
    stats = dict(filesRead=0, bytesRead=0, correct=0, falseReady=0, ready=0, cases=len(key))
    results = []
    start = perf_counter()
    # Rebuild for every batch. A name never authorizes cache reuse across revisions.
    batch = None
    if mode == "indexed":
        batch = {(e["site"], e["file"]): decode(root, e, stats)
                 for e in inventory if permitted(e)}
        if len(batch) != stats["filesRead"]:
            raise AssertionError("ambiguous source identity")
    for site, sku, status, product in key:
        decision, evidence = request(root, inventory, site, sku, mode, stats, batch)
        results.append((decision, evidence))
        stats["correct"] += decision == (status, product)
        stats["ready"] += decision[0] == "ready"
        stats["falseReady"] += decision[0] == "ready" and decision != (status, product)
    return stats, results, (perf_counter() - start) * 1000


def benchmark(root):
    inventory, key = make(root)
    modes = ["full", "scoped", "first", "indexed"]
    times = {m: [] for m in modes}
    summary, results = {}, {}
    for _ in range(ROUNDS):
        for mode in modes:
            stats, rows, ms = trial(root, inventory, key, mode)
            if mode in results and rows != results[mode]:
                raise AssertionError("unstable evidence")
            summary[mode], results[mode] = stats, rows
            times[mode].append(round(ms, 3))
        modes.append(modes.pop(0))
    for mode in modes:
        summary[mode].update(medianMs=median(times[mode]), samplesMs=times[mode])
    if (not results["full"] == results["scoped"] == results["indexed"]
            or summary["scoped"]["correct"] != len(key)
            or not summary["first"]["falseReady"]):
        raise AssertionError(summary)
    public = dict(schema="ah-products/1", sites={s: [] for s in SITES})
    cases, capabilities, support = [], Counter(), Counter()
    for i, (site, sku, expected, _) in enumerate(key):
        (status, product), evidence = results["indexed"][i]
        reverse, _ = request(root, reversed(inventory), site, sku, "scoped", Counter())
        if reverse != (status, product):
            raise AssertionError("arrival order changed release")
        if product:
            public["sites"][site].append(product)
        if evidence and resolve(sku, evidence * 2) != (status, product):
            raise AssertionError("replay changed release")
        # Counterfactual after decoding. Redundancy alone never permits deletion.
        influence = {}
        for name in sorted({e["file"] for e in evidence}):
            remaining = [e for e in evidence if e["file"] != name]
            without = resolve(sku, remaining)
            if without != (status, product):
                influence[name] = without[0]
        if status in ("missing-reader", "needs-ocr"):
            capabilities[status] += 1
        support.update({k for e in evidence for k in e["fields"]})
        cases.append(dict(site=site, sku=sku, expected=expected, status=status,
                          first=results["first"][i][0][0], evidence=evidence,
                          changedWithoutFile=influence))
    released = [item for batch in public["sites"].values() for item in batch]
    by_sku = Counter(item["sku"] for item in released)
    collisions = sum(n > 1 for n in by_sku.values())
    # A constrained hypothesis from known readers. No live schema is installed.
    proposal = dict(entity="product" if set(support) == set(FIELDS) else "unknown",
                    candidateKey=["site", "sku"], casesWithField=dict(support),
                    ambiguousUnscopedSkus=collisions, requiresApproval=True)
    if not collisions or "example.invalid" in json.dumps(public):
        raise AssertionError("tenant isolation fixture or privacy gate failed")
    return public, dict(synthetic=True, inventory=inventory, strategies=summary,
                        proposal=proposal, missingCapabilities=dict(capabilities), cases=cases)


def main(out):
    with TemporaryDirectory() as temp:
        public, private = benchmark(Path(temp))
        # Overwrite a fixture inside the temporary source directory. Reprocessing
        # a filename is mandatory when its bytes or access rules may change.
        updated = dict(schema=public["schema"], sites={s: [] for s in SITES})
        rows = private["cases"]
        scope = [(c["site"], c["sku"], c["expected"], None) for c in rows]
        inventory = private["inventory"]
        notice = next(e for e in inventory if e["sku"] == "DX-40" and e["access"] == "notice")
        (Path(temp) / notice["file"]).write_bytes(mail("SKU: DX-40\nWithdraw: yes"))
        _, rerun, _ = trial(Path(temp), inventory, scope, "indexed")
        changed = []
        for old, ((status, product), evidence) in zip(rows, rerun):
            if old["status"] != status or old["evidence"] != evidence:
                changed.append([old["site"], old["sku"], old["status"], status])
            if product:
                updated["sites"][old["site"]].append(product)
        if changed != [["connectors", "DX-40", "ready", "revoked"]]:
            raise AssertionError("incorrect revision handling")
        private["revision"] = changed
    out.mkdir(parents=True, exist_ok=True)
    for name, body in (("intake", private), ("public", public), ("updated", updated)):
        (out / (name + ".json")).write_text(json.dumps(body, sort_keys=True, indent=2)
                                            + "\n", encoding="utf-8")
    print(json.dumps(private["strategies"]))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
