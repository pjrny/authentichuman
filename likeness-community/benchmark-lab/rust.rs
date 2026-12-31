//! Static HTML baseline for the fixed Generation 1 benchmark.
//! rustc --edition=2021 -O rust.rs -o site-rust
//! ./site-rust PATH_TO_GENERATION_1 OUTPUT_DIR [--lazy]
//!
//! The browser runtime and approved desk/service definitions are shared with
//! the other conventional builds. No subprocess or network access is needed.
use std::collections::HashSet;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG: &str = include_str!("traditional.json");
const RUNTIME: &str = include_str!("plain.js");
const COLUMNS: &str = "id date section title claim key_fact stance status source_name source_type peer_reviewed evidence confidence importance tags url country datasets mission_fit keep_digging analysis";

fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("{}: {err}", path.display()))
        .replace("\r\n", "\n")
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for part in bytes.chunks(3) {
        let a = part[0];
        let b = part.get(1).copied().unwrap_or(0);
        let c = part.get(2).copied().unwrap_or(0);
        let digit = |n: u8| ALPHABET[n as usize] as char;
        result.push(digit(a >> 2));
        result.push(digit(((a & 3) << 4) | (b >> 4)));
        result.push(if part.len() > 1 { digit(((b & 15) << 2) | (c >> 6)) } else { '=' });
        result.push(if part.len() > 2 { digit(c & 63) } else { '=' });
    }
    result
}

// Match JSON.stringify's string representation, including real control bytes.
// HTML-sensitive characters are escaped once on the complete payload below.
fn quote(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
}

// Only the pretty-printed, one-field-per-line service fixtures are supported.
// Packet text never becomes code. Check that the snapshot still matches the
// approved metadata in traditional.json, which contains the actual UI logic.
fn check_services(dir: &Path, config: &str) {
    let mut ids = HashSet::new();
    for entry in fs::read_dir(dir).expect("read packets directory") {
        let path = entry.expect("read packet entry").path();
        let name = path.file_name().unwrap().to_str().expect("UTF-8 filename");
        if !name.starts_with("service-") || !name.ends_with(".json") {
            continue;
        }
        let text = read(&path);
        let field = |key: &str| {
            let prefix = format!("\"{key}\": \"");
            let mut matches = text.lines().filter_map(|line| {
                line.trim().trim_end_matches(',').strip_prefix(&prefix)?.strip_suffix('"')
            });
            let value = matches.next().unwrap_or_else(|| panic!("{name}: missing {key}"));
            assert!(matches.next().is_none(), "{name}: repeated {key}");
            value
        };
        let id = field("id");
        assert_eq!(id, format!("service/{}", &name[8..name.len()-5]));
        assert!(ids.insert(id.to_owned()), "duplicate service {id}");
        assert_eq!(field("kind"), "service");
        assert_eq!(field("ceiling"), "public");
        assert_eq!(field("licence"), "own-work");
        assert_eq!(field("status"), "paper");
        // The original service export uses ASCII escapes for em dashes.
        let title = field("title").replace("\\u2014", "—");
        let mut head = format!("\"id\":\"{id}\",\"status\":\"paper\",\"title\":");
        quote(&mut head, &title);
        assert_eq!(config.matches(head.as_str()).count(), 1, "unmatched service {id}");
    }
    assert_eq!(ids.len(), 6, "expected six service packets");
    assert_eq!(config.matches("\"id\":\"service/").count(), ids.len());
}

