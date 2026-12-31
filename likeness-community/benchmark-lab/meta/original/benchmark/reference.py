"""Reference oracle for the community-likeness decision logic.

Pure functions only. Blood (blood/main.blood) and Rattle (rattle/src/main.rt)
implement the same integer-coded functions and must produce the same
checksum() over the same exhaustive input ranges.
"""
MOD = 1_000_000_007

OBSERVATORY_COLUMNS = [
    "id", "date", "section", "title", "claim", "key_fact", "stance", "status",
    "source_name", "source_type", "peer_reviewed", "evidence", "confidence",
    "importance", "tags", "url", "country", "datasets", "mission_fit",
    "keep_digging", "analysis",
]
SECTION = {"A": 1, "B": 2, "D": 3, "S": 4, "E": 5, "F": 6}
SECTION_NAME = {1: "Identification", 2: "Protection/Quantum", 3: "Monetization",
                4: "Storytelling", 5: "Simulation", 6: "Taxonomy"}
STATUS = {"dossier": 1, "paper": 2, "watch-pending": 3, "watch-skip": 4}
STATUS_DISPLAY = {1: "DOSSIER \u2014 BASELINE", 2: "IN PAPER v3",
                  3: "WATCH \u2014 PENDING REVIEW", 4: "WATCH \u2014 SKIP"}
STANCE = {"FOR": 1, "AGAINST": 2, "MIXED": 3}
CONFIDENCE = {"Low": 1, "Medium": 2, "High": 3}
MISSION = {"peripheral": 1, "adjacent": 2, "core": 3}
SERVICES = ["likeness-agent", "local-llm", "ethical-framework",
            "scientific-simulator", "story-factory"]
BLOG_NICHES = 6
THEMES = 18  # 17 realities + TempleOS
VERDICT_BUCKETS = ["Supported", "Mixed", "Unsupported", "Doesn't exist",
                   "Documented", "Not proven"]


def row_valid(section, status, stance, confidence, importance, mission, columns):
    return (columns == 21 and 1 <= section <= 6 and 1 <= status <= 4
            and 1 <= stance <= 3 and 1 <= confidence <= 3
            and 1 <= importance <= 5 and 1 <= mission <= 3)


def keep_digging(importance, live_process, strongest_counter):
    return importance >= 4 or live_process == 1 or strongest_counter == 1


def classify_thought(has_tool, has_interactive_tool):
    """Bitmask: 1 = Thoughts filter, 2 = Tools filter."""
    if has_interactive_tool == 1:
        return 3
    if has_tool == 1:
        return 2
    return 1


def sort_key(importance, yyyymmdd):
    return importance * 100_000_000 + yyyymmdd


def verdict_bucket(verdict):
    for bucket in VERDICT_BUCKETS:
        if verdict.startswith(bucket):
            return bucket
    return "Unbucketed"


def datasets_kind(value):
    if value == "no":
        return "no"
    if value == "unknown":
        return "unknown"
    if value.startswith("yes"):
        return "yes"
    return "invalid"


def _mix(acc, value):
    return (acc * 31 + value) % MOD


def checksum():
    acc = 7
    for section in range(0, 8):
        for status in range(0, 6):
            for stance in range(0, 5):
                for confidence in range(0, 5):
                    for importance in range(0, 7):
                        for mission in range(0, 5):
                            for live in range(0, 2):
                                for counter in range(0, 2):
                                    v = 0
                                    if row_valid(section, status, stance, confidence,
                                                 importance, mission, 21):
                                        v += 100
                                    if keep_digging(importance, live, counter):
                                        v += 10
                                    v += section + status * 2 + stance * 3 \
                                        + confidence * 5 + importance * 7 + mission * 11
                                    acc = _mix(acc, v)
    for has_tool in range(0, 2):
        for has_interactive in range(0, 2):
            acc = _mix(acc, classify_thought(has_tool, has_interactive))
    for importance in range(0, 7):
        for date in (20261030, 20261207, 20261230, 20270101):
            acc = _mix(acc, sort_key(importance, date) % MOD)
    acc = _mix(acc, len(SERVICES))
    acc = _mix(acc, BLOG_NICHES)
    acc = _mix(acc, THEMES)
    return acc


if __name__ == "__main__":
    print(checksum())
