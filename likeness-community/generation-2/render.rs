//! Build a split static site from the trusted AH/1 compiler's JSON stream.
//! The desk source is executable build code. Never accept it from a visitor.
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, env, fs, io, path::{Path, PathBuf}};

fn split_data(data: Value) -> (String, Vec<u8>) {
    let mut ids = HashSet::new();
    for item in data["curated"].as_array().expect("curated entries") {
        ids.insert(item["id"].as_str().expect("curated ID"));
    }
    for service in data["services"].as_array().expect("services") {
        for id in service["refs"].as_array().expect("evidence IDs") {
            ids.insert(id.as_str().expect("reference ID"));
        }
    }
    let records = data["records"].as_array().expect("research rows");
    let mut preview = Vec::new();
    let mut seen = HashSet::new();
    for record in records {
        let id = record["id"].as_str().expect("record ID");
        assert!(seen.insert(id), "duplicate record ID");
        if ids.remove(id) {
            preview.push(json!({
                "id": id,
                "title": record["title"].as_str().expect("title"),
                "status": record["status"].as_str().expect("status")
            }));
        }
    }
    assert!(ids.is_empty(), "unresolved research reference");
    let digests = data["digests"].as_object().expect("paper digests");
    assert!(digests.keys().all(|id| seen.contains(id.as_str())), "orphan digest");

    // Preserve the AH/1 insertion order, including the relative order of
    // retained fields. Removing map keys with swap_remove would reorder them.
    let mut header = Map::new();
    for (key, value) in data.as_object().expect("AH/1 document") {
        if key != "digests" && key != "records" {
            header.insert(key.clone(), value.clone());
        }
    }
    header.insert("total".into(), json!(records.len()));
    header.insert("records".into(), Value::Array(preview));
    let payload = serde_json::to_string(&header).unwrap()
        .replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026");
    let archive = serde_json::to_vec(&json!({"records":records,"digests":digests})).unwrap();
    (payload, archive)
}

fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "expected one occurrence of {from}");
    text.replacen(from, to, 1)
}

fn deferred_script(site: &str, digest: &str) -> String {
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
    ).replace("@@SHA@@", digest);
    let site = swap(site, "data.records.length+", "data.total+");
    let site = swap(&site, "function route(){", &loader);
    swap(&site, "The tools work without an account or an external server.",
         "Tools run locally. Opening the Observatory requests the public catalog from this site.")
}

fn render(root: &Path, mut request: Value) -> (String, Vec<u8>) {
    let data = request["data"].take();
    let desk = request["deskSource"].as_str().expect("trusted desk engine");
    let src = |name: &str| fs::read_to_string(root.join("src").join(name))
        .unwrap_or_else(|e| panic!("cannot read {name}: {e}")).replace("\r\n", "\n");
    let (payload, archive) = split_data(data);
    let digest = format!("{:x}", Sha256::digest(&archive));
    let css = ["site.css", "desk.css", "observatory.css"].map(src).join("\n");
    let js = [src("language.js"), desk.replace("\r\n", "\n"), src("desk.js"),
              src("observatory.js"), src("tools.js"), deferred_script(&src("site.js"), &digest)]
        .join("\n;\n");
    assert!(!css.to_ascii_lowercase().contains("</style"), "unsafe CSS terminator");
    assert!(!js.to_ascii_lowercase().contains("</script"), "unsafe script terminator");

    let js = if request["edition"] == "gen2" {
        // The same AH/1 source can be checked out on either community branch.
        let previous = "community-likeness-gen1/likeness-community/generation-1";
        let current = "community-likeness-gen2/likeness-community/generation-1";
        assert_eq!(js.matches(previous).count() + js.matches(current).count(), 1);
        let from = if js.contains(previous) { previous } else { current };
        swap(&js, from, "community-likeness-gen2/likeness-community/generation-2")
    } else { js };
    let template = swap(&src("template.html"), "connect-src 'none'", "connect-src 'self'");
    let template = swap(&template, "No sign-in or connection is required.",
                        "The catalog requires the accompanying local server.");
    let template = if request["edition"] == "gen2" {
        swap(&template, "Generation 1 · Likeness community", "Generation 2 · Likeness community")
    } else { template };
    for slot in ["@@CSS@@", "@@DATA@@", "@@JS@@"] {
        assert_eq!(template.matches(slot).count(), 1, "missing or repeated template slot");
    }
    let (a, rest) = template.split_once("@@CSS@@").unwrap();
    let (b, rest) = rest.split_once("@@DATA@@").unwrap();
    let (c, d) = rest.split_once("@@JS@@").unwrap();
    (format!("{a}{css}{b}{payload}{c}{js}{d}"), archive)
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    assert_eq!(args.len(), 2, "usage: render GEN1_ROOT OUTPUT_DIR < request.json");
    let bytes = io::read_to_string(io::stdin().lock()).expect("read compiler request");
    let request: Value = serde_json::from_str(&bytes).expect("compiler JSON");
    assert_eq!(request["data"]["profile"], "ah/1", "unknown profile");
    let (page, archive) = render(&args[0], request);
    fs::create_dir_all(&args[1]).expect("create destination");
    fs::write(args[1].join("catalog.json"), archive).expect("write research");
    fs::write(args[1].join("index.html"), page).expect("write site");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_split_and_safe_inline_data() {
        let data = json!({
            "curated":[{"id":"Y"}], "services":[{"refs":["Y","Z"]}],
            "records":[
                {"id":"X","title":"Catalog only","status":"paper"},
                {"id":"Z","title":"</script> & @@JS@@","status":"paper"},
                {"id":"Y","title":"Both","status":"dossier"}
            ],
            "digests":{"Y":"a\nb"}, "last":42
        });
        let (payload, archive) = split_data(data.clone());
        assert!(!payload.contains('<') && !payload.contains('&'));
        let header: Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(header["records"], json!([data["records"][1], data["records"][2]]));
        assert_eq!(header["total"], 3);
        assert!(payload.contains(r#""last":42,"total":3,"records""#));
        assert_eq!(archive, serde_json::to_vec(&json!({
            "records":data["records"], "digests":data["digests"]
        })).unwrap());
        assert!(archive.starts_with(br#"{"records":"#));
    }

    #[test]
    #[should_panic(expected = "unresolved research reference")]
    fn reject_missing_evidence() {
        split_data(json!({"curated":[{"id":"missing"}],"services":[],"records":[],"digests":{}}));
    }
}