fn valid_id(id: &str) -> bool {
    matches!(id, "SEC-A" | "SEC-B" | "SEC-D") ||
        matches!(id.strip_prefix('W'), Some(n) if !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
}

// Parse the two compact lists from the fixed fixture only. No record content
// is inserted as source. Preserve TSV order when reducing the preview.
fn preview_ids(config: &str) -> HashSet<&str> {
    let (_, tail) = config.split_once("\"services\":[").expect("missing services");
    let (services, curated) = tail.split_once("],\"curated\":[").expect("missing curated items");
    let mut refs = HashSet::new();
    let mut lists = 0;
    for block in services.split("\"refs\":[").skip(1) {
        let (array, _) = block.split_once(']').expect("missing reference list");
        lists += 1;
        for token in array.split(',') {
            let id = token.strip_prefix('"').and_then(|s| s.strip_suffix('"')).expect("invalid reference");
            assert!(valid_id(id));
            refs.insert(id);
        }
    }
    assert_eq!(lists, 6);
    for block in curated.split("\"id\":\"").skip(1) {
        let (id, _) = block.split_once('"').expect("missing curated ID");
        assert!(valid_id(id));
        refs.insert(id);
    }
    refs
}

fn catalog(tsv: &str, repo: &Path, lazy: bool) -> (String, String, String) {
    let mut refs = if lazy { preview_ids(CONFIG) } else { HashSet::new() };
    let mut preview = String::from("[");
    let mut lines = tsv.trim_start_matches('\u{feff}').lines();
    let columns: Vec<_> = COLUMNS.split_whitespace().collect();
    assert_eq!(lines.next().expect("missing TSV header"), columns.join("\t"));
    let mut seen = HashSet::new();
    let mut records = String::from("[");
    let mut digests = String::from("{");
    let mut papers = 0;
    for (i, line) in lines.enumerate() {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), columns.len(), "bad columns on line {}", i + 2);
        assert!(!line.contains('\r') && !line.contains('\0'), "invalid row {}", i + 2);
        let id = cells[0];
        assert!(valid_id(id) && seen.insert(id), "unknown or duplicate ID: {id}");
        assert!(matches!(cells[2], "A" | "B" | "D"), "unknown section for {id}");
        assert!(!cells[3].trim().is_empty(), "missing title for {id}");
        assert!(matches!(cells[7], "paper" | "dossier" | "watch-pending" | "watch-skip"),
                "unknown status for {id}");
        if i > 0 { records.push(','); }
        records.push('{');
        for (j, key) in columns.iter().enumerate() {
            if j > 0 { records.push(','); }
            quote(&mut records, key);
            records.push(':');
            quote(&mut records, cells[j]);
        }
        records.push('}');
        if lazy && refs.remove(id) {
            if preview.len() > 1 { preview.push(','); }
            preview.push_str("{\"id\":");
            quote(&mut preview, id);
            preview.push_str(",\"title\":");
            quote(&mut preview, cells[3]);
            preview.push_str(",\"status\":");
            quote(&mut preview, cells[7]);
            preview.push('}');
        }
        // Only resolve exact, validated local references. Other analysis is prose.
        let relative = format!("papers/{id}.md");
        if cells[20] == relative {
            let paper = read(&repo.join(relative));
            assert!(!paper.trim().is_empty(), "empty paper for {id}");
            if papers > 0 { digests.push(','); }
            quote(&mut digests, id);
            digests.push(':');
            quote(&mut digests, &paper);
            papers += 1;
        }
    }
    assert_eq!(seen.len(), 350, "unexpected record count");
    assert_eq!(papers, 5, "unexpected paper count");
    records.push(']');
    digests.push('}');
    assert!(refs.is_empty(), "missing preview records");
    preview.push(']');
    (records, digests, preview)
}

fn payload(root: &Path, lazy: bool) -> (String, Option<String>) {
    let community = root.join("..");
    let repo = root.join("../..");
    let config = CONFIG.trim();
    check_services(&community.join("packets"), config);
    let table = read(&community.join("data/observatory-likeness.tsv"));
    let (records, digests, preview) = catalog(&table, &repo, lazy);
    let logo = fs::read(repo.join("assets/logo/logo-minimalist-head.webp")).expect("read logo");
    assert!(!logo.is_empty(), "empty logo");
    let mut data = config.strip_suffix('}').expect("expected config object").to_owned();
    data.push_str(",\"logo\":\"data:image/webp;base64,");
    data.push_str(&base64(&logo));
    let archive = if lazy {
        data.push_str("\",\"total\":350,\"records\":");
        data.push_str(&preview);
        Some(format!("{{\"records\":{records},\"digests\":{digests}}}"))
    } else {
        data.push_str("\",\"digests\":");
        data.push_str(&digests);
        data.push_str(",\"records\":");
        data.push_str(&records);
        None
    };
    data.push('}');
    (data.replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026"), archive)
}

// Pinned public catalog from results/run-01.json. This fixed-input benchmark
// does not hash in the Rust build timer. The harness checks the digest and
// demands both files match lazy JavaScript. Browsers verify before parsing.
const CATALOG_SHA256: &str = "219a9119eca89fad383567316163cd8ef931a8765ce9a37b4c3b2950e17f86ad";

fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "expected one occurrence of {from}");
    text.replacen(from, to, 1)
}

