"""Extra counterexamples, separate from the 18-folder score."""
import json
import tempfile
from pathlib import Path
from fixtures import EN, TARGET, pdf
from reader import collect

def test():
    cases = [
        ("unassigned withdrawal", "txt", "Permission is withdrawn.", "review"),
        ("image-only or blank PDF", "pdf", pdf(""), "need_tool"),
        ("ambiguous grouping", "txt", "AH-07. USD 1,250.00", "review"),
        ("non-US grouping", "txt", "AH-07. 1.250,00 USD", "review"),
        ("fractional term", "txt", "AH-07. Duration 0.5 days", "review"),
        ("negative term", "txt", "AH-07. Duration -30 days", "review"),
        ("withdrawal in German", "txt", "AH-07. Einwilligung wird widerrufen.", "revoked")
    ]
    result = {}
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root/"offer.txt").write_text(EN, encoding="utf8")
        for label, ext, body, expected in cases:
            name = "supplement." + ext
            (root/name).write_bytes(body if isinstance(body, bytes) else body.encode())
            sources = [dict(name=f, scope=None, allowed=True) for f in ("offer.txt", name)]
            (root/"inventory.json").write_text(json.dumps(dict(target=TARGET, sources=sources,
                                                               complete=True, maxCandidates=None)))
            v = collect(root, "scoped")
            if v["state"] != expected or v["record"] is not None:
                raise ValueError(label)
            result[label] = v["state"]
    return result

if __name__ == "__main__":
    print(json.dumps(test(), indent=2))
