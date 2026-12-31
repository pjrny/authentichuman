"""Export evidence from the synthetic trial into a local, read-only demo stream."""
import json
import sqlite3
import sys
from contextlib import closing
from pathlib import Path

def load(root):
    info = json.loads((root / "results.json").read_bytes())
    if info["schema"] != "ah-intake/1" or info["caseCount"] != 18:
        raise ValueError("Expected the synthetic intake experiment")
    out = {}
    with closing(sqlite3.connect((root/"staging.sqlite").resolve().as_uri()+"?mode=ro", uri=True)) as db:
        db.row_factory = sqlite3.Row
        for row in info["cases"]:
            cid = row["id"]
            def rows(table, columns, cond=""):
                return [dict(s) for s in db.execute(
                    f"SELECT {columns} FROM {table} WHERE case_id=? {cond} ORDER BY rowid", (cid,))]
            draft = rows("draft", "buyer,amount_cents,days,training,stage")
            sources = rows("source", "name,status,bytes,sha256", "AND strategy='scoped'")
            facts = rows("evidence", "field,value,name,extracted_line,quote,sha256", "AND strategy='scoped'")
            decision, = rows("decision", "state,reason", "AND strategy='scoped'")
            if decision["state"] != row["scoped"]["state"] or len(draft) != int(decision["state"] == "ready"):
                raise ValueError("Staging mismatch")
            for f in facts:
                if not any(s["name"] == f["name"] and s["sha256"] == f["sha256"] for s in sources):
                    raise ValueError("Unlinked evidence")
            if draft:
                for field in ("buyer", "amount_cents", "days", "training"):
                    if {f["value"] for f in facts if f["field"] == field} != {str(draft[0][field])}:
                        raise ValueError("Draft and evidence disagree")
            out[cid] = dict(state=decision["state"],draft=draft[0] if draft else None,
                            sources=sources,facts=facts)
    return out

if __name__ == "__main__":
    print(json.dumps(load(Path(sys.argv[1])), ensure_ascii=False))