fn deferred_script(site: &str) -> String {
    // Browser loader follows generate.cjs::defer verbatim to isolate generator cost.
    let loader = concat!(
        "let reading;\nasync function readArchive(){",
        "const response=await fetch('./catalog.json',{credentials:'omit',redirect:'error'});if(!response.ok)throw Error('Catalog unavailable');",
        "const bytes=await response.arrayBuffer(),check=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),x=>x.toString(16).padStart(2,'0')).join('');",
        "if(check!=='@@SHA@@')throw Error('Different catalog');return JSON.parse(new TextDecoder().decode(bytes));}\n",
        "async function route(){const wanted=location.hash;if(/^#observatory(?:$|\\/)/.test(wanted)&&!data.digests){",
        "try{reading??=readArchive();Object.assign(data,await reading)}catch{reading=null;if(location.hash!==wanted)return;root.replaceChildren();",
        "const p=heading('Catalog unavailable','The research file could not be read or verified. Reopen the original build in a current browser.','Observatory');",
        "link(p,'#home','Return home','text');root.dataset.route='error';return}if(location.hash!==wanted)return;}"
    ).replace("@@SHA@@", CATALOG_SHA256);
    let site = swap(site, "data.records.length+", "data.total+");
    let site = swap(&site, "function route(){", &loader);
    swap(&site, "The tools work without an account or an external server.",
         "Tools run locally. Opening the Observatory requests the public catalog from this site.")
}

fn render(root: &Path, lazy: bool) -> (String, Option<String>) {
    let src = root.join("src");
    let css = ["site.css", "desk.css", "observatory.css"]
        .map(|file| read(&src.join(file))).join("\n");
    let mut scripts = vec![RUNTIME.replace("\r\n", "\n")];
    for file in ["desk.js", "observatory.js", "tools.js", "site.js"] {
        let script = read(&src.join(file));
        scripts.push(if lazy && file == "site.js" { deferred_script(&script) } else { script });
    }
    let js = scripts.join("\n;\n");
    assert!(!css.to_ascii_lowercase().contains("</style"), "unsafe CSS terminator");
    assert!(!js.to_ascii_lowercase().contains("</script"), "unsafe script terminator");
    // Split the template first so record text cannot introduce a second placeholder.
    let mut template = read(&src.join("template.html"));
    if lazy {
        template = swap(&template, "connect-src 'none'", "connect-src 'self'");
        template = swap(&template, "No sign-in or connection is required.",
                        "The catalog requires the accompanying local server.");
    }
    let (a, rest) = template.split_once("@@CSS@@").expect("missing CSS slot");
    let (b, rest) = rest.split_once("@@DATA@@").expect("missing payload slot");
    let (c, d) = rest.split_once("@@JS@@").expect("missing JS slot");
    let (data, archive) = payload(root, lazy);
    (format!("{a}{css}{b}{data}{c}{js}{d}"), archive)
}

fn main() {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let lazy = args.len() == 3 && args[2] == Path::new("--lazy");
    assert!(args.len() == 2 || lazy, "usage: site-rust GEN1_ROOT OUTPUT_DIR [--lazy]");
    let (page, archive) = render(&args[0], lazy);
    fs::create_dir_all(&args[1]).expect("create output directory");
    if let Some(data) = archive {
        fs::write(args[1].join("catalog.json"), data).expect("write catalog.json");
    }
    fs::write(args[1].join("index.html"), page).expect("write index.html");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_matches_frozen_services() {
        let selected = preview_ids(CONFIG);
        assert_eq!(selected, HashSet::from(["W01", "W435", "W119", "W466", "W417", "W160",
                                          "W448", "W447", "W542", "W555", "W244", "W483", "W484"]));
    }
    #[test]
    fn encode_and_quote() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(&[255, 254, 253, 1]), "//79AQ==");
        let mut s = String::new();
        quote(&mut s, "\"\\\n\t\u{01}é");
        assert_eq!(s, "\"\\\"\\\\\\n\\t\\u0001é\"");
    }
}
