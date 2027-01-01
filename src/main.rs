//! Authentic Human — static site generator (Rust, standard library only).
//!
//! Running `cargo run --release` writes a complete static site into `dist/`,
//! ready for GitHub Pages (custom domain: authentichuman.co, see dist/CNAME).
//!
//! HOW TO EDIT CONTENT
//! -------------------
//! * Services: edit the `SERVICES` table below.
//! * Blog niches: edit the `BLOGS` table below.
//! * Home page sections: edit `home_body()`.
//! * Governance page: edit `governance_body()`.
//! * Themes ("17 Realities" + TempleOS): edit the `THEMES` table — one CSS
//!   file per theme is generated into `dist/assets/themes/`.
//! * The Observatory (research catalog): edit `data/observatory.tsv` — one
//!   tab-separated row per finding; it is parsed at build time by
//!   `observatory_body()` and rendered to `dist/observatory/`.
//! * The Bearer Bond workbench (the paper's interactive edition, in the
//!   LMA area): the canvas lives at
//!   `services/likeness-agent/bearer-bond/canvas.html` and is served at
//!   `services/likeness-agent/bearer-bond/` plus the site layer from
//!   `bearer_bond_page()` (branded header, edition note, current-paper
//!   download) and two class-string mobile patches. The canvas is
//!   maintained in-repo (the original v1.0.3 upload is preserved at
//!   `tools/canvas-v1.0.3-original.html`); it also fetches
//!   `observatory.json` — emitted next to the page from
//!   `data/observatory.tsv` — for its "Insert from the Observatory"
//!   queue panel. Its sibling `paper.pdf` is the current edition of
//!   the paper — regenerate it with `tools/build-paper-pdf.sh` whenever
//!   the canonical draft updates.
//! * Thoughts (long-form posts): drop one markdown file per post into
//!   `thoughts/` (front matter + a constrained markdown subset) and its
//!   media into `thoughts/<slug>/`; `load_thoughts()` reads them at build
//!   time — no code change needed to add a post. A post whose front matter
//!   names `html_file:` is instead a standalone HTML canvas in
//!   `thoughts/<slug>/`, served verbatim (plus a slim site nav strip) so
//!   interactive pieces keep their own visualizations and dynamics.
//! * Logos: drop original files into `assets/logo/` (same filenames) — they
//!   are copied to `dist/assets/logo/` untouched. See assets/logo/README.md.
//!
//! Brand rules baked into this generator:
//! * Public brand is "Authentic Human" alone. Patron Journey appears only
//!   as a project / partner / case study and in the footer credit line.
//! * No street address, no named people in governance, no placeholder
//!   verification signatures anywhere in the output.

use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Themes — the 17 Realities + TempleOS
// ---------------------------------------------------------------------------

struct Theme {
    slug: &'static str,
    name: &'static str,
    vibe: &'static str,
    bg: &'static str,
    fg: &'static str,
    accent: &'static str,
    surface: &'static str,
    line: &'static str,
    font_display: &'static str,
    font_body: &'static str,
    font_mono: &'static str,
    radius: &'static str,
    extra: &'static str,
}

const THEMES: &[Theme] = &[
    Theme { slug: "minimalist", name: "Minimalist", vibe: "White linen over concrete — wheatfield horizon",
        bg: "#F6F5F0", fg: "#0A0A0A", accent: "#FF4D00", surface: "#FCFBF8", line: "#D8D4C8",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "'Instrument Sans', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "20px", extra: "" },
    Theme { slug: "lava-snow", name: "Lava / Snow — Core", vibe: "Molten seam against blue snowfield",
        bg: "#14070B", fg: "#F2F5FC", accent: "#FF4A1C", surface: "#221016", line: "#5A211B",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'JetBrains Mono', ui-monospace, monospace", radius: "18px", extra: ".btn.primary{background:#E63A17;border-color:#E63A17;color:#fff}.btn.primary:hover{background:#EEF3FB;border-color:#EEF3FB;color:#2A0A0E}.chip{background:#2A0E14;color:#FFB59D;border-color:#5A211B}h1{text-transform:uppercase;letter-spacing:-0.02em}" },
    Theme { slug: "desert-snow", name: "Desert / Snow — Core", vibe: "Ochre dune against white salt flat",
        bg: "#F4F6F8", fg: "#3A1E0C", accent: "#A6531D", surface: "#FFFFFF", line: "#D8C3A8",
        font_display: "'Newsreader', Georgia, serif", font_body: "'Inter', system-ui, sans-serif",
        font_mono: "'Courier Prime', 'Courier New', monospace", radius: "14px", extra: ".btn.primary{background:#A6531D;border-color:#A6531D;color:#fff}.btn.primary:hover{background:#3A1E0C;border-color:#3A1E0C;color:#F7E8D2}.chip{background:#FBF3E8;color:#8A4A1F}" },
    Theme { slug: "thundercloud-wheat", name: "Thundercloud / Wheat — Core", vibe: "Cobalt storm over green-gold field",
        bg: "#DFE9F5", fg: "#14306E", accent: "#2456B8", surface: "#F4F8FD", line: "#A9C2E4",
        font_display: "'Fraunces', 'Instrument Serif', Georgia, serif", font_body: "'Instrument Sans', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "22px", extra: ".btn.primary{background:#2456B8;border-color:#2456B8;color:#fff}.btn.primary:hover{background:#1F7A3A;border-color:#1F7A3A}.chip{background:#FFF6D8;color:#7A5A00;border-color:#5DA244}" },
    Theme { slug: "maximalist", name: "Maximalist", vibe: "Lava over snow aerial — neon bleed",
        bg: "#FFF7E8", fg: "#1A0E00", accent: "#FF4D00", surface: "#FFEAD9", line: "#FFB98A",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'Space Mono', ui-monospace, monospace", radius: "28px", extra: "h1{letter-spacing:-0.03em;text-transform:uppercase}" },
    Theme { slug: "brutalist", name: "Brutalist", vibe: "Black asphalt cut by safety orange tape",
        bg: "#F2F2F2", fg: "#0A0A0A", accent: "#FF4D00", surface: "#FFFFFF", line: "#0A0A0A",
        font_display: "'Archivo Black', sans-serif", font_body: "'Archivo', system-ui, sans-serif",
        font_mono: "'JetBrains Mono', ui-monospace, monospace", radius: "0px", extra: ".card,.tile,.chip{border-width:2px}h1{text-transform:uppercase}" },
    Theme { slug: "glassmorphism", name: "Glassmorphism", vibe: "Frosted studio glass over thundercloud",
        bg: "#E8E9F0", fg: "#14161F", accent: "#5B5BD6", surface: "rgba(255,255,255,0.55)", line: "rgba(20,22,31,0.18)",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "'Instrument Sans', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "24px", extra: ".card,.tile{backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px)}body{background:linear-gradient(160deg,#D9E6FF,#E8E9F0 45%,#F5E9C9)}" },
    Theme { slug: "neumorphism", name: "Neumorphism", vibe: "Soft clay pressed into same clay",
        bg: "#EDECE8", fg: "#2A2A26", accent: "#8A6D3B", surface: "#EDECE8", line: "#D8D5CC",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "'Inter', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "26px", extra: ".card,.tile{box-shadow:8px 8px 18px rgba(0,0,0,0.12),-8px -8px 18px rgba(255,255,255,0.8);border-color:transparent}" },
    Theme { slug: "retro", name: "Retro", vibe: "Mustard vinyl over VHS static",
        bg: "#F5E9C9", fg: "#26200F", accent: "#D97706", surface: "#FFF3D6", line: "#C9AE6A",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "6px", extra: "body{background-image:repeating-linear-gradient(0deg,rgba(0,0,0,0.035) 0 1px,transparent 1px 3px)}" },
    Theme { slug: "tumblr", name: "2014 Tumblr", vibe: "Film grain sky over parking lot sunset",
        bg: "#FDF6EC", fg: "#33302A", accent: "#C46A4A", surface: "#FFFFFF", line: "#E3D5C0",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "Georgia, serif",
        font_mono: "'Courier Prime', 'Courier New', monospace", radius: "4px", extra: "h1{font-style:italic}" },
    Theme { slug: "alternative", name: "Alternative", vibe: "Flannel over glitch screen",
        bg: "#101010", fg: "#EDECE8", accent: "#B8FF00", surface: "#1A1A16", line: "#33332C",
        font_display: "'Archivo Black', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'Space Mono', ui-monospace, monospace", radius: "2px", extra: "h1{text-shadow:2px 0 0 rgba(184,255,0,0.45),-2px 0 0 rgba(255,0,128,0.35)}" },
    Theme { slug: "americana", name: "Americana", vibe: "Wheatfield under a Van Gogh storm",
        bg: "#F8F6F0", fg: "#1E2430", accent: "#B8860B", surface: "#FFFFFF", line: "#D9CFB4",
        font_display: "'Newsreader', Georgia, serif", font_body: "Georgia, serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "10px", extra: "" },
    Theme { slug: "coquette", name: "Coquette", vibe: "Lace over wet asphalt",
        bg: "#FFEAF2", fg: "#33141F", accent: "#D6336C", surface: "#FFF5F9", line: "#F3C2D4",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "'Instrument Sans', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "30px", extra: "h1{font-style:italic}" },
    Theme { slug: "eurotrash", name: "Eurotrash", vibe: "Chrome rave flyer over concrete",
        bg: "#0C0C0B", fg: "#F2F2F2", accent: "#00FFFF", surface: "#171716", line: "#333330",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'JetBrains Mono', ui-monospace, monospace", radius: "14px", extra: "h1{background:linear-gradient(92deg,#fff,#9be9ff 55%,#fff);-webkit-background-clip:text;background-clip:text;color:transparent}" },
    Theme { slug: "glitter", name: "Glitter Graphics", vibe: "Glitter over midnight highway",
        bg: "#0A0A0A", fg: "#FFF7FB", accent: "#FF00FF", surface: "#181018", line: "#3A2438",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'Space Grotesk', ui-monospace, monospace", radius: "18px", extra: "h1{text-shadow:0 0 18px rgba(255,0,255,0.55)}" },
    Theme { slug: "hyperpop", name: "Hyperpop", vibe: "Acid green slime over cloud",
        bg: "#F4FFE8", fg: "#0F1A00", accent: "#65A300", surface: "#FFFFFF", line: "#CBE8A6",
        font_display: "'Archivo Black', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'Space Grotesk', ui-monospace, monospace", radius: "32px", extra: ":root{--accent-2:#B8FF00}h1{letter-spacing:-0.02em}" },
    Theme { slug: "punk", name: "Punk Derivatives", vibe: "Xerox flyer over safety vest",
        bg: "#FFFFFF", fg: "#000000", accent: "#FF4D00", surface: "#FFFFFF", line: "#000000",
        font_display: "'Anton', sans-serif", font_body: "'Archivo', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "0px", extra: ".card,.tile{border-width:2px;box-shadow:5px 5px 0 #000}h1{text-transform:uppercase;transform:rotate(-0.6deg)}" },
    Theme { slug: "regional-gothic", name: "Regional Gothic", vibe: "Cornfield at dusk + police lights",
        bg: "#1A1A16", fg: "#E7E0C6", accent: "#D97706", surface: "#22221C", line: "#454338",
        font_display: "'Instrument Serif', Georgia, serif", font_body: "Georgia, serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "8px", extra: "body{background-image:radial-gradient(rgba(231,224,198,0.05) 1px,transparent 1px);background-size:5px 5px}" },
    Theme { slug: "soundcloud", name: "SoundCloud Rap", vibe: "Purple LED fog over parking garage",
        bg: "#12081F", fg: "#F1E9FF", accent: "#B26BFF", surface: "#1D1030", line: "#3B2757",
        font_display: "'Syne', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'Space Mono', ui-monospace, monospace", radius: "16px", extra: "h2{border-bottom:3px solid var(--accent);display:inline-block;padding-bottom:0.15em}" },
    Theme { slug: "y2k", name: "Y2K", vibe: "Silver mylar over blue sky gradient",
        bg: "#D9E6FF", fg: "#0B1E4B", accent: "#FF4D00", surface: "rgba(255,255,255,0.75)", line: "#9DB8EA",
        font_display: "'Orbitron', sans-serif", font_body: "'Space Grotesk', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "22px", extra: "body{background:linear-gradient(180deg,#B8D2FF,#EAF2FF)}h1{text-shadow:0 2px 0 rgba(255,255,255,0.9)}" },
    Theme { slug: "organizer-event", name: "Organizer / Event — Universal", vibe: "Black hero, gold rule, parchment cards, condensed headline",
        bg: "#F7F0DF", fg: "#161616", accent: "#8F6A12", surface: "#FFFDF6", line: "#E5D9B8",
        font_display: "'Oswald', 'Archivo Narrow', sans-serif", font_body: "'Inter', system-ui, sans-serif",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "8px", extra: "header.site{background:#000;border-bottom:3px solid #A8842C}header.site .brand,header.site nav.main a,header.site .nav-group>summary,header.site .switcher{color:#fff}header.site nav.main a:hover,header.site .nav-group>summary:hover{color:#D8B45A}h1,h2{text-transform:uppercase;letter-spacing:.01em}.card,.tile{border-top:3px solid #B98A1E}.btn.primary{background:#000;border-color:#000;color:#fff}.btn.primary:hover{background:#A8842C;border-color:#A8842C}.chip{background:#F7EFDC;color:#161616;border-color:#A8842C}.eyebrow{color:#8F6A12;opacity:1}" },
    Theme { slug: "templeos", name: "TempleOS", vibe: "Pure black void — monospace only. PRESS [S] TO SWITCH REALITY",
        bg: "#000000", fg: "#FFFFFF", accent: "#FFFFFF", surface: "#000000", line: "#FFFFFF",
        font_display: "'IBM Plex Mono', ui-monospace, monospace", font_body: "'IBM Plex Mono', ui-monospace, monospace",
        font_mono: "'IBM Plex Mono', ui-monospace, monospace", radius: "0px", extra: "*{box-shadow:none!important;text-shadow:none!important}a{color:#fff;text-decoration:underline}.card,.tile,.chip{border-width:1px}" },
];

// ---------------------------------------------------------------------------
// Shared CSS / JS / favicon assets
// ---------------------------------------------------------------------------

const FONTS_LINK: &str = "https://fonts.googleapis.com/css2?family=Anton&family=Fraunces:ital,opsz,wght@0,9..144,400;0,9..144,600;1,9..144,400;1,9..144,600&family=Oswald:wght@400;600&family=Playfair+Display:wght@600;700&family=Archivo+Black&family=Archivo:wght@400;600&family=Courier+Prime:ital@0;1&family=IBM+Plex+Mono:wght@400;500;600&family=Instrument+Sans:wght@400;600&family=Instrument+Serif:ital@0;1&family=Inter:wght@400;600&family=JetBrains+Mono:wght@400;700&family=Newsreader:ital,opsz@0,6..72;1,6..72&family=Orbitron:wght@600;800&family=Space+Grotesk:wght@400;700&family=Space+Mono&family=Syne:wght@600;800&display=swap";

// Cache-bust version for generated assets; bump on CSS/JS changes so
// returning visitors never pair new HTML with stale cached CSS/JS.
const ASSET_V: &str = "20261229h";

const BASE_CSS: &str = r##"
*{box-sizing:border-box}
html{scroll-behavior:smooth}
body{margin:0;background:var(--bg);color:var(--fg);font-family:var(--font-body);line-height:1.55;font-size:17px}
a{color:var(--accent)}
img{max-width:100%}
.wrap{max-width:1180px;margin:0 auto;padding:0 20px}
header.site{position:sticky;top:0;z-index:50;background:var(--bg);border-bottom:1px solid var(--line)}
.header-in{display:flex;align-items:center;gap:16px;flex-wrap:wrap;padding:10px 0}
.brand{display:flex;align-items:center;gap:10px;text-decoration:none;color:var(--fg);font-family:var(--font-display);font-size:22px}
.brand img{width:40px;height:40px;object-fit:contain}
nav.main{display:flex;gap:16px;flex-wrap:wrap;margin-left:auto;font-family:var(--font-mono);font-size:13px;text-transform:uppercase;letter-spacing:0.08em}
nav.main a{color:var(--fg);text-decoration:none}
nav.main a:hover{color:var(--accent)}
nav.main{align-items:center}
.nav-group{position:relative}
.nav-group>summary{cursor:pointer;list-style:none;color:var(--fg)}
.nav-group>summary::-webkit-details-marker{display:none}
.nav-group>summary::after{content:" \25BE";opacity:.6}
.nav-group>summary:hover{color:var(--accent)}
.nav-drop{position:absolute;top:calc(100% + 10px);left:0;min-width:240px;background:var(--surface);border:1px solid var(--line);border-radius:var(--radius);padding:10px 14px;display:flex;flex-direction:column;gap:9px;z-index:70;text-transform:none;letter-spacing:0;font-size:14px}
.nav-drop a{white-space:nowrap}
.nav-drop .nav-head{font-size:11px;text-transform:uppercase;letter-spacing:.14em;opacity:.6;margin-top:4px}
.wa-btn{background:var(--accent);color:#fff!important;padding:7px 14px;border-radius:999px}
.wa-note{font-size:10px;text-transform:none;letter-spacing:0;opacity:.65}
@media (max-width:760px){nav.main{gap:12px}.nav-drop{position:static;border:none;padding:8px 0 4px 12px;min-width:0}}
.switcher{display:flex;align-items:center;gap:8px;font-family:var(--font-mono);font-size:12px;text-transform:uppercase;letter-spacing:0.08em}
.switcher select{background:var(--surface);color:var(--fg);border:1px solid var(--line);border-radius:999px;padding:6px 10px;font-family:var(--font-mono);font-size:12px;max-width:190px}
.mono{font-family:var(--font-mono)}
.eyebrow{font-family:var(--font-mono);font-size:12px;letter-spacing:0.16em;text-transform:uppercase;opacity:0.65}
h1{font-family:var(--font-display);font-weight:800;font-size:clamp(44px,8vw,84px);line-height:0.95;letter-spacing:-0.02em;margin:0.25em 0}
h1 .serif-i{font-family:'Instrument Serif',Georgia,serif;font-style:italic;font-weight:400}
h2{font-family:var(--font-display);font-size:clamp(28px,4vw,42px);line-height:1.05;margin:0 0 0.4em}
h3{font-family:var(--font-display);font-size:21px;margin:0 0 0.35em}
section{padding:56px 0;border-bottom:1px solid var(--line)}
.lede{font-size:clamp(19px,2.4vw,24px);max-width:46em}
.chip{display:inline-flex;align-items:center;gap:8px;border:1px solid var(--line);border-radius:999px;padding:6px 14px;font-family:var(--font-mono);font-size:12px;margin:4px 6px 4px 0;background:var(--surface)}
.chip.solid{background:var(--fg);color:var(--bg);border-color:var(--fg)}
.cta-row{display:flex;gap:12px;flex-wrap:wrap;margin-top:22px}
.btn{display:inline-block;padding:13px 22px;border-radius:999px;border:1px solid var(--fg);text-decoration:none;font-family:var(--font-mono);font-size:14px;color:var(--fg);background:var(--surface)}
.btn.primary{background:var(--accent);border-color:var(--accent);color:#fff}
.grid{display:grid;gap:18px}
.grid.c2{grid-template-columns:repeat(auto-fit,minmax(300px,1fr))}
.grid.c3{grid-template-columns:repeat(auto-fit,minmax(250px,1fr))}
.card,.tile{border:1px solid var(--line);border-radius:var(--radius);background:var(--surface);padding:22px}
.card .tag,.tile .tag{font-family:var(--font-mono);font-size:11px;letter-spacing:0.14em;text-transform:uppercase;color:var(--accent)}
.card a.more{font-family:var(--font-mono);font-size:13px}
table{border-collapse:collapse;width:100%;font-size:15px}
th,td{border:1px solid var(--line);padding:10px 12px;text-align:left;vertical-align:top}
th{font-family:var(--font-mono);font-size:12px;text-transform:uppercase;letter-spacing:0.08em}
pre.copy{background:var(--surface);border:1px solid var(--line);border-radius:var(--radius);padding:18px;overflow:auto;white-space:pre-wrap;font-family:var(--font-mono);font-size:13.5px}
.win{border-color:var(--accent)}
.stat{font-family:var(--font-display);font-size:40px;line-height:1}
.stat small{display:block;font-family:var(--font-mono);font-size:11.5px;letter-spacing:0.06em;text-transform:uppercase;opacity:0.7;margin-top:6px;line-height:1.5}
.diagram{border:1px solid var(--line);border-radius:var(--radius);background:var(--surface);padding:20px;overflow-x:auto}
.d-row{display:flex;gap:10px;flex-wrap:wrap;justify-content:center;margin:10px 0}
.d-box{border:1.5px solid var(--fg);border-radius:12px;padding:10px 14px;font-family:var(--font-mono);font-size:12.5px;text-align:center;background:var(--bg)}
.d-box.core{background:var(--fg);color:var(--bg);font-size:15px;padding:16px 22px}
.d-box.zone{flex:1 1 180px;text-align:left}
.d-arrow{text-align:center;font-family:var(--font-mono);font-size:12px;opacity:0.75}
footer.site{padding:44px 0 90px;font-family:var(--font-mono);font-size:13px}
footer.site a{color:var(--fg)}
.sticky-cta{display:none}
@media (max-width:760px){
  .sticky-cta{display:block;position:fixed;left:12px;right:12px;bottom:12px;z-index:60;text-align:center;background:var(--accent);color:#fff;padding:14px;border-radius:999px;text-decoration:none;font-family:var(--font-mono);font-size:14px}
}
.hero-logo{width:min(210px,55vw);height:auto}
.texture{font-family:var(--font-mono);font-size:12px;opacity:0.7}
ul.tight{margin:0.4em 0;padding-left:1.15em}
ul.tight li{margin:0.28em 0}
.obs-tools{display:flex;gap:10px;flex-wrap:wrap;align-items:center;margin:18px 0}
.obs-tools label{font-family:var(--font-mono);font-size:12px;text-transform:uppercase;letter-spacing:0.08em}
.obs-tools input,.obs-tools select{background:var(--surface);color:var(--fg);border:1px solid var(--line);border-radius:999px;padding:8px 12px;font-family:var(--font-mono);font-size:13px;max-width:230px}
.obs-tools input[type="search"]{min-width:min(320px,100%)}
.obs-count{font-family:var(--font-mono);font-size:13px;margin:10px 0}
.obs-row{border-top:1px solid var(--line);padding:12px 0}
.obs-row h3{font-size:17px;margin:2px 0 4px}
.obs-row p{margin:0 0 4px}
.obs-badge{display:inline-block;border:1px solid var(--line);border-radius:4px;padding:0 6px;font-family:var(--font-mono);font-size:11px;background:var(--surface);white-space:nowrap}
.obs-fact{font-family:var(--font-mono);font-size:13px}
.obs-meta{font-family:var(--font-mono);font-size:12px;line-height:1.7;opacity:0.9}
.post-body{max-width:840px}
.post-body h2{margin-top:1.3em}
.post-body h3{margin-top:1.1em}
.post-body img{max-width:min(100%,560px);height:auto;display:block;border:1px solid var(--line);border-radius:var(--radius)}
.post-body figure{margin:26px 0}
.post-body figcaption{font-family:var(--font-mono);font-size:12.5px;opacity:0.75;margin-top:8px;max-width:560px}
.post-body blockquote{border-left:3px solid var(--accent);margin:22px 0;padding:4px 0 4px 18px;font-style:italic}
.post-body blockquote p{margin:0}
.post-body video{width:100%;max-width:560px;height:auto;border:1px solid var(--line);border-radius:var(--radius);background:#000}
.post-body hr{border:none;border-top:1px solid var(--line);margin:34px 0}
.post-meta{font-family:var(--font-mono);font-size:13px;opacity:0.8}
.post-body table{margin:18px 0}
.sb-board{margin:20px 0;border:1px solid var(--line);border-radius:var(--radius);background:var(--surface);padding:16px}
.sb-filters{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:6px}
.sb-chip{border:1px solid var(--line);background:var(--bg);color:var(--fg);border-radius:999px;padding:6px 12px;font-family:var(--font-mono);font-size:12px;cursor:pointer}
.sb-chip.on{background:var(--fg);color:var(--bg);border-color:var(--fg)}
.sb-row{display:grid;grid-template-columns:1fr auto;gap:4px 12px;padding:10px 0;border-top:1px solid var(--line)}
.sb-claim{font-weight:600}
.sb-cite{grid-column:1/-1;font-family:var(--font-mono);font-size:12.5px;opacity:0.8}
.sb-pill{font-family:var(--font-mono);font-size:11px;letter-spacing:0.06em;text-transform:uppercase;border:1px solid var(--line);border-radius:999px;padding:3px 10px;white-space:nowrap;align-self:start}
.sb-sup{border-color:#3d9970;color:#3d9970}
.sb-mix{border-color:#c9932b;color:#c9932b}
.sb-uns{border-color:#d95f4b;color:#d95f4b}
.sb-dne{border-color:#8a8f98;color:#8a8f98}
.sb-doc{border-color:#3d9970;color:#3d9970}
.sb-np{border-color:#d95f4b;color:#d95f4b}

/* Motion layer prototype 2026-12-27 (home + Lab): colorless FIELD_A/B
   geometry recolored by the active reality's a/b ramps. Fixed-height
   band = no layout shift; no text sits on the canvas. */
.motion-band{position:relative;height:230px;margin-top:34px;border:1px solid var(--line);border-top:2px solid #C9A227;border-radius:var(--radius);overflow:hidden;background:var(--surface)}
.motion-band canvas{display:block;width:100%;height:100%}
.motion-cap{position:absolute;left:12px;bottom:8px;font-family:var(--font-mono);font-size:11px;letter-spacing:0.12em;text-transform:uppercase;background:var(--bg);color:var(--fg);border:1px solid var(--line);border-radius:999px;padding:3px 10px;opacity:0.92}
@media (max-width:760px){.motion-band{height:170px}}
@media (prefers-reduced-motion:reduce){.motion-band canvas{opacity:0.9}}
/* Full-page motion background (home, 2026-12-27): fixed canvas behind
   everything; content sits on translucent paper panels so text never
   sits directly on the field. Scoped via :has so other pages are
   untouched. color-mix falls back to opaque --bg where unsupported. */
.motion-bg{position:fixed;inset:0;z-index:0;pointer-events:none;background:var(--bg)}
.motion-bg canvas{display:block;width:100%;height:100%}
.motion-bg .motion-cap{position:fixed;left:12px;bottom:12px;z-index:1}
body:has(.motion-bg) main,body:has(.motion-bg) footer.site{position:relative;z-index:1}
body:has(.motion-bg) section{border-bottom:none;padding:26px 0}
body:has(.motion-bg) section>.wrap,body:has(.motion-bg) footer.site>.wrap{background:var(--bg);background:color-mix(in srgb,var(--bg) 84%,transparent);border:1px solid var(--line);border-radius:calc(var(--radius) + 6px);padding:40px 44px;box-shadow:0 18px 50px rgba(0,0,0,0.18)}
body:has(.motion-bg) main>section:first-child>.wrap{background:color-mix(in srgb,var(--bg) 76%,transparent);border-top:2px solid #C9A227}
body:has(.motion-bg) footer.site{padding:26px 0 70px}
@media (max-width:760px){body:has(.motion-bg) section>.wrap,body:has(.motion-bg) footer.site>.wrap{padding:28px 20px;margin:0 12px}.motion-bg .motion-cap{display:none}}
@media (prefers-reduced-motion:reduce){.motion-bg canvas{opacity:0.9}}

/* Menu + area scene icons 2026-12-29: small inline icons beside menu
   items (no dock underneath); animated scene chips derived script-free
   from style-pack Qwen scenes connect text blocks between sections. */
.mi{display:inline-flex;vertical-align:-3px;margin-right:6px;color:var(--accent)}
.mi svg{width:15px;height:15px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round;transition:transform .18s ease}
nav.main a:hover .mi svg,nav.main summary:hover .mi svg{transform:scale(1.22) rotate(-4deg)}
nav.main a[aria-current="page"]{color:var(--accent);font-weight:700}
.area-scene{display:inline-flex;align-items:center;gap:10px;margin:0 0 18px;padding:6px 14px 6px 6px;border:1px solid var(--line);border-radius:999px;background:var(--surface);font-family:var(--font-mono);font-size:11px;letter-spacing:.14em;text-transform:uppercase}
.area-scene svg{width:64px;height:36px;border-radius:999px;display:block}
.scene-bridge{position:relative;z-index:1;display:flex;align-items:center;gap:12px;max-width:1180px;margin:-8px auto;padding:0 20px;pointer-events:none}
.scene-bridge .rail{flex:1;height:2px;background:linear-gradient(90deg,transparent,var(--accent),transparent);opacity:.55}
.scene-bridge svg{width:86px;height:44px;border:1px solid var(--line);border-radius:999px;background:var(--surface);flex:none}
.sc-flow{stroke-dasharray:7 6;animation:scdash 2.6s linear infinite}
.sc-dot{animation:scfall 3.4s ease-in-out infinite}
.sc-dot2{animation:scfall 4.6s ease-in-out -1.7s infinite}
.sc-sway{transform-origin:50% 100%;animation:scsway 3.8s ease-in-out infinite}
.sc-pulse{animation:scpulse 2.8s ease-in-out infinite}
@keyframes scdash{to{stroke-dashoffset:-52}}
@keyframes scfall{0%,100%{transform:translateY(-2px);opacity:.35}50%{transform:translateY(5px);opacity:1}}
@keyframes scsway{0%,100%{transform:rotate(-3deg)}50%{transform:rotate(3deg)}}
@keyframes scpulse{0%,100%{opacity:.45}50%{opacity:1}}
@media (max-width:760px){.scene-bridge svg{width:64px;height:34px}.area-scene svg{width:52px;height:30px}}
@media (prefers-reduced-motion:reduce){.mi svg{transition:none}.sc-flow,.sc-dot,.sc-dot2,.sc-sway,.sc-pulse{animation:none}nav.main a:hover .mi svg{transform:none}}

/* Qwen clear-overlay scenes 2026-12-29 (style pack v5): the three core
   reality images are bounded scene cards, NOT full-page backgrounds.
   Transparent SVG overlay sits over the image; one tiny full-phase
   animation at a time; environment audio only after a user gesture.
   Reality filtering recolors overlay + tints/filters the image. */
.scene-section{padding:34px 0 8px;border-bottom:none}
.scene-card{border:1px solid var(--line);border-radius:calc(var(--radius) + 6px);background:var(--bg);color:var(--fg);padding:14px;box-shadow:0 14px 36px rgba(0,0,0,.12)}
.reality-stage{position:relative;overflow:hidden;isolation:isolate;border-radius:var(--radius);height:clamp(220px,38vh,340px);background:transparent}
.reality-stage>.reality-bg{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0;filter:var(--reality-bg-filter,none);transition:filter .45s ease}
.reality-stage::after{content:"";position:absolute;inset:0;z-index:1;background:var(--accent,#FF4D00);mix-blend-mode:soft-light;opacity:var(--reality-tint-opacity,.14);pointer-events:none;transition:background .45s ease,opacity .45s ease}
.reality-stage>.qwen-overlay{position:absolute;inset:0;z-index:2;width:100%;height:100%;background:transparent!important}
.qwen-overlay{display:block;background:transparent!important;cursor:pointer;touch-action:manipulation;outline:none;--field-a:#FF4D00;--field-b:#F6F5F0;--accent:#FF4D00;--surface:#FCFBF8;--line:#D8D4C8;--ink:#0A0A0A}
.qwen-overlay:focus-visible{outline:2px solid var(--accent);outline-offset:-2px}
.qwen-overlay .field-a{fill:var(--field-a)}.qwen-overlay .field-b{fill:var(--field-b)}.qwen-overlay .accent-fill{fill:var(--accent)}.qwen-overlay .pop-fill{fill:var(--ink)}
.qwen-overlay .disc{opacity:.92;stroke:var(--line);stroke-width:1.4}
.qwen-overlay .glyph-line{fill:none;stroke:var(--field-a);stroke-width:3;stroke-linecap:round;stroke-linejoin:round}.qwen-overlay .glyph-line.thick{stroke-width:5}
.qwen-overlay .check{fill:none;stroke:var(--field-b);stroke-width:3;stroke-linecap:round;stroke-linejoin:round}
.qwen-overlay .highlight{fill:var(--surface);opacity:0}
.qwen-overlay .phase-ring{fill:none;stroke:var(--accent);stroke-width:2;stroke-dasharray:5 7;opacity:0}
.qwen-overlay .singular-trail{fill:none;stroke:var(--accent);stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round;opacity:0}
.qwen-overlay .flavor-line{fill:none;stroke:var(--accent);stroke-width:3.4;stroke-linecap:round;stroke-linejoin:round}.qwen-overlay .flavor-line.thick{stroke-width:5}
.qwen-overlay .flavor-shape{fill:var(--surface);stroke:var(--accent);stroke-width:2.4}.qwen-overlay .ink-shape{fill:var(--ink)}
.qwen-overlay .singular-animation{filter:drop-shadow(0 2px 3px rgba(0,0,0,.20));pointer-events:none}
.scene-meta{display:flex;gap:16px;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;padding:14px 4px 4px}
.scene-meta h2{margin:0;font-size:clamp(24px,3vw,34px)}
.scene-flavors{font-family:var(--font-mono);font-size:12.5px;margin:6px 0 2px;opacity:.85}
.scene-controls{display:flex;gap:10px;flex-wrap:wrap}
.scene-controls .btn{padding:10px 18px;font-size:13px;cursor:pointer;background:var(--bg);color:var(--fg)}
.scene-controls .btn[aria-pressed="true"]{background:var(--fg);color:var(--bg);border-color:var(--fg)}
@media (max-width:760px){.reality-stage{height:230px}.scene-meta{align-items:flex-start}}
@media (prefers-reduced-motion:reduce){.qwen-overlay .singular-trail{display:none}.reality-stage>.reality-bg{transition:none}}
[data-ah-reality="minimalist"]{--field-a:#FF4D00;--field-b:#F6F5F0;--accent:#FF4D00;--surface:#FCFBF8;--line:#D8D4C8;--ink:#0A0A0A;--reality-bg-filter:sepia(.08) saturate(.92) contrast(1.02);--reality-tint-opacity:.10;}
[data-ah-reality="minimalist"] .qwen-overlay{--field-a:#FF4D00;--field-b:#F6F5F0;--accent:#FF4D00;--surface:#FCFBF8;--line:#D8D4C8;--ink:#0A0A0A;}
[data-ah-reality="maximalist"]{--field-a:#FF4D00;--field-b:#FFF7E8;--accent:#FF4D00;--surface:#FFEAD9;--line:#FFB98A;--ink:#1A0E00;--reality-bg-filter:saturate(1.35) contrast(1.08);--reality-tint-opacity:.18;}
[data-ah-reality="maximalist"] .qwen-overlay{--field-a:#FF4D00;--field-b:#FFF7E8;--accent:#FF4D00;--surface:#FFEAD9;--line:#FFB98A;--ink:#1A0E00;}
[data-ah-reality="brutalist"]{--field-a:#FF4D00;--field-b:#F2F2F2;--accent:#FF4D00;--surface:#FFFFFF;--line:#0A0A0A;--ink:#0A0A0A;--reality-bg-filter:grayscale(.82) contrast(1.28);--reality-tint-opacity:.08;}
[data-ah-reality="brutalist"] .qwen-overlay{--field-a:#FF4D00;--field-b:#F2F2F2;--accent:#FF4D00;--surface:#FFFFFF;--line:#0A0A0A;--ink:#0A0A0A;}
[data-ah-reality="glassmorphism"]{--field-a:#5B5BD6;--field-b:#E8E9F0;--accent:#5B5BD6;--surface:rgba(255,255,255,0.55);--line:rgba(20,22,31,0.18);--ink:#14161F;--reality-bg-filter:saturate(.82) brightness(1.08) contrast(.96);--reality-tint-opacity:.16;}
[data-ah-reality="glassmorphism"] .qwen-overlay{--field-a:#5B5BD6;--field-b:#E8E9F0;--accent:#5B5BD6;--surface:rgba(255,255,255,0.55);--line:rgba(20,22,31,0.18);--ink:#14161F;}
[data-ah-reality="neumorphism"]{--field-a:#8A6D3B;--field-b:#EDECE8;--accent:#8A6D3B;--surface:#EDECE8;--line:#D8D5CC;--ink:#2A2A26;--reality-bg-filter:saturate(.62) brightness(1.05) contrast(.92);--reality-tint-opacity:.10;}
[data-ah-reality="neumorphism"] .qwen-overlay{--field-a:#8A6D3B;--field-b:#EDECE8;--accent:#8A6D3B;--surface:#EDECE8;--line:#D8D5CC;--ink:#2A2A26;}
[data-ah-reality="retro"]{--field-a:#D97706;--field-b:#F5E9C9;--accent:#D97706;--surface:#FFF3D6;--line:#C9AE6A;--ink:#26200F;--reality-bg-filter:sepia(.45) saturate(1.08) contrast(1.02);--reality-tint-opacity:.18;}
[data-ah-reality="retro"] .qwen-overlay{--field-a:#D97706;--field-b:#F5E9C9;--accent:#D97706;--surface:#FFF3D6;--line:#C9AE6A;--ink:#26200F;}
[data-ah-reality="tumblr"]{--field-a:#C46A4A;--field-b:#FDF6EC;--accent:#C46A4A;--surface:#FFFFFF;--line:#E3D5C0;--ink:#33302A;--reality-bg-filter:sepia(.26) saturate(.94) brightness(1.04);--reality-tint-opacity:.14;}
[data-ah-reality="tumblr"] .qwen-overlay{--field-a:#C46A4A;--field-b:#FDF6EC;--accent:#C46A4A;--surface:#FFFFFF;--line:#E3D5C0;--ink:#33302A;}
[data-ah-reality="alternative"]{--field-a:#B8FF00;--field-b:#101010;--accent:#B8FF00;--surface:#1A1A16;--line:#33332C;--ink:#EDECE8;--reality-bg-filter:contrast(1.22) saturate(.78) hue-rotate(28deg);--reality-tint-opacity:.20;}
[data-ah-reality="alternative"] .qwen-overlay{--field-a:#B8FF00;--field-b:#101010;--accent:#B8FF00;--surface:#1A1A16;--line:#33332C;--ink:#EDECE8;}
[data-ah-reality="americana"]{--field-a:#B8860B;--field-b:#F8F6F0;--accent:#B8860B;--surface:#FFFFFF;--line:#D9CFB4;--ink:#1E2430;--reality-bg-filter:sepia(.20) saturate(.92) contrast(1.04);--reality-tint-opacity:.14;}
[data-ah-reality="americana"] .qwen-overlay{--field-a:#B8860B;--field-b:#F8F6F0;--accent:#B8860B;--surface:#FFFFFF;--line:#D9CFB4;--ink:#1E2430;}
[data-ah-reality="coquette"]{--field-a:#D6336C;--field-b:#FFEAF2;--accent:#D6336C;--surface:#FFF5F9;--line:#F3C2D4;--ink:#33141F;--reality-bg-filter:hue-rotate(-16deg) saturate(1.14) brightness(1.06);--reality-tint-opacity:.18;}
[data-ah-reality="coquette"] .qwen-overlay{--field-a:#D6336C;--field-b:#FFEAF2;--accent:#D6336C;--surface:#FFF5F9;--line:#F3C2D4;--ink:#33141F;}
[data-ah-reality="eurotrash"]{--field-a:#00FFFF;--field-b:#0C0C0B;--accent:#00FFFF;--surface:#171716;--line:#333330;--ink:#F2F2F2;--reality-bg-filter:hue-rotate(142deg) saturate(1.38) contrast(1.16);--reality-tint-opacity:.20;}
[data-ah-reality="eurotrash"] .qwen-overlay{--field-a:#00FFFF;--field-b:#0C0C0B;--accent:#00FFFF;--surface:#171716;--line:#333330;--ink:#F2F2F2;}
[data-ah-reality="glitter"]{--field-a:#FF00FF;--field-b:#0A0A0A;--accent:#FF00FF;--surface:#181018;--line:#3A2438;--ink:#FFF7FB;--reality-bg-filter:hue-rotate(252deg) saturate(1.48) contrast(1.10);--reality-tint-opacity:.22;}
[data-ah-reality="glitter"] .qwen-overlay{--field-a:#FF00FF;--field-b:#0A0A0A;--accent:#FF00FF;--surface:#181018;--line:#3A2438;--ink:#FFF7FB;}
[data-ah-reality="hyperpop"]{--field-a:#65A300;--field-b:#F4FFE8;--accent:#65A300;--surface:#FFFFFF;--line:#CBE8A6;--ink:#0F1A00;--reality-bg-filter:hue-rotate(52deg) saturate(1.42) contrast(1.06);--reality-tint-opacity:.20;}
[data-ah-reality="hyperpop"] .qwen-overlay{--field-a:#65A300;--field-b:#F4FFE8;--accent:#65A300;--surface:#FFFFFF;--line:#CBE8A6;--ink:#0F1A00;}
[data-ah-reality="punk"]{--field-a:#FF4D00;--field-b:#FFFFFF;--accent:#FF4D00;--surface:#FFFFFF;--line:#000000;--ink:#000000;--reality-bg-filter:grayscale(.38) contrast(1.32) saturate(1.12);--reality-tint-opacity:.12;}
[data-ah-reality="punk"] .qwen-overlay{--field-a:#FF4D00;--field-b:#FFFFFF;--accent:#FF4D00;--surface:#FFFFFF;--line:#000000;--ink:#000000;}
[data-ah-reality="regional-gothic"]{--field-a:#D97706;--field-b:#1A1A16;--accent:#D97706;--surface:#22221C;--line:#454338;--ink:#E7E0C6;--reality-bg-filter:sepia(.34) brightness(.84) contrast(1.12) saturate(.82);--reality-tint-opacity:.18;}
[data-ah-reality="regional-gothic"] .qwen-overlay{--field-a:#D97706;--field-b:#1A1A16;--accent:#D97706;--surface:#22221C;--line:#454338;--ink:#E7E0C6;}
[data-ah-reality="soundcloud"]{--field-a:#B26BFF;--field-b:#12081F;--accent:#B26BFF;--surface:#1D1030;--line:#3B2757;--ink:#F1E9FF;--reality-bg-filter:hue-rotate(232deg) saturate(1.24) brightness(.92) contrast(1.08);--reality-tint-opacity:.22;}
[data-ah-reality="soundcloud"] .qwen-overlay{--field-a:#B26BFF;--field-b:#12081F;--accent:#B26BFF;--surface:#1D1030;--line:#3B2757;--ink:#F1E9FF;}
[data-ah-reality="y2k"]{--field-a:#FF4D00;--field-b:#D9E6FF;--accent:#FF4D00;--surface:rgba(255,255,255,0.75);--line:#9DB8EA;--ink:#0B1E4B;--reality-bg-filter:hue-rotate(178deg) saturate(1.18) brightness(1.05);--reality-tint-opacity:.18;}
[data-ah-reality="y2k"] .qwen-overlay{--field-a:#FF4D00;--field-b:#D9E6FF;--accent:#FF4D00;--surface:rgba(255,255,255,0.75);--line:#9DB8EA;--ink:#0B1E4B;}
[data-ah-reality="templeos"]{--field-a:#FFFFFF;--field-b:#000000;--accent:#FFFFFF;--surface:#000000;--line:#FFFFFF;--ink:#FFFFFF;--reality-bg-filter:grayscale(1) contrast(1.42) brightness(.92);--reality-tint-opacity:.06;}
[data-ah-reality="templeos"] .qwen-overlay{--field-a:#FFFFFF;--field-b:#000000;--accent:#FFFFFF;--surface:#000000;--line:#FFFFFF;--ink:#FFFFFF;}
[data-ah-reality="lava-snow"]{--field-a:#FF4A1C;--field-b:#14070B;--accent:#FF4A1C;--surface:#221016;--line:#5A211B;--ink:#F2F5FC;--reality-bg-filter:hue-rotate(-14deg) saturate(1.24) contrast(1.13) brightness(.94);--reality-tint-opacity:.20;}
[data-ah-reality="lava-snow"] .qwen-overlay{--field-a:#FF4A1C;--field-b:#14070B;--accent:#FF4A1C;--surface:#221016;--line:#5A211B;--ink:#F2F5FC;}
[data-ah-reality="desert-snow"]{--field-a:#B45F24;--field-b:#F4F6F8;--accent:#B45F24;--surface:#FFFFFF;--line:#D8C3A8;--ink:#3A1E0C;--reality-bg-filter:sepia(.30) saturate(1.04) brightness(1.04) contrast(1.02);--reality-tint-opacity:.16;}
[data-ah-reality="desert-snow"] .qwen-overlay{--field-a:#B45F24;--field-b:#F4F6F8;--accent:#B45F24;--surface:#FFFFFF;--line:#D8C3A8;--ink:#3A1E0C;}
[data-ah-reality="thundercloud-wheat"]{--field-a:#2456B8;--field-b:#DFE9F5;--accent:#2456B8;--surface:#F4F8FD;--line:#A9C2E4;--ink:#14306E;--reality-bg-filter:saturate(1.13) contrast(1.06) hue-rotate(-6deg);--reality-tint-opacity:.16;}
[data-ah-reality="thundercloud-wheat"] .qwen-overlay{--field-a:#2456B8;--field-b:#DFE9F5;--accent:#2456B8;--surface:#F4F8FD;--line:#A9C2E4;--ink:#14306E;}

/* v4 cleanup 2026-12-29: Lab board, video cards, tool frame, flags */
.flag{display:inline-block;border:1px solid var(--accent);color:var(--accent);border-radius:999px;padding:1px 8px;font-family:var(--font-mono);font-size:11px;white-space:nowrap}
.lab-card .thought-video,.lab-card .thought-poster{width:100%;aspect-ratio:16/9;object-fit:cover;border:1px solid var(--line);border-radius:calc(var(--radius) - 4px);background:#000;margin-bottom:14px;display:block}
.lab-group-head{grid-column:1/-1;font-family:var(--font-mono);font-size:12px;letter-spacing:.14em;text-transform:uppercase;opacity:.7;border-top:1px solid var(--line);padding-top:14px}
.tool-frame{width:100%;height:min(920px,88vh);border:1px solid var(--line);border-radius:var(--radius);background:#070b14}
@media (max-width:760px){.tool-frame{height:78vh}}

/* Scroll realities + footer area icons + full-screen scene 2026-12-29e/h */
body{transition:background-color .65s ease,color .65s ease}
header.site{background:var(--bg);background:color-mix(in srgb,var(--bg) 88%,transparent);backdrop-filter:blur(10px)}
.scene-bg{position:fixed;inset:-14% 0;z-index:0;pointer-events:none;overflow:hidden;opacity:.17;will-change:transform}
.scene-bg .reality-bg{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;filter:var(--reality-bg-filter,none);transition:filter .65s ease}
.scene-bg::after{content:"";position:absolute;inset:0;background:var(--accent);mix-blend-mode:soft-light;opacity:calc(var(--reality-tint-opacity,.16) + .22);transition:background-color .65s ease}
.scene-bg .qwen-overlay{position:absolute;inset:0;width:100%;height:100%}
main,footer.site{position:relative;z-index:1}
main>section{border-bottom:none;padding:26px 0}
main>section>.wrap,footer.site>.wrap{background:var(--bg);background:color-mix(in srgb,var(--bg) 87%,transparent);border:1px solid var(--line);border-radius:calc(var(--radius) + 6px);padding:38px 42px;box-shadow:0 18px 50px rgba(0,0,0,.14);transition:background-color .65s ease,border-color .65s ease}
.card,.tile,.btn,.chip{transition:background-color .65s ease,color .65s ease,border-color .65s ease}
@media (max-width:760px){main>section>.wrap,footer.site>.wrap{padding:26px 18px;margin:0 10px}.scene-bg{opacity:.13}}
#brand-logo,.hero-logo{filter:grayscale(1) contrast(1.12) drop-shadow(0 0 7px var(--accent));transition:filter .65s ease}
.footer-icons{display:flex;gap:8px;flex-wrap:wrap;padding:14px 0 4px}
.crumb-icon{display:inline-flex;align-items:center;gap:7px;padding:7px 12px;border:1.5px solid var(--fg);border-radius:8px;background:var(--fg);color:var(--bg)!important;text-decoration:none;font-family:var(--font-mono);font-size:12px;transition:background-color .18s ease,color .18s ease,transform .18s ease}
.crumb-icon svg{width:17px;height:17px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}
.crumb-icon:hover,.crumb-icon:focus-visible,.crumb-icon:active,.crumb-icon[aria-current="page"]{background:var(--bg);color:var(--fg)!important;transform:translateY(-1px)}
.card-icon{display:inline-flex;align-items:center;gap:6px;margin:0 0 10px;padding:5px 10px;border:1.5px solid var(--fg);border-radius:7px;background:var(--fg);color:var(--bg)!important;text-decoration:none;font-family:var(--font-mono);font-size:11px;letter-spacing:.06em;text-transform:uppercase;transition:background-color .18s ease,color .18s ease}
.card-icon svg{width:15px;height:15px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}
.card-icon:hover,.card-icon:focus-visible,.card-icon:active{background:var(--bg);color:var(--fg)!important}
.menu-sound{cursor:pointer;border:1.5px solid var(--fg);background:var(--surface);color:var(--fg);border-radius:999px;padding:7px 13px;font-family:var(--font-mono);font-size:12px}
.menu-sound[aria-pressed="true"]{background:var(--fg);color:var(--bg)}
.icon-btn{display:inline-flex;align-items:center;justify-content:center;width:38px;height:38px;padding:0;border:1.5px solid var(--fg);background:var(--surface);color:var(--fg);border-radius:999px;cursor:pointer;flex:none}
.icon-btn svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}
.icon-btn .slash{display:none;stroke:var(--accent);stroke-width:2.6}
.icon-btn[aria-pressed="false"] .slash{display:block}
.icon-btn[aria-pressed="false"]{opacity:.72}
.icon-btn:hover,.icon-btn:focus-visible{background:var(--fg);color:var(--bg)}
.switcher-icon{display:inline-flex;align-items:center;color:var(--accent)}
.switcher-icon svg{width:21px;height:21px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.wa-btn{cursor:pointer;border:none;font-family:var(--font-mono);font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.scroll-toggle{display:inline-flex;align-items:center;gap:5px;font-size:11px;text-transform:none;letter-spacing:0;cursor:pointer}
#scroll-reality{font-size:11px;opacity:.75;text-transform:none;letter-spacing:0}
dialog.wa-dialog{border:1.5px solid var(--fg);border-radius:calc(var(--radius) + 4px);background:var(--surface);color:var(--fg);max-width:min(520px,92vw);width:520px;padding:26px;box-shadow:0 24px 70px rgba(0,0,0,.35)}
dialog.wa-dialog::backdrop{background:rgba(0,0,0,.55)}
.wa-dialog h2{font-size:28px}
.wa-dialog label{display:block;font-family:var(--font-mono);font-size:12px;text-transform:uppercase;letter-spacing:.08em;margin:14px 0 5px}
.wa-dialog input,.wa-dialog textarea,.wa-dialog select{width:100%;padding:11px 13px;border:1px solid var(--line);border-radius:10px;background:var(--bg);color:var(--fg);font:inherit;font-size:15px}
.wa-dialog .row{display:flex;gap:10px;flex-wrap:wrap;margin-top:20px}
.wa-dialog button{cursor:pointer}
.btn.primary,.wa-btn{color:var(--bg)!important}
.btn{display:inline-flex;align-items:center;gap:8px;cursor:pointer}
.btn svg,.btn-icon svg{width:17px;height:17px;flex:none;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round;transition:transform .18s ease}
.btn:hover svg,.btn:focus-visible svg{transform:scale(1.15) rotate(-3deg)}
.btn .btn-icon{display:inline-flex}
a.more{display:inline-flex;align-items:center;gap:6px}
a.more svg{width:15px;height:15px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}
.sb-chip{display:inline-flex;align-items:center;gap:6px}
.sb-chip svg{width:14px;height:14px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}
.contact-cluster{display:inline-flex;align-items:center;gap:8px}
.contact-cluster .contact-word{color:var(--fg);text-decoration:none}
.contact-cluster .contact-word:hover{color:var(--accent)}
.menu-icon-btn{display:inline-flex;align-items:center;justify-content:center;width:38px;height:38px;padding:0;border:1.5px solid var(--fg);background:var(--surface);color:var(--fg)!important;border-radius:999px;cursor:pointer;flex:none;text-decoration:none}
.menu-icon-btn svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round;transition:transform .18s ease}
.menu-icon-btn:hover,.menu-icon-btn:focus-visible{background:var(--fg);color:var(--bg)!important}
.menu-icon-btn:hover svg{transform:scale(1.14) rotate(-3deg)}
.menu-icon-btn.wa-icon-btn{background:var(--accent);border-color:var(--accent);color:var(--bg)!important}
.menu-icon-btn.wa-icon-btn:hover,.menu-icon-btn.wa-icon-btn:focus-visible{background:var(--fg);color:var(--bg)!important}
.switcher{gap:6px}
@media (prefers-reduced-motion:reduce){.btn svg,.menu-icon-btn svg{transition:none}.btn:hover svg,.menu-icon-btn:hover svg{transform:none}}
@media (max-width:760px){#scroll-reality{display:none}.footer-icons{flex-wrap:nowrap;overflow-x:auto;padding-bottom:10px}.crumb-icon{flex:none}.switcher{flex-wrap:wrap}}
@media (prefers-reduced-motion:reduce){body,.card,.tile,main>section>.wrap{transition:none}.scene-bg{transform:none!important}.crumb-icon:hover{transform:none}}
"##;

const APP_JS: &str = r##"
// Authentic Human — style switcher ("Switch Reality")
// Theme choice persists in localStorage only. Pressing "s" cycles realities.
(function () {
  var THEME_KEY = "ah-theme";
  var link = document.getElementById("theme-css");
  var select = document.getElementById("theme-select");
  // Per-reality logos from the user's original artwork (chroma-keyed PNGs in
  // assets/logo/). Fallback: theme HEAD -> theme AH -> Minimalist HEAD.
  // retro: no live logo (the two retro artworks embed pre-2018 dates and are
  // archive-only). eurotrash/templeos: no logo supplied.
  var LOGOS = {
    "minimalist": {"head": "logo-minimalist-head.webp", "ah": "logo-minimalist-ah.webp"},
    "maximalist": {"head": "logo-maximalist-head.webp", "ah": "logo-maximalist-ah.webp"},
    "brutalist": {"head": "logo-brutalist-head.webp", "ah": "logo-brutalist-ah.webp"},
    "glassmorphism": {"head": "logo-glassmorphism-head.webp"},
    "neumorphism": {"head": "logo-neumorphism-head.webp", "ah": "logo-neumorphism-ah.webp"},
    "tumblr": {"head": "logo-tumblr-head.webp"},
    "alternative": {"head": "logo-alternative-head.webp", "ah": "logo-alternative-ah.webp"},
    "americana": {"head": "logo-americana-head.webp", "ah": "logo-americana-ah.webp"},
    "coquette": {"head": "logo-coquette-head.webp", "ah": "logo-coquette-ah.webp"},
    "glitter": {"head": "logo-glitter-head.webp", "ah": "logo-glitter-ah.webp"},
    "hyperpop": {"ah": "logo-hyperpop-ah.webp"},
    "punk": {"head": "logo-punk-head.webp", "ah": "logo-punk-ah.webp"},
    "regional-gothic": {"ah": "logo-regional-gothic-ah.webp"},
    "soundcloud": {"head": "logo-soundcloud-head.webp", "ah": "logo-soundcloud-ah.webp"},
    "y2k": {"ah": "logo-y2k-ah.png"}
  };
  var DEFAULT_LOGO = "logo-minimalist-head.webp";
  function swapLogo(slug) {
    var entry = LOGOS[slug] || {};
    var file = entry.head || entry.ah || DEFAULT_LOGO;
    var src = base() + "assets/logo/" + file;
    var brand = document.getElementById("brand-logo");
    if (brand) brand.setAttribute("src", src);
    var hero = document.getElementById("hero-logo");
    if (hero) hero.setAttribute("src", src);
  }
  function base() {
    return link.getAttribute("data-base") || "";
  }
  function slugs() {
    if (!select) return [];
    var out = [];
    for (var i = 0; i < select.options.length; i++) out.push(select.options[i].value);
    return out;
  }
  function apply(slug) {
    if (!slug) return;
    link.setAttribute("href", base() + "assets/themes/" + slug + ".css?v=20261229f");
    document.documentElement.setAttribute("data-theme", slug);
    document.documentElement.setAttribute("data-ah-reality", slug);
    var sb=document.querySelector(".scene-bg"); if(sb)sb.setAttribute("data-ah-reality",slug);
    swapLogo(slug);
    try { localStorage.setItem(THEME_KEY, slug); } catch (e) {}
    if (select) select.value = slug;
  }
  var saved = null;
  try { saved = localStorage.getItem(THEME_KEY); } catch (e) {}
  if (saved && slugs().indexOf(saved) >= 0) apply(saved);
  if (select) {
    select.addEventListener("change", function () { apply(select.value); });
  }
  // Menu active state (small inline icons, no dock)
  var navLinks=document.querySelectorAll("nav.main a");
  for(var d=0;d<navLinks.length;d++){try{var u=new URL(navLinks[d].href);if(u.origin===location.origin&&u.pathname!=="/"&&location.pathname.indexOf(u.pathname)===0)navLinks[d].setAttribute("aria-current","page");}catch(e){}}
  // Area scene icons + animated bridges between text blocks.
  // Script-free mini scenes derived from style-pack Qwen SVG scenes
  // (lava/desert/thunder) + organizer ticket; CSS animation only,
  // disabled under prefers-reduced-motion via base.css.
  var SCENES={
    lava:'<svg viewBox="0 0 120 60" aria-hidden="true"><rect width="120" height="60" fill="#17100d"/><path d="M0 38 L34 18 L58 34 L86 14 L120 32 L120 60 L0 60Z" fill="#2b1a12"/><path class="sc-flow" d="M6 52 C34 40 48 48 66 34 C84 22 98 30 116 20" fill="none" stroke="#E63A17" stroke-width="5" stroke-linecap="round"/><circle class="sc-dot" cx="24" cy="14" r="2.4" fill="#fff"/><circle class="sc-dot2" cx="58" cy="10" r="2" fill="#fff"/><circle class="sc-dot" cx="94" cy="16" r="2.6" fill="#fff"/></svg>',
    desert:'<svg viewBox="0 0 120 60" aria-hidden="true"><rect width="120" height="60" fill="#f3e7d3"/><path d="M0 40 C30 22 52 46 82 32 C98 25 110 30 120 26 L120 60 L0 60Z" fill="#A6531D"/><path class="sc-flow" d="M0 42 C30 26 54 48 84 34 C100 27 112 31 120 28" fill="none" stroke="#fff" stroke-width="3"/><circle class="sc-pulse" cx="96" cy="14" r="7" fill="#E8B34B"/><circle class="sc-dot" cx="30" cy="14" r="2.2" fill="#fff"/><circle class="sc-dot2" cx="62" cy="10" r="1.8" fill="#fff"/></svg>',
    thunder:'<svg viewBox="0 0 120 60" aria-hidden="true"><rect width="120" height="60" fill="#dfe8dd"/><ellipse cx="42" cy="20" rx="30" ry="13" fill="#24566B"/><ellipse cx="72" cy="16" rx="24" ry="11" fill="#17394a"/><path class="sc-pulse" d="M58 24 L48 42 L58 42 L50 56 L72 36 L61 36 L68 24Z" fill="#E8B34B"/><g class="sc-sway" stroke="#8a6d1f" stroke-width="2.4" stroke-linecap="round"><path d="M18 60 V42M30 60 V46M96 60 V42M108 60 V47"/></g></svg>',
    organizer:'<svg viewBox="0 0 120 60" aria-hidden="true"><rect width="120" height="60" fill="#111"/><rect y="42" width="120" height="18" fill="#F7F0DF"/><path class="sc-flow" d="M0 42 H120" stroke="#B98A2C" stroke-width="3"/><circle class="sc-pulse" cx="30" cy="21" r="9" fill="none" stroke="#B98A2C" stroke-width="3"/><path d="M52 14h52M52 24h38" stroke="#F7F0DF" stroke-width="4" stroke-linecap="round"/></svg>'
  };
  var path=location.pathname;
  var area=/playbooks|blog|events/.test(path)?["organizer","Organizer / Event"]
    :/lab|observatory|tools|simulation/.test(path)?["desert","Lab / Simulation"]
    :/services|resources|governance/.test(path)?["thunder","Services / Resources"]
    :["lava","Authentic Human"];
  var first=document.querySelector("main > section .wrap");
  if(first&&!first.querySelector(".area-scene")&&!document.querySelector(".scene-bg")){
    var chip=document.createElement("div");chip.className="area-scene";chip.setAttribute("aria-hidden","true");
    chip.innerHTML=SCENES[area[0]]+"<span>"+area[1]+"</span>";
    first.insertBefore(chip,first.firstChild);
  }
  var secs=document.querySelectorAll("main > section");
  for(var i=0;i<secs.length-1;i++){
    var b=document.createElement("div");b.className="scene-bridge";b.setAttribute("aria-hidden","true");
    b.innerHTML='<span class="rail"></span>'+SCENES[area[0]]+'<span class="rail"></span>';
    secs[i].parentNode.insertBefore(b,secs[i].nextSibling);
  }

  // Qwen scene controls: explicit sound toggle + one-animation button.
  // Audio itself starts only inside toggleAudio (user gesture here, or
  // pointerdown/space on the overlay). Labels sync from data-sound.
  function sceneByKind(kind){
    var list=window.AHSingularScenes||[];
    for(var i=0;i<list.length;i++) if(list[i].kind===kind) return list[i];
    return null;
  }
  function syncSceneButtons(){
    document.querySelectorAll("[data-scene-sound]").forEach(function(btn){
      var sc=sceneByKind(btn.getAttribute("data-scene-sound"));
      var on=!!(sc&&sc.enabled);
      btn.textContent=on?"Sound on — stop":"Sound off — start";
      btn.setAttribute("aria-pressed",on?"true":"false");
    });
  }
  document.querySelectorAll("[data-scene-sound]").forEach(function(btn){
    btn.addEventListener("click",function(){
      var sc=sceneByKind(btn.getAttribute("data-scene-sound"));
      if(sc){sc.toggleAudio();syncSceneButtons();}
    });
  });
  document.querySelectorAll("[data-scene-one]").forEach(function(btn){
    btn.addEventListener("click",function(){
      var sc=sceneByKind(btn.getAttribute("data-scene-one"));
      if(sc)sc.spawn({source:"click",at:{x:.5,y:.46}});
    });
  });
  if(document.querySelector(".qwen-overlay")) setInterval(syncSceneButtons,600);
  document.addEventListener("keydown", function (ev) {
    var t = ev.target;
    if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT")) return;
    if (ev.key !== "s" && ev.key !== "S") return;
    if (ev.metaKey || ev.ctrlKey || ev.altKey) return;
    var list = slugs();
    if (!list.length) return;
    var cur = document.documentElement.getAttribute("data-theme") || list[0];
    var next = list[(list.indexOf(cur) + 1) % list.length];
    apply(next);
  });

  // --- 2026-12-29e: icon breadcrumbs, card icons, menu sound,
  // WhatsApp form, parallax scene, scroll reality colors (not fonts)
  var ICONS={
    identify:'<path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6-10-6-10-6z"/><circle cx="12" cy="12" r="3"/>',
    verify:'<path d="M7 5a5 5 0 0 1 10 0v4"/><path d="M5 9a7 7 0 0 1 14 0v3"/><path d="M12 8v6a4 4 0 0 1-1 3"/><path d="M8.5 11.5V15a5 5 0 0 1-1.4 3.6"/><path d="M15.5 11.5V15a6 6 0 0 1-1.8 4.4"/>',
    protect:'<path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/><path d="m9 12 2 2 4-4"/>',
    likeness:'<circle cx="12" cy="12" r="9"/><path d="M10 8.5v7M14 8.5v7"/>',
    lab:'<path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/>',
    playbooks:'<path d="M12 6c-2-1.6-5-2-8-2v14c3 0 6 .4 8 2 2-1.6 5-2 8-2V4c-3 0-6 .4-8 2z"/><path d="M12 6v14"/>',
    governance:'<path d="M12 4v16M6 20h12M12 6H5m7 0h7"/><path d="M5 6l-2.5 6a3.5 3.5 0 0 0 5 0zM19 6l-2.5 6a3.5 3.5 0 0 0 5 0z"/>',
    profile:'<circle cx="12" cy="8" r="4"/><path d="M4 21c1.5-4 5-6 8-6s6.5 2 8 6"/><path d="m15.5 5.5 1.8 1.8 3.2-3.3"/>',
    monetize:'<circle cx="12" cy="12" r="9"/><path d="M12 7v10M15 9.5c-.7-1-4.8-1.2-4.8 1 0 2.8 5.6 1.4 5.6 4 0 2.2-4.1 2-4.8 1"/>',
    story:'<circle cx="12" cy="12" r="9"/><path d="M10 8.5v7l6-3.5z"/>',
    ticket:'<path d="M4 8a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v2a2 2 0 1 0 0 4v2a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-2a2 2 0 1 0 0-4z"/><path d="M14 6v12" stroke-dasharray="2 3"/>',
    tool:'<path d="M14.5 6.5a4 4 0 0 1 5.6-3.6l-3 3 1.4 2.4 3.4-.6a4 4 0 0 1-5.3 4L7 21.2a2 2 0 0 1-2.8-2.8l9.5-9.5a4 4 0 0 1 .8-2.4z"/>'
  };
  var AREAS=[
    [/likeness|oimo|mas\b|avatar|voice/,"likeness","Likeness","services/likeness-agent/"],
    [/identify|identity verification|observatory|detector|provenance/,"identify","Identify","services/resources/identify/"],
    [/protect|watermark|takedown|vault|assetid/,"protect","Protect","services/resources/protect/"],
    [/monetiz|licens|nil\b|revenue/,"monetize","Monetize","services/resources/monetization/"],
    [/governance|ethical|framework|policy/,"governance","Governance","governance/"],
    [/story|creator|musician|influencer/,"story","Story","services/story-factory/"],
    [/simulat|polisim|dbe|flywheel|forecast|scientific/,"lab","Lab","lab/"],
    [/playbook|festival|event|ticket|organizer|patron journey|worldfest|campaign/,"ticket","Playbooks","playbooks/"],
    [/local llm|replace-a-team|private ai|tool/,"tool","Tools","lab/?f=tool"],
    [/internal|client login|profile|account/,"profile","Profile","https://info.authentichuman.co/"],
    [/paper|bearer bond|thought|research|lab|university/,"lab","Lab","lab/"]
  ];
  document.querySelectorAll(".card,.tile").forEach(function(card){
    if(card.querySelector(".card-icon"))return;
    var text=(card.textContent||"").toLowerCase(), hit=null;
    for(var i=0;i<AREAS.length;i++){if(AREAS[i][0].test(text)){hit=AREAS[i];break;}}
    if(!hit)return;
    var a=document.createElement("a");a.className="card-icon";
    a.href=hit[3].indexOf("http")===0?hit[3]:base()+hit[3];
    a.setAttribute("aria-label",hit[2]+" area");
    a.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true">'+ICONS[hit[1]]+'</svg>'+hit[2];
    card.insertBefore(a,card.firstChild);
  });

  ICONS.whatsapp='<path d="M12 3a9 9 0 0 0-7.8 13.5L3 21l4.6-1.2A9 9 0 1 0 12 3z"/><path d="M9 8.5c.3 3.4 3.1 6.2 6.5 6.5l1-2-2.5-1.2-1 .8a6.6 6.6 0 0 1-2.1-2.1l.8-1L10.5 7z"/>';
  ICONS.email='<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 7 9 6 9-6"/>';
  ICONS.book='<path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z"/><path d="M4 19a2 2 0 0 1 2-2h13"/>';
  ICONS.arrow='<path d="M5 12h14M13 6l6 6-6 6"/>';
  ICONS.cancel='<path d="M6 6l12 12M18 6L6 18"/>';
  ICONS.sound='<path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16 9.5a4 4 0 0 1 0 5M18.5 7a7.5 7.5 0 0 1 0 10"/>';
  ICONS.play='<circle cx="12" cy="12" r="9"/><path d="M10 8.5v7l6-3.5z"/>';
  // Icons on buttons wherever they naturally fit (not forced into menu):
  // classify by href/text, prepend once. Menu keeps only its natural icons.
  var BTN_RULES=[
    [/wa\.me|whatsapp/,"whatsapp"],[/mailto:|email|quote/,"email"],
    [/observatory|identify|identity|detector|provenance/,"identify"],
    [/likeness|oimo|avatar|voice/,"likeness"],[/protect|watermark|takedown|assetid/,"protect"],
    [/monetiz|licens|revenue/,"monetize"],[/governance|ethical|framework/,"governance"],
    [/playbook|festival|event|ticket|organizer|campaign/,"ticket"],
    [/story|creator|musician/,"story"],[/paper|bearer bond|thought|read|roundup|calibrate/,"book"],
    [/sound|audio/,"sound"],[/cancel|close/,"cancel"],
    [/tool|lab|simulat|polisim|dbe|forecast|scientific|research|university/,"lab"],
    [/login|profile|account|internal|about/,"profile"],[/verify/,"verify"]
  ];
  document.querySelectorAll(".btn,.sb-chip,a.more,.scene-controls button").forEach(function(el){
    if(el.querySelector("svg"))return;
    var hay=((el.getAttribute("href")||"")+" "+(el.textContent||"")).toLowerCase(),key="arrow";
    for(var i=0;i<BTN_RULES.length;i++){if(BTN_RULES[i][0].test(hay)){key=BTN_RULES[i][1];break;}}
    var span=document.createElement("span");span.className="btn-icon";span.setAttribute("aria-hidden","true");
    span.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true">'+ICONS[key]+'</svg>';
    el.insertBefore(span,el.firstChild);
  });
  // breadcrumb current area (inverse state)
  var crumbKey=/playbooks|blog/.test(path)?"playbooks":/governance|ethical/.test(path)?"governance"
    :/likeness/.test(path)?"likeness":/resources\/protect/.test(path)?"protect"
    :/resources\/identify|observatory/.test(path)?"identify":/lab|tools|thoughts/.test(path)?"lab":null;
  if(crumbKey){var ce=document.querySelector('[data-crumb="'+crumbKey+'"]');if(ce)ce.setAttribute("aria-current","page");}
  // menu sound toggle (scene audio; starts only on this click)
  var sceneBg=document.querySelector(".scene-bg");
  var menuSound=document.getElementById("menu-sound");
  function syncMenuSound(){
    if(!menuSound||!sceneBg)return;
    var sc=sceneByKind(sceneBg.getAttribute("data-kind"));
    var on=!!(sc&&sc.enabled);
    menuSound.setAttribute("aria-pressed",on?"true":"false");
    menuSound.setAttribute("aria-label",on?"Environment sound on — turn off":"Environment sound off — turn on");
    menuSound.title=on?"Environment sound on":"Environment sound off";
  }
  if(menuSound)menuSound.addEventListener("click",function(){
    if(!sceneBg)return;
    var sc=sceneByKind(sceneBg.getAttribute("data-kind"));
    if(sc){sc.toggleAudio();if(sc.enabled)sc.spawn({source:"click",at:{x:.5,y:.46}});syncMenuSound();}
  });
  if(sceneBg)setInterval(syncMenuSound,600);
  // WhatsApp form: every WhatsApp CTA opens it; submit builds the text
  var waDialog=document.getElementById("wa-dialog");
  function openWa(topic){
    if(!waDialog)return;
    var t=document.getElementById("wa-topic");
    if(t&&topic)t.value=topic;
    if(typeof waDialog.showModal==="function")waDialog.showModal();
    var n=document.getElementById("wa-name");if(n)n.focus();
  }
  document.querySelectorAll("[data-wa-open]").forEach(function(b){
    b.addEventListener("click",function(){openWa(document.title.replace(/\s*[—|].*$/,""));});
  });
  document.querySelectorAll('a[href*="wa.me/"]').forEach(function(a){
    a.addEventListener("click",function(ev){
      ev.preventDefault();
      var topic="";
      try{topic=new URL(a.href).searchParams.get("text")||"";}catch(e){}
      openWa(topic||document.title.replace(/\s*[—|].*$/,""));
    });
  });
  var waCancel=document.getElementById("wa-cancel");
  if(waCancel)waCancel.addEventListener("click",function(){if(waDialog)waDialog.close();});
  var waForm=document.getElementById("wa-form");
  if(waForm)waForm.addEventListener("submit",function(ev){
    ev.preventDefault();
    var v=function(id){var el=document.getElementById(id);return el?el.value.trim():"";};
    var lines=["Hi Authentic Human — I'm "+v("wa-name")+"."];
    if(v("wa-about"))lines.push("About me / my project: "+v("wa-about"));
    if(v("wa-topic"))lines.push("Topic: "+v("wa-topic"));
    lines.push("What I want answered: "+v("wa-question"));
    lines.push("(via authentichuman.co "+location.pathname+")");
    window.open("https://wa.me/17134109994?text="+encodeURIComponent(lines.join("\n")),"","_blank");
    if(waDialog)waDialog.close();
  });
  // parallax: scene moves up/down against scroll, very in background
  var reduced=window.matchMedia&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var ticking=false;
  function onScrollFx(){
    if(ticking)return;ticking=true;
    requestAnimationFrame(function(){
      ticking=false;
      var y=window.scrollY||0;
      if(sceneBg&&!reduced)sceneBg.style.transform="translateY("+Math.max(-90,Math.min(90,-y*0.055))+"px)";
      scrollColors(y);
    });
  }
  // scroll reality colors only — fonts/logo file stay with manual reality;
  // grayscale logo recolors via --accent. Manual switcher overrides.
  var PALETTES={"minimalist":["Minimalist","#F6F5F0","#0A0A0A","#FF4D00","#FCFBF8","#D8D4C8"],"lava-snow":["Lava / Snow — Core","#14070B","#F2F5FC","#FF4A1C","#221016","#5A211B"],"desert-snow":["Desert / Snow — Core","#F4F6F8","#3A1E0C","#A6531D","#FFFFFF","#D8C3A8"],"thundercloud-wheat":["Thundercloud / Wheat — Core","#DFE9F5","#14306E","#2456B8","#F4F8FD","#A9C2E4"],"maximalist":["Maximalist","#FFF7E8","#1A0E00","#FF4D00","#FFEAD9","#FFB98A"],"brutalist":["Brutalist","#F2F2F2","#0A0A0A","#FF4D00","#FFFFFF","#0A0A0A"],"glassmorphism":["Glassmorphism","#E8E9F0","#14161F","#5B5BD6","rgba(255,255,255,0.55)","rgba(20,22,31,0.18)"],"neumorphism":["Neumorphism","#EDECE8","#2A2A26","#8A6D3B","#EDECE8","#D8D5CC"],"retro":["Retro","#F5E9C9","#26200F","#D97706","#FFF3D6","#C9AE6A"],"tumblr":["2014 Tumblr","#FDF6EC","#33302A","#C46A4A","#FFFFFF","#E3D5C0"],"alternative":["Alternative","#101010","#EDECE8","#B8FF00","#1A1A16","#33332C"],"americana":["Americana","#F8F6F0","#1E2430","#B8860B","#FFFFFF","#D9CFB4"],"coquette":["Coquette","#FFEAF2","#33141F","#D6336C","#FFF5F9","#F3C2D4"],"eurotrash":["Eurotrash","#0C0C0B","#F2F2F2","#00FFFF","#171716","#333330"],"glitter":["Glitter Graphics","#0A0A0A","#FFF7FB","#FF00FF","#181018","#3A2438"],"hyperpop":["Hyperpop","#F4FFE8","#0F1A00","#65A300","#FFFFFF","#CBE8A6"],"punk":["Punk Derivatives","#FFFFFF","#000000","#FF4D00","#FFFFFF","#000000"],"regional-gothic":["Regional Gothic","#1A1A16","#E7E0C6","#D97706","#22221C","#454338"],"soundcloud":["SoundCloud Rap","#12081F","#F1E9FF","#B26BFF","#1D1030","#3B2757"],"y2k":["Y2K","#D9E6FF","#0B1E4B","#FF4D00","rgba(255,255,255,0.75)","#9DB8EA"],"organizer-event":["Organizer / Event — Universal","#F7F0DF","#161616","#8F6A12","#FFFDF6","#E5D9B8"],"templeos":["TempleOS","#000000","#FFFFFF","#FFFFFF","#000000","#FFFFFF"]};
  var order=slugs().filter(function(x){return PALETTES[x];});
  var manual=false,zone=-1;
  var scrollToggle=document.getElementById("scroll-colors");
  var scrollLabel=document.getElementById("scroll-reality");
  var scrollOn=true; // on by default
  try{
    var pref=localStorage.getItem("ah-scroll-colors");
    if(pref!==null)scrollOn=pref==="1";
    else if(reduced)scrollOn=false;
  }catch(e){}
  function syncScrollToggle(){
    if(!scrollToggle)return;
    scrollToggle.setAttribute("aria-pressed",scrollOn?"true":"false");
    scrollToggle.setAttribute("aria-label",scrollOn?"Scroll reality colors on — turn off":"Scroll reality colors off — turn on");
    scrollToggle.title=scrollOn?"Scroll reality colors on":"Scroll reality colors off";
  }
  syncScrollToggle();
  function clearScrollColors(){
    ["--bg","--fg","--accent","--surface","--line"].forEach(function(k){
      document.documentElement.style.removeProperty(k);});
    if(scrollLabel)scrollLabel.textContent="";
    zone=-1;
  }
  function scrollColors(y){
    if(manual||!scrollOn||!order.length)return;
    var max=Math.max(1,document.documentElement.scrollHeight-window.innerHeight);
    var frac=Math.min(1,Math.max(0,y/max));
    var idx=Math.round(frac*(order.length-1));
    // hysteresis: only switch well inside the neighbouring zone
    if(zone>=0&&idx!==zone){
      var boundary=(Math.min(idx,zone)+0.5)/(order.length-1);
      if(Math.abs(frac-boundary)<0.02)return;
    }
    if(idx===zone)return;
    zone=idx;
    var slug=order[idx],pal=PALETTES[slug],root=document.documentElement;
    root.style.setProperty("--bg",pal[1]);root.style.setProperty("--fg",pal[2]);
    root.style.setProperty("--accent",pal[3]);root.style.setProperty("--surface",pal[4]);
    root.style.setProperty("--line",pal[5]);
    root.setAttribute("data-ah-reality",slug);
    if(sceneBg)sceneBg.setAttribute("data-ah-reality",slug);
    if(scrollLabel)scrollLabel.textContent="· "+pal[0]+" colors";
  }
  if(select)select.addEventListener("change",function(){
    manual=true;clearScrollColors();
    document.documentElement.setAttribute("data-ah-reality",select.value);
  });
  if(scrollToggle)scrollToggle.addEventListener("click",function(){
    scrollOn=!scrollOn;syncScrollToggle();
    try{localStorage.setItem("ah-scroll-colors",scrollOn?"1":"0");}catch(e){}
    if(scrollOn){manual=false;zone=-1;onScrollFx();}
    else clearScrollColors();
  });
  window.addEventListener("scroll",onScrollFx,{passive:true});
  onScrollFx();
})();
"##;

// ---------------------------------------------------------------------------
// Services — 5 pages (content adapted from the user's service handoff;
// research-led platform model is the extra card on the home page)
// ---------------------------------------------------------------------------

struct Service {
    slug: &'static str,
    name: &'static str,
    tag: &'static str,
    title: &'static str,
    meta: &'static str,
    hook: &'static str,
    icp: &'static str,
    pain: &'static str,
    process: &'static [&'static str],
    pricing: &'static [&'static str],
    case: &'static str,
    links: &'static [(&'static str, &'static str)],
    cta: &'static str,
}

const SERVICES: &[Service] = &[
    Service {
        slug: "likeness-agent",
        name: "Likeness Agent — OIMO MAS",
        tag: "Flagship",
        title: "Likeness Agent — Verify, Protect, Monetize Your Face, Voice, Identity",
        meta: "Own your AI avatar. Authentic Human identifies where your likeness is used, protects it with watermark and proof, and monetizes it. Not a $29/mo rental.",
        hook: "Identify. Protect. Monetize. Your likeness, voice and creativity — verifiably yours, earning for you, revocable by you.",
        icp: "Influencers, musicians, filmmakers and podcasters — roughly 10k to 1M followers — who are starting to see deepfakes and clones of themselves.",
        pain: "Your face in an ad you never shot. Your voice cloned on a short-video app. No credit, no pay, no control.",
        process: &[
            "IDENTIFY — we scan the web and social platforms for uses of your face and voice.",
            "PROTECT — C2PA Content Credentials, watermarking and fingerprinting on every output, proof of ownership, and takedown monitoring.",
            "MONETIZE — a custom avatar and voice you actually own, deployed under your control, licensed to others on a revenue share.",
        ],
        pricing: &[
            "Build: from $5k",
            "Care plan: from $500/mo (monitoring, takedowns, updates)",
            "Licensing: 20% revenue share when others license your likeness — you keep 80%",
            "Compare: HeyGen at $29/mo and Synthesia at $19/mo are rentals — the platform owns the avatar. Here, you own it outright.",
        ],
        case: "WorldFest filmmakers: likeness protected and monetized through flix.worldfest.org, with provenance on every deliverable.",
        links: &[("Make a Scene — free SFW preview", "https://opal-flora-opal-forest.grok.me/")],
        cta: "Join the LMA beta",
    },
    Service {
        slug: "local-llm",
        name: "Local LLM — Replace-a-Team",
        tag: "Most requested",
        title: "Local LLM That Replaces Your Coding Team — On-Site, No Data Leak",
        meta: "Open models (Qwen, DeepSeek and peers) running on your own hardware, configured on your workflows. Your data never leaves, and is never trained on.",
        hook: "A private LLM that runs local. No data leaves your building, nothing is trained on your data — and it is watched and updated for you.",
        icp: "Manufacturers, labs and service companies (roughly 50–500 people) with internal development, support or documentation work — and IP they cannot leak to a cloud.",
        pain: "Paying enterprise SaaS rent every month while your documents, code and customer data flow into someone else's cloud models.",
        process: &[
            "Audit — we map the workflows worth automating and the data that must never leave.",
            "Build — open models (Qwen, DeepSeek and peers) served on your hardware, wired to your tools: code, lab notes, grant writing, support.",
            "Configure on your data — retrieval and tools connect the model to your documents. Configured on your data, never trained on it, and it never leaves your site.",
            "Watch — the node reports its health, we monitor it and push model and OS updates. You get a watched system, not a box that rots.",
        ],
        pricing: &[
            "Setup: from $15–40k depending on scope",
            "Care plan: from $2k/mo (monitoring, updates, support)",
            "Runs on your hardware or a node we configure — see the Platform offer on the home page for the smaller watched-node version.",
        ],
        case: "DBE_V0 taxonomy observatory: an autonomous agent running research workflows on local models.",
        links: &[("DBE_V0 — live", "https://pjrny.github.io/DBE_V0/")],
        cta: "Book an architecture call — Houston, TX",
    },
    Service {
        slug: "ethical-framework",
        name: "Ethical AI Framework",
        tag: "Governance",
        title: "Ethical AI Framework — Governance, Not Vibes",
        meta: "AI without governance amplifies risk. Authentic Human builds your governance practice, policy, training and monitoring — NIST AI RMF aligned, WCAG 2.2 AA.",
        hook: "Governance first: a model card, a C2PA policy, an AI disclosure TOS, training for your people, and a human in the loop for every release.",
        icp: "Universities, labs, HR teams and mid-size companies where people already use generative AI every week — with no policy behind it.",
        pain: "Lawsuit risk from unreviewed AI output, likeness misuse, inaccessible tools — and good people leaving because nobody will set a sane policy.",
        process: &[
            "Assess — where AI is already used, what data it touches, where the risk actually sits.",
            "Govern — governance practice built on OrgLogic principles, vendor-neutral evaluation (OAI.co mapping) and the NIST AI RMF: Map, Measure, Manage, Govern.",
            "Document — model card, C2PA provenance policy and an AI disclosure TOS your counsel can actually use (see our own on the Governance page).",
            "Train — your people go from never-users to power users, with monitoring that keeps it true after we leave.",
        ],
        pricing: &[
            "Workshop: from $3k",
            "Oversight: from $2k/mo (policy, audit, training, monitoring)",
        ],
        case: "Our own governance stack is public on the Governance page — C2PA policy, model card, ethics and disclosure TOS. We sell what we run.",
        links: &[],
        cta: "Download the free framework template",
    },
    Service {
        slug: "scientific-simulator",
        name: "Scientific Simulator",
        tag: "Grants",
        title: "Scientific Simulators for Fusion, Quantum, Policy — Forecasting Instability",
        meta: "We wrap your Fortran and Python physics in an AI agent with a dashboard and Monte Carlo runs — and co-write the grant that pays for it.",
        hook: "Fusion, quantum and policy simulations that forecast instability. Real data, real forecasting — not entertainment.",
        icp: "Early-career fusion and quantum researchers, university labs, and political campaigns that need to test decisions before they announce them.",
        pain: "Simulators take months to run and tune by hand. Papers sit in draft. Funding windows (DOE ECRP at $96M, Genesis at $159M) close while you wait.",
        process: &[
            "Bring the science — your existing Fortran/Python models and data stay yours.",
            "Wrap — we build the autonomous agent layer: parameter search, Monte Carlo runs, a dashboard a human can steer.",
            "Forecast — instability and sensitivity results you can publish and defend.",
            "Fund — we help co-write the grant (DOE ECRP and similar) that pays for the next round.",
        ],
        pricing: &[
            "Build: from $10k",
            "Grant co-write included in the engagement",
        ],
        case: "PoliSim-DBE-Game: a political and economic simulator running Monte Carlo policy tests. DBE_V0: the scientific taxonomy observatory behind it.",
        links: &[("DBE_V0 — live", "https://pjrny.github.io/DBE_V0/"), ("Political Economic Simulator — live", "https://poli-eco-sim.kimi.page/"), ("Marketing ROI Simulator — live", "https://www.pjrny.com/marketing-sim-forecast")],
        cta: "Co-write an ECRP grant with us",
    },
    Service {
        slug: "story-factory",
        name: "Story Factory",
        tag: "Content",
        title: "Story Factory — One Idea Into Social, PR, Ebook, Music and Video",
        meta: "One idea becomes six formats: social, PR release, ebook, audiobook, music and poster — with provenance on every asset.",
        hook: "One idea in, a full story package out. The storytelling pillar, productized.",
        icp: "Indie festivals, event organizers and campaigns with one story to tell everywhere — and one person to tell it.",
        pain: "You need ten formats and you have one person. So the story ships in one place and dies there.",
        process: &[
            "Script — we shape the one idea into a tight explainer script.",
            "Produce — an explainer (avatar or narrated) built with our home AI factory: coding and graphics stay in-house.",
            "Multiply — the same idea becomes social clips, a PR release, an ebook, an audiobook, music and a poster.",
            "Sign — every asset carries C2PA Content Credentials, so the story is verifiably yours wherever it travels.",
        ],
        pricing: &[
            "Per story package: from $2k",
            "Includes press-release template and a 60-second explainer script",
        ],
        case: "WorldFest on flix.worldfest.org: independent human stories, streamed free, each one a package instead of a single post.",
        links: &[],
        cta: "Order a story",
    },
];

// ---------------------------------------------------------------------------
// Blogs — 6 niches, hero format (who / hook / problem / losers / approach /
// example / winners / free tools / CTA), adapted from the user's handoff
// ---------------------------------------------------------------------------

struct Blog {
    slug: &'static str,
    niche: &'static str,
    maker: &'static str,
    texture: &'static str,
    hook: &'static str,
    who: &'static str,
    problem: &'static str,
    losers: &'static str,
    approach: &'static str,
    example: &'static str,
    winners: &'static str,
    tools: &'static [(&'static str, &'static str)],
    links: &'static [(&'static str, &'static str)],
    cta: &'static str,
}

const BLOGS: &[Blog] = &[
    Blog {
        slug: "indie-film-festivals",
        niche: "Indie Film Festivals",
        maker: "Authentic Human x WorldFest-Houston",
        texture: "Wheat over thunder — Van Gogh festival poster",
        hook: "You won't believe how many festivals die because subtitling costs more than the prize money.",
        who: "Indie festival directors and curators with under $10k of tech budget, 50–300 films a year, drowning in subtitling costs.",
        problem: "AI dubbing went from roughly $100/min to $0.10/min in 18 months, and audiences now expect localized films. Festivals are still paying 2019 vendor rates — and losing international submissions because of it.",
        losers: "Festivals using burnt-in subtitles and missing the majority of non-English viewers; paying thousands per festival for dubbing; renting a per-film avatar tool and losing the IP; hosting on a generic video platform and keeping no audience data.",
        approach: "Own your pipeline. Open Whisper for transcription, open TTS for dubbing with human QC, poster generation in-house, and host free on flix.worldfest.org under your own branding — keeping IP and audience data.",
        example: "WorldFest: 20 languages of AI subtitles for effectively $0 against a $4k vendor quote — 2 hours instead of 2 weeks. The taxonomy behind it lives free at database.worldfest.org.",
        winners: "Winners get more international submissions (filmmakers love localized screenings), sponsors who love owned data, and an audience that stays — a festival that is global without losing its indie soul.",
        tools: &[
            ("Websites", "flix.worldfest.org, database.worldfest.org, pjrny.com/organizers"),
            ("Apps", "CapCut AI Dub, ElevenLabs Dubbing"),
            ("GitHub", "openai/whisper, coqui-ai/TTS, whisper-diarization"),
            ("AIs", "Whisper large-v3, Coqui XTTS, poster generation"),
            ("Hardware", "Any modern Mac or a home GPU box — $0 extra to start"),
            ("Databases", "Our Indie Film Tools DB (updated weekly)"),
        ],
        links: &[],
        cta: "Want free hosting for your festival? Apply via flix.worldfest.org — or join the LMA beta to monetize filmmaker likeness.",
    },
    Blog {
        slug: "event-organizers",
        niche: "Event Organizers",
        maker: "Authentic Human x Patron Journey",
        texture: "Wheelchair courier over a festival stage — access at full speed",
        hook: "You will want to hear this if you've ever paid to sell your own tickets.",
        who: "Independent organizers running 50–500 person events, losing money per event to ticketing fees.",
        problem: "Ticketing monopolies take a percentage for a QR code, keep your attendee data, and now AI writes everyone's promo copy the same way. Local models can write 100 event descriptions in 10 minutes — in your voice, not the generic one.",
        losers: "Organizers paying percentage fees on every ticket, losing their attendee data to the platform, and running the same listing copy for three years.",
        approach: "pjrny.com/organizers: free ticketing, QR door check-in, organizer dashboard — and you own the data and the email list. Local-LLM promo copy configured on your voice.",
        example: "Atomika Fest and WorldFest run free ticketing with QR check-in and no fees. Before: per-event fees and no data. After: $0 fees and the full attendee list.",
        winners: "Winners keep the fee money on every event, own their list, and can actually retarget the people who came.",
        tools: &[
            ("Websites", "pjrny.com/organizers, authentichuman.co"),
            ("Apps", "QR code check-in, organizer dashboard"),
            ("GitHub", "cal.com, local LLM tooling"),
            ("AIs", "Local open models for promo copy in your voice"),
            ("Hardware", "Repurposed phones as door scanners — offline check-in that syncs later"),
            ("Databases", "Our Event Tools DB"),
        ],
        links: &[("Free ticketing — pjrny.com/organizers", "https://pjrny.com/organizers"), ("Event Simulator — free forecaster", "https://events-patronjourney.message-0ad.workers.dev/forecaster/"), ("What You Actually Keep — all-in pricing calculator (free tool)", "https://pjrny.github.io/authentichuman/thoughts/what-you-actually-keep-mini/")],
        cta: "Create a free event on pjrny.com/organizers, or apply as a partner.",
    },
    Blog {
        slug: "fusion-clean-energy",
        niche: "Fusion / Clean Energy Researchers",
        maker: "Authentic Human x DOE Labs",
        texture: "Lava over snow — fusion core",
        hook: "You will want to hear this if your simulator still runs on Fortran and a prayer.",
        who: "Early-career fusion and quantum researchers, and university labs applying to DOE programs.",
        problem: "DOE put $96M into ECRP and $159M into Genesis for AI + fusion, quantum and chip design. Labs need simulation that runs in days, not months — miss the window and the funding goes to a lab that automated.",
        losers: "Labs with no AI agent layer around their physics code, tuning parameters by hand for months while papers sit in draft.",
        approach: "Build an AI agent that wraps your physics code: autonomous parameter search, Monte Carlo runs, a dashboard a human steers — forecasting, not guesswork.",
        example: "DBE_V0, our taxonomy observatory, models complex systems this way — the same approach behind the Scientific Simulator service.",
        winners: "Winners get funded, publish faster, and walk into the next call with results instead of intentions.",
        tools: &[
            ("Websites", "DBE_V0 — pjrny.github.io/DBE_V0, authentichuman.co/services/scientific-simulator, DOE user facilities"),
            ("Apps", "Simulation dashboards, Monte Carlo runners"),
            ("GitHub", "deepxde, fusion-data tooling"),
            ("AIs", "Local open models for code, lab notes and grant drafts"),
            ("Hardware", "DOE lab access, your own GPU node"),
            ("Databases", "Our Fusion Tools DB"),
        ],
        links: &[("DBE_V0 — live demo", "https://pjrny.github.io/DBE_V0/"), ("FunSearch Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/funsearch-mini/"), ("AlphaEvolve Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphaevolve-mini/"), ("PatternBoost Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/patternboost-mini/"), ("AlphaProof Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphaproof-mini/"), ("Aristotle Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/harmonic-aristotle-mini/"), ("Euclidean Price Lab (Family 379) — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/family-379-euclidean-tensor-prices-mini/"), ("AlphaTensor Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphatensor-mini/"), ("AlphaDev Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphadev-mini/"), ("AlphaGeometry Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphageometry-mini/"), ("Unit-Distance Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/openai-unit-distance-disproof-mini/"), ("Erdos Pipeline Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/erdos-problems-gpt-aristotle-mini/"), ("Ramanujan Machine Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/ramanujan-machine-mini/"), ("Davies Intuition Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/davies-ml-guided-intuition-mini/"), ("Formal Papers Statement-Fidelity Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/formal-papers-paperlib-mini/"), ("Left Solve Statement-Check Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/left-to-solve-mini/"), ("AutoResearch Loop Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/karpathy-autoresearch-mini/"), ("REA Evidence-First Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/rea-reverse-engineer-anything-mini/"), ("Git for Global Law Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/global-law-mini/"), ("ToolUniverse Gate Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/tooluniverse-mini/"), ("AutoSim Programmatic Regression Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/autosim-mini/"), ("ScientistTwo Grader-Circularity Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/scientisttwo-mini/"), ("ScienceClaw DAG Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/scienceclaw-infinite-mini/"), ("Gemini DemoLab Skill Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/gemini-demolab-mini/"), ("AtomisticSkills Skill Composer Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/atomisticskills-mini/")],
        cta: "Co-write a DOE ECRP grant with us — see the Scientific Simulator service.",
    },
    Blog {
        slug: "political-campaigns",
        niche: "Political Campaigns",
        maker: "Authentic Human x PoliSim",
        texture: "A DON'T QUIT sign over the capitol",
        hook: "You will want to hear this if your canvassing list is from 2022.",
        who: "Local candidates and issue organizations in districts of roughly 5k–50k voters.",
        problem: "AI voter modeling and simulation changed campaigning. Campaigns that don't simulate their message against the economy and the district lose close races — sometimes by 2%.",
        losers: "Campaigns running on gut feeling and one message for every voter, with a stale list and no way to test a policy before announcing it.",
        approach: "PoliSim-DBE-Game: run the economic policy sim, forecast instability, and prep against a simulated opponent — with C2PA-verified comms so your media is provably yours.",
        example: "PoliSim tests central-bank rates against inflation and GDP with 10,000-run Monte Carlo simulations — 100 policy combinations tested before one is announced.",
        winners: "Winners announce the policy that already survived simulation, and spend their budget where the model says voters actually move.",
        tools: &[
            ("Websites", "Political Economic Simulator — poli-eco-sim.kimi.page, authentichuman.co (PoliSim project)"),
            ("Apps", "PoliSim game, policy simulator"),
            ("GitHub", "policysimulator"),
            ("AIs", "Local LLM voter personas — run locally, never uploaded"),
            ("Hardware", "A laptop is enough to start"),
            ("Databases", "Our Political Sim DB"),
        ],
        links: &[("Political Economic Simulator — live", "https://poli-eco-sim.kimi.page/")],
        cta: "Request the PoliSim template.",
    },
    Blog {
        slug: "influencers-creators",
        niche: "Influencers, Creators & Musicians",
        maker: "Authentic Human x OIMO MAS",
        texture: "Snow over sand dunes — clone vs real",
        hook: "You will want to hear this if you've seen an ad with 'you' in it that you never shot.",
        who: "Creators with 10k+ followers — and independent musicians and producers, roughly 1k–100k listeners — who are at real risk of deepfakes, unauthorized clones, and platforms owning their face or voice.",
        problem: "Avatar platforms made likeness rentable — but a rented face is a face the platform owns. Meanwhile your actual face is being scaled into ads without you. Musicians got hit first: from Jukebox in 2018 to today's AI music explosion, stems uploaded to random sites train other people's models for free, and voices get cloned with no pay.",
        losers: "Creators renting their face for $29/mo while the platform keeps the avatar, anyone who signed away likeness rights in a ToS they never read, and musicians uploading stems anywhere and signing away voice in the fine print.",
        approach: "OIMO MAS — the Likeness Agent: Identify where your likeness is used, Protect it with C2PA provenance and takedowns, Monetize it on a revenue share you control. For musicians: local stem separation and a voice likeness you own, verified the same way.",
        example: "WorldFest filmmakers already run this protection: verified likeness, provenance on deliverables, licensing instead of leaks. And the founder's Jukebox-era music experiments (2018–2020) drew 1M+ views — Authentic Human exists because that era also proved the rights problem.",
        winners: "Winners earn passive avatar income from a likeness they own and can revoke — and can prove the fakes are fakes. Musicians hold a verified voice that earns while they sleep.",
        tools: &[
            ("Websites", "authentichuman.co/services/likeness-agent"),
            ("Apps", "Face-verification tooling, takedown monitoring, Demucs / Spleeter for local stem separation"),
            ("GitHub", "face-verification projects, C2PA tooling, audiocraft, local RVC voice tooling"),
            ("AIs", "Local avatar builds and local voice models — ownable, not rented"),
            ("Hardware", "A phone scan is enough to start; your studio machine for music — nothing needs to leave it"),
            ("Databases", "Our Likeness Tools DB + Music AI Tools DB"),
        ],
        links: &[],
        cta: "Join the LMA beta — creators and musicians alike.",
    },
    Blog {
        slug: "universities-labs",
        niche: "Universities / Labs",
        maker: "Authentic Human x Patron Journey Labs",
        texture: "Hands opening a portal — simulation and TempleOS simplicity",
        hook: "AI without governance doesn't reduce risk. It amplifies it.",
        who: "Universities, labs and HR teams that need ethical AI their counsel can sign off on.",
        problem: "Most organizations now use generative AI weekly — many daily — with no ethics practice, no model card, and a policy that amounts to 'don't paste PII'. The stakes are lawsuits and lost talent.",
        losers: "Institutions that ban AI instead of governing it, run no training, and discover their exposure in a complaint instead of an audit.",
        approach: "Governance first: an ethical framework and board practice, transparent agent architecture, vendor-neutral evaluation (OAI.co), NIST AI RMF alignment — plus local LLMs on-prem so student and research data never leaks.",
        example: "Our own governance is public — read the C2PA policy, model card and disclosure TOS on the Governance page, and reuse the template.",
        winners: "Winners own their data, train their students on governed tools, and can show counsel a paper trail instead of a promise.",
        tools: &[
            ("Websites", "authentichuman.co/governance, OAI.co"),
            ("Apps", "Governance board tooling, audit logs"),
            ("GitHub", "CIRISAgent, O-SAIF, Ollama, vLLM"),
            ("AIs", "Local open models, on-prem"),
            ("Hardware", "Campus GPU node or a watched local node"),
            ("Databases", "Our Ethical AI Framework DB"),
            ("Interactive", "FunSearch Mini — evolve a bin-packing heuristic yourself, free in Thoughts"),
            ("Interactive", "AlphaEvolve Mini — evolve whole programs yourself, free in Thoughts"),
            ("Interactive", "PatternBoost Mini — learn the pattern, boost the search yourself, free in Thoughts"),
            ("Interactive", "AlphaProof Mini — propose tactics, let the verifier decide yourself, free in Thoughts"),
            ("Interactive", "Aristotle Mini — run Monte Carlo graph search, let the verifier decide yourself, free in Thoughts"),
            ("Interactive", "AlphaTensor Mini — play TensorGame, peel rank-1 slices yourself, free in Thoughts"),
            ("Interactive", "AlphaDev Mini — play AssemblyGame, shave one instruction yourself, free in Thoughts"),
            ("Interactive", "AlphaGeometry Mini — draw the extra line, let logic decide yourself, free in Thoughts"),
            ("Interactive", "Unit-Distance Lab — race the grid against richer fields yourself, free in Thoughts"),
            ("Interactive", "Erdos Pipeline Lab — search #728 triples, check #397 exactly, pass the Lean gate yourself, free in Thoughts"),
        ],
        links: &[("FunSearch Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/funsearch-mini/"), ("AlphaEvolve Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphaevolve-mini/"), ("PatternBoost Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/patternboost-mini/"), ("AlphaProof Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphaproof-mini/"), ("Aristotle Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/harmonic-aristotle-mini/"), ("Euclidean Price Lab (Family 379) — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/family-379-euclidean-tensor-prices-mini/"), ("AlphaTensor Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphatensor-mini/"), ("AlphaDev Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphadev-mini/"), ("AlphaGeometry Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/alphageometry-mini/"), ("Unit-Distance Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/openai-unit-distance-disproof-mini/"), ("Erdos Pipeline Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/erdos-problems-gpt-aristotle-mini/"), ("Ramanujan Machine Mini — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/ramanujan-machine-mini/"), ("Davies Intuition Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/davies-ml-guided-intuition-mini/"), ("Formal Papers Statement-Fidelity Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/formal-papers-paperlib-mini/"), ("Left Solve Statement-Check Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/left-to-solve-mini/"), ("AutoResearch Loop Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/karpathy-autoresearch-mini/"), ("REA Evidence-First Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/rea-reverse-engineer-anything-mini/"), ("Git for Global Law Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/global-law-mini/"), ("ToolUniverse Gate Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/tooluniverse-mini/"), ("AutoSim Programmatic Regression Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/autosim-mini/"), ("ScientistTwo Grader-Circularity Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/scientisttwo-mini/"), ("ScienceClaw DAG Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/scienceclaw-infinite-mini/"), ("Gemini DemoLab Skill Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/gemini-demolab-mini/"), ("AtomisticSkills Skill Composer Lab — free interactive tool", "https://pjrny.github.io/authentichuman/thoughts/atomisticskills-mini/")],
        cta: "Download the free framework template — see the Ethical AI Framework service.",
    },
];

// ---------------------------------------------------------------------------
// Contact CTAs — WhatsApp + templated email (owner instruction 2026-10-27:
// every blog and service page; the message pre-fills what they clicked on)
// ---------------------------------------------------------------------------

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn contact_cta(interest: &str, tag: &str) -> String {
    let wa = url_encode(&format!("Hi Authentic Human — I'm interested in: {}. ", interest));
    let subject = url_encode(&format!("Interested in: {}", interest));
    let body = url_encode(&format!("Hi Authentic Human,\n\nI'm interested in: {}\n\nWhat I want: \n\nMy budget: \n", interest));
    format!(
        r##"<div class="cta-row"><a class="btn primary" href="https://wa.me/17134109994?text={wa}" target="_blank" rel="noopener">WhatsApp us &rarr;</a><a class="btn" href="mailto:message+{tag}@pjrny.com?subject={subject}&amp;body={body}">Email me &rarr;</a></div><p class="texture">Both go straight to the founder. WhatsApp opens a short form — what you want answered, and a little about you. The email opens addressed to message+{tag}@pjrny.com with a template — just add what you want and your budget.</p>"##,
        wa = wa, tag = tag, subject = subject, body = body
    )
}

fn links_row(links: &[(&str, &str)]) -> String {
    if links.is_empty() { return String::new(); }
    let mut s = String::from(r##"<h3>Live / free — go there</h3><div class="cta-row">"##);
    for (label, url) in links {
        // v4: old thoughts/<slug>-mini/ links now land on the one Tool post.
        let rewritten;
        let url = if let Some(rest) = url.strip_prefix("https://pjrny.github.io/authentichuman/thoughts/") {
            if let Some(base) = rest.strip_suffix("-mini/") {
                rewritten = format!("https://pjrny.github.io/authentichuman/tools/{}/", base);
                rewritten.as_str()
            } else { url }
        } else { url };
        s.push_str(&format!(r##"<a class="btn" href="{}" target="_blank" rel="noopener">{} &rarr;</a>"##, url, label));
    }
    s.push_str("</div>");
    s
}

// ---------------------------------------------------------------------------
// Page scaffolding
// ---------------------------------------------------------------------------

fn theme_options() -> String {
    let mut s = String::new();
    for t in THEMES {
        s.push_str(&format!("<option value=\"{}\">{} — {}</option>", t.slug, t.name, t.vibe));
    }
    s
}


// Motion layer 2026-12-27 — WebGL Mandelbrot home background (native
// resolution, continuous escape coloring, adaptive quality governor),
// canvas2d Sierpinski Lab band + home fallback. Geometry is colorless
// (FIELD_A/FIELD_B, after the TempleOS coloring templates); the active
// reality's --a1..a4 / --b1..b4 ramps recolor it via shader uniforms
// with a ~400ms lerp on Switch Reality. Scroll phases Orbit/Bloom/
// Filament/Return sync to sections (hysteresis, reversible); pointer
// physics subtle. Guards: prefers-reduced-motion = one static frame;
// pauses offscreen/hidden; fallback WebGL -> canvas2d -> surface bg.
const MOTION_JS: &str = r##"
(function () {
  var band = document.querySelector(".motion-bg") || document.querySelector(".motion-band");
  if (!band) return;
  var fullBg = band.classList.contains("motion-bg");
  var kind = band.getAttribute("data-motion") || "mandelbrot";
  var reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var hoverOk = !window.matchMedia || window.matchMedia("(hover: hover)").matches;
  var canvas = band.querySelector("canvas");
  if (!canvas) return;
  var cap = band.querySelector(".motion-cap");
  var t0 = performance.now(), running = false, raf = 0, lastFrame = 0;

  // ---- Phase chains per motif (approved mapping spec 2026-12-27)
  var MOTIF_PHASES = {
    mandelbrot: ["Orbit", "Bloom", "Filament", "Return"],
    mobius: ["Loop", "Twist", "One Side", "Check"],
    lorenz: ["Order", "Spiral", "Wing Switch", "Chaos"],
    sierpinski: ["Seed", "Accumulate", "Subdivide", "Reset"],
    horizon: ["Calm", "Wind", "Surge", "Settle"],
    klein: ["Enter", "Loop Through", "Inside-Out", "Enclose"]
  };
  var phaseNames = MOTIF_PHASES[kind] || MOTIF_PHASES.mandelbrot;
  var label = band.getAttribute("data-label") || "Motion field";
  var PHASES = [
    { name: phaseNames[0],    zoom: 1.00, fx: 0.62, fy: 0.50, panx:  0.00, pany:  0.00, off: 0.00, gamma: 0.55, iter: 120 },
    { name: phaseNames[1],    zoom: 1.35, fx: 0.58, fy: 0.50, panx: -0.03, pany:  0.02, off: 0.28, gamma: 0.42, iter: 168 },
    { name: phaseNames[2], zoom: 1.80, fx: 0.66, fy: 0.46, panx: -0.07, pany: -0.02, off: 0.55, gamma: 0.70, iter: 240 },
    { name: phaseNames[3],   zoom: 1.20, fx: 0.50, fy: 0.55, panx:  0.02, pany:  0.03, off: 0.82, gamma: 0.50, iter: 120 }
  ];
  var phaseIdx = 0;
  var phaseCur = { zoom: 1, fx: 0.62, fy: 0.5, panx: 0, pany: 0, off: 0, gamma: 0.55, iter: 120 };
  var sections = [];
  function setPhase(i) {
    if (i === phaseIdx && cap && cap.getAttribute("data-phase")) return;
    phaseIdx = i;
    if (cap) {
      cap.setAttribute("data-phase", String(i + 1));
      cap.innerHTML = label + " &mdash; Phase " +
        (i + 1) + "/4 &middot; " + PHASES[i].name;
    }
    band.setAttribute("data-phase", String(i + 1));
  }
  if (fullBg) {
    setPhase(0);
    var secs = document.querySelectorAll("main > section, footer.site");
    secs.forEach(function (sec, i) {
      var ph = Math.min(3, Math.floor(i * 4 / Math.max(1, secs.length)));
      sec.setAttribute("data-phase-idx", String(ph));
      sections.push({ el: sec, phase: ph });
    });
  }
  // Phase from section crossing viewport centre, with +-2% hysteresis so
  // an edge parked at centre does not flicker. Fully reversible.
  function detectPhase() {
    if (sections.length < 4) { // short page: scroll quartiles are the phases
      var q = Math.min(3, Math.floor(scrollProgress() * 4));
      if (q !== phaseIdx) setPhase(q);
      return;
    }
    var line = window.innerHeight * 0.5, hyst = window.innerHeight * 0.02;
    var cand = 0, candSec = sections[0];
    for (var i = 0; i < sections.length; i++) {
      if (sections[i].el.getBoundingClientRect().top <= line) {
        cand = sections[i].phase; candSec = sections[i];
      }
    }
    if (cand === phaseIdx) return;
    var r = candSec.el.getBoundingClientRect();
    if (cand > phaseIdx && r.top > line - hyst) return;
    if (cand < phaseIdx && r.bottom < line + hyst) return;
    setPhase(cand);
  }

  // ---- Scroll coupling + velocity shimmer
  var scrollTarget = 0, scrollCur = 0, scrollVel = 0, lastScrollT = 0, lastProgress = 0;
  function scrollProgress() {
    var max = document.documentElement.scrollHeight - window.innerHeight;
    return max > 0 ? Math.max(0, Math.min(1, window.scrollY / max)) : 0;
  }
  if (fullBg && !reduced) {
    scrollTarget = scrollCur = lastProgress = scrollProgress();
    window.addEventListener("scroll", function () {
      var now = performance.now(), p = scrollProgress();
      if (lastScrollT) {
        var v = Math.abs(p - lastProgress) / Math.max(1, now - lastScrollT) * 1000;
        scrollVel = scrollVel * 0.7 + v * 0.3;
      }
      lastScrollT = now; lastProgress = p; scrollTarget = p;
    }, { passive: true });
  }

  // ---- Pointer physics (subtle: parallax focus, c-orbit scrub, shimmer)
  var ptr = { x: 0.5, y: 0.5, vx: 0, vy: 0, speed: 0, amt: 0, scrub: 0, pulse: 0, lastT: 0, lastX: 0, lastY: 0 };
  if (fullBg && !reduced && hoverOk) {
    window.addEventListener("pointermove", function (e) {
      var now = performance.now();
      var nx = e.clientX / Math.max(1, window.innerWidth);
      var ny = e.clientY / Math.max(1, window.innerHeight);
      if (ptr.lastT) {
        var dt = Math.max(1, now - ptr.lastT) / 1000;
        var ivx = (e.clientX - ptr.lastX) / dt, ivy = (e.clientY - ptr.lastY) / dt;
        var prevSpeed = ptr.speed;
        ptr.vx += (ivx - ptr.vx) * 0.42;
        ptr.vy += (ivy - ptr.vy) * 0.42;
        ptr.speed = Math.hypot(ptr.vx, ptr.vy);
        var accel = Math.abs(ptr.speed - prevSpeed) / dt;
        if (accel > 5200 && ptr.speed > 650) ptr.pulse = 0.05; // flick
        ptr.scrub += ptr.vx * dt / 340;
        ptr.scrub = Math.max(-0.35, Math.min(0.35, ptr.scrub));
      }
      ptr.x = nx; ptr.y = ny; ptr.amt = 1;
      ptr.lastT = now; ptr.lastX = e.clientX; ptr.lastY = e.clientY;
    }, { passive: true });
    document.addEventListener("pointerleave", function () { ptr.amt = 0; });
  }

  // ---- Reality ramps with ~400ms recolor lerp on switch
  function hexRgb(h) {
    h = (h || "").trim();
    if (h[0] === "#") h = h.slice(1);
    if (h.length === 3) h = h[0]+h[0]+h[1]+h[1]+h[2]+h[2];
    var n = parseInt(h, 16);
    if (isNaN(n) || h.length !== 6) return [128, 128, 128];
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function readRamps() {
    var cs = getComputedStyle(document.documentElement);
    function g(name, fb) { var v = cs.getPropertyValue(name); return hexRgb(v || fb); }
    return {
      a: [g("--a1","#0a0a0a"), g("--a2","#555555"), g("--a3","#ff4d00"), g("--a4","#ffb98a")],
      b: [g("--b1","#d8d4c8"), g("--b2","#e8e4d8"), g("--b3","#f6f5f0"), g("--b4","#ffffff")]
    };
  }
  function cloneRamps(R) {
    return { a: R.a.map(function (c) { return c.slice(); }),
             b: R.b.map(function (c) { return c.slice(); }) };
  }
  var rampCur = readRamps(), rampFrom = cloneRamps(rampCur),
      rampTo = cloneRamps(rampCur), rampT0 = 0;
  function retargetRamps() {
    rampFrom = cloneRamps(rampCur);
    rampTo = readRamps();
    rampT0 = performance.now();
    if (reduced) { rampCur = cloneRamps(rampTo); draw(performance.now()); }
  }
  function updateRamps(now) {
    var t = rampT0 ? Math.min(1, (now - rampT0) / 400) : 1;
    if (t >= 1) { rampCur = cloneRamps(rampTo); return; }
    ["a", "b"].forEach(function (k) {
      for (var i = 0; i < 4; i++)
        for (var j = 0; j < 3; j++)
          rampCur[k][i][j] = rampFrom[k][i][j] + (rampTo[k][i][j] - rampFrom[k][i][j]) * t;
    });
  }
  function mix(c1, c2, t) {
    return [c1[0]+(c2[0]-c1[0])*t, c1[1]+(c2[1]-c1[1])*t, c1[2]+(c2[2]-c1[2])*t];
  }
  function rampAt(ramp, t) {
    t = Math.max(0, Math.min(0.999, t));
    var i = Math.floor(t * 3), f = t * 3 - i;
    return mix(ramp[i], ramp[i + 1], f);
  }

  // ---- Shared state update (frame-rate independent lerps, ~1s settle)
  function updateState(now, dt) {
    if (fullBg && !reduced) detectPhase();
    var kScroll = 1 - Math.exp(-dt * 2.0);
    scrollCur += (scrollTarget - scrollCur) * kScroll;
    if (Math.abs(scrollTarget - scrollCur) < 0.0005) scrollCur = scrollTarget;
    var kPhase = 1 - Math.exp(-dt * 2.2);
    var P = PHASES[phaseIdx];
    ["zoom","fx","fy","panx","pany","off","gamma","iter"].forEach(function (key) {
      phaseCur[key] += (P[key] - phaseCur[key]) * kPhase;
    });
    scrollVel *= Math.exp(-dt * 2.6);
    ptr.amt *= Math.exp(-dt * 0.9);
    if (performance.now() - ptr.lastT > 2000) ptr.amt = 0;
    ptr.scrub *= Math.exp(-dt * 0.5);
    ptr.pulse *= Math.exp(-dt * 2.6);
    ptr.speed *= Math.exp(-dt * 2.6);
    updateRamps(now);
  }
  function shimmer() {
    return Math.min(0.05, scrollVel * 0.02) + ptr.pulse +
           Math.min(0.02, ptr.speed / 700 * 0.02) * ptr.amt;
  }

  // ================= WebGL Mandelbrot (home full-bg) =================
  var gl = null, glProg = null, glU = {}, quality = 0; // 0 high,1 med,2 low
  var QSCALE = [1.0, 0.75, 0.5], QITER = [1.0, 0.67, 0.42];
  var frameEma = 16.7, slowFrames = 0, fastFrames = 0;
  // Six motif shaders, one compiles per page. Shared uniforms/state;
  // geometry colorless, reality ramps supply all color (mapping spec).
  var FRAG_HEAD = [
    "precision highp float;",
    "varying vec2 v_uv;",
    "uniform vec2 u_res; uniform float u_time;",
    "uniform vec3 u_a0,u_a1,u_a2,u_a3,u_b0,u_b1,u_b2,u_b3;",
    "uniform float u_zoom,u_paletteOff,u_gamma,u_iter,u_rot,u_shimmer,u_pointerAmt;",
    "uniform vec2 u_focus,u_pan,u_pointer;",
    "vec3 rampA(float t){ t=clamp(t,0.0,0.999); float x=t*3.0; float i=floor(x); float f=x-i;",
    "  vec3 lo=i<0.5?u_a0:(i<1.5?u_a1:u_a2); vec3 hi=i<0.5?u_a1:(i<1.5?u_a2:u_a3);",
    "  return mix(lo,hi,f); }",
    "vec3 rampB(float t){ t=clamp(t,0.0,0.999); float x=t*3.0; float i=floor(x); float f=x-i;",
    "  vec3 lo=i<0.5?u_b0:(i<1.5?u_b1:u_b2); vec3 hi=i<0.5?u_b1:(i<1.5?u_b2:u_b3);",
    "  return mix(lo,hi,f); }",
    "vec2 qcoord(float aspect){",
    "  vec2 p=(v_uv-0.5)*vec2(aspect,1.0);",
    "  vec2 f=(u_focus-0.5)*vec2(aspect,1.0);",
    "  vec2 q=(p-f)/u_zoom+u_pan;",
    "  float cs=cos(u_rot),sn=sin(u_rot);",
    "  return vec2(q.x*cs-q.y*sn,q.x*sn+q.y*cs); }",
    "vec3 finish(vec3 col,float aspect){",
    "  vec2 pd=(v_uv-u_pointer)*vec2(aspect,1.0);",
    "  col+=rampA(fract(u_paletteOff+0.5))*exp(-dot(pd,pd)*18.0)*0.12*u_pointerAmt;",
    "  return col; }"
  ].join("\n");
  var FRAG_BODY = {
    mandelbrot: [
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 span=vec2(2.1*aspect,2.1);",
      "  vec2 c0=vec2(-0.7,0.0)+(v_uv-0.5)*span;",
      "  vec2 cf=vec2(-0.7,0.0)+(u_focus-0.5)*span;",
      "  vec2 c=cf+(c0-cf)/u_zoom-u_pan*span/u_zoom;",
      "  float cs=cos(u_rot),sn=sin(u_rot); vec2 d=c-cf;",
      "  c=cf+vec2(d.x*cs-d.y*sn,d.x*sn+d.y*cs);",
      "  vec2 z=vec2(0.0); float esc=-1.0;",
      "  for(int i=0;i<320;i++){ if(float(i)>=u_iter) break;",
      "    z=vec2(z.x*z.x-z.y*z.y,z.x*z.y*2.0)+c;",
      "    if(dot(z,z)>4.0){ esc=float(i); break; } }",
      "  vec3 col;",
      "  if(esc<0.0){ col=u_a0; } else {",
      "    float sl=esc+1.0-log(max(1.001,log(length(z))))/log(2.0);",
      "    float v=clamp(sl/u_iter,0.0,1.0);",
      "    float t=fract(pow(v,u_gamma)+u_paletteOff+u_time*0.02+u_shimmer);",
      "    col=rampA(t);",
      "    col=mix(col,rampB(t),smoothstep(0.06,0.0,v)*0.35); }",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n"),
    sierpinski: [
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 q=qcoord(aspect)*1.15;",
      "  vec2 A=vec2(-0.52,-0.30),B=vec2(0.52,-0.30),C=vec2(0.0,0.60);",
      "  vec2 v0=B-A,v1=C-A,v2=q-A;",
      "  float den=v0.x*v1.y-v1.x*v0.y;",
      "  vec3 b=vec3(0.0);",
      "  b.y=(v2.x*v1.y-v1.x*v2.y)/den; b.z=(v0.x*v2.y-v2.x*v0.y)/den;",
      "  b.x=1.0-b.y-b.z;",
      "  vec3 col=rampB(fract(0.75+u_paletteOff*0.3+v_uv.y*0.25));",
      "  if(b.x>=0.0&&b.y>=0.0&&b.z>=0.0){",
      "    float depth=3.0+u_iter/55.0; float hole=-1.0;",
      "    vec3 bb=b;",
      "    for(int i=0;i<8;i++){ if(float(i)>=depth) break;",
      "      if(bb.x<0.5&&bb.y<0.5&&bb.z<0.5){ hole=float(i); break; }",
      "      if(bb.x>=bb.y&&bb.x>=bb.z) bb=vec3(2.0*bb.x-1.0,2.0*bb.y,2.0*bb.z);",
      "      else if(bb.y>=bb.z) bb=vec3(2.0*bb.x,2.0*bb.y-1.0,2.0*bb.z);",
      "      else bb=vec3(2.0*bb.x,2.0*bb.y,2.0*bb.z-1.0); }",
      "    if(hole>=0.0) col=rampB(fract(0.15+hole*0.13+u_paletteOff));",
      "    else col=rampA(fract(0.25+u_paletteOff+u_time*0.01+u_shimmer));",
      "  }",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n"),
    mobius: [
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 q=qcoord(aspect)*1.45; q.y*=1.3;",
      "  float r=length(q); float th=atan(q.y,q.x);",
      "  float twist=cos(th*0.5-u_rot*2.0-u_time*0.04);",
      "  float centerR=0.36+0.055*twist;",
      "  float width=0.075+0.05*abs(sin(th*0.5-u_time*0.04));",
      "  float d=abs(r-centerR);",
      "  float strip=smoothstep(width,width*0.55,d);",
      "  float shade=0.5+0.5*cos(th*0.5-u_paletteOff*6.283);",
      "  vec3 col=rampB(fract(0.8-r*0.55+u_paletteOff*0.2));",
      "  vec3 stripCol=rampA(fract(0.12+shade*0.75+u_shimmer));",
      "  stripCol*=0.75+0.45*twist;",
      "  col=mix(col,stripCol,strip);",
      "  float edge=smoothstep(0.012,0.0,abs(d-width));",
      "  col=mix(col,rampA(fract(u_paletteOff+0.85)),edge*0.8);",
      "  float dotTh=fract(u_time*0.025+u_paletteOff)*6.283;",
      "  float ad=abs(mod(th-dotTh+3.1416,6.283)-3.1416);",
      "  col+=rampA(0.9)*exp(-ad*ad*22.0)*exp(-d*d*260.0)*0.55;",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n"),
    klein: [
      "float seg(vec2 p,vec2 a,vec2 b){ vec2 pa=p-a,ba=b-a;",
      "  float h=clamp(dot(pa,ba)/dot(ba,ba),0.0,1.0);",
      "  return length(pa-ba*h); }",
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 q=qcoord(aspect)*1.55;",
      "  float bulb=length(q-vec2(-0.06,-0.10))-0.31;",
      "  float neck=seg(q,vec2(0.10,0.14),vec2(0.30,0.40))-0.085;",
      "  float mouth=length((q-vec2(0.30,0.42))*vec2(1.0,1.6))-0.10;",
      "  float d=min(bulb,min(neck,mouth));",
      "  vec3 col=rampB(fract(0.82-length(q)*0.5+u_paletteOff*0.2));",
      "  if(d<0.0){",
      "    float ang=atan(q.y+0.10,q.x+0.06);",
      "    float stripe=0.5+0.5*sin(ang*7.0-u_rot*4.0-u_time*0.15+u_paletteOff*6.283);",
      "    float shade=clamp(-d*3.2,0.0,1.0);",
      "    col=rampA(fract(0.10+stripe*0.55+shade*0.3+u_shimmer));",
      "    col*=0.7+0.5*shade;",
      "  }",
      "  col=mix(col,rampA(fract(u_paletteOff+0.85)),smoothstep(0.014,0.0,abs(d))*0.85);",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n"),
    horizon: [
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 q=qcoord(aspect);",
      "  float amp=0.10*u_zoom*(0.7+u_gamma);",
      "  float h=amp*(sin(q.x*2.6+u_time*0.35+u_rot*3.0)",
      "    +0.55*sin(q.x*5.1-u_time*0.22+1.7)",
      "    +0.30*sin(q.x*9.3+u_time*0.5+4.1)",
      "    +0.16*sin(q.x*15.0-u_time*0.7))/1.9;",
      "  float d=q.y-h;",
      "  vec3 col;",
      "  if(d>0.0) col=rampA(fract(0.15+d*1.5+u_paletteOff+u_shimmer));",
      "  else col=rampB(fract(0.85+d*1.8-u_paletteOff*0.4));",
      "  float strata=0.92+0.08*sin(d*46.0-u_time*0.4);",
      "  col*=strata;",
      "  col=mix(col,rampA(fract(u_paletteOff+0.9)),exp(-abs(d)*34.0)*0.75);",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n"),
    lorenz: [
      "float wing(vec2 q,vec2 c,float dir){",
      "  vec2 d=q-c; float r=length(d); float th=atan(d.y,d.x);",
      "  float sp=abs(fract(log(max(r,0.001))*2.1-dir*th/6.283",
      "    +u_time*0.035+u_paletteOff)-0.5);",
      "  return smoothstep(0.10,0.0,sp)*smoothstep(0.62,0.14,r)",
      "    *smoothstep(0.015,0.07,r); }",
      "void main(){ float aspect=u_res.x/max(1.0,u_res.y);",
      "  vec2 q=qcoord(aspect)*1.05;",
      "  vec3 col=mix(u_a0,rampB(fract(0.7+u_paletteOff*0.2)),0.35+0.3*v_uv.y);",
      "  float w1=wing(q,vec2(-0.25,0.06),1.0);",
      "  float w2=wing(q,vec2(0.25,0.06),-1.0);",
      "  col=mix(col,rampA(fract(0.25+u_paletteOff+u_shimmer)),w1*0.9);",
      "  col=mix(col,rampA(fract(0.72+u_paletteOff)),w2*0.9);",
      "  col+=rampA(0.95)*(exp(-dot(q-vec2(-0.25,0.06),q-vec2(-0.25,0.06))*60.0)",
      "    +exp(-dot(q-vec2(0.25,0.06),q-vec2(0.25,0.06))*60.0))*0.35;",
      "  gl_FragColor=vec4(finish(col,aspect),1.0); }"
    ].join("\n")
  };
  var FRAG = FRAG_HEAD + "\n" + (FRAG_BODY[kind] || FRAG_BODY.mandelbrot);
  var VERT = "attribute vec2 p; varying vec2 v_uv;" +
    "void main(){ v_uv=p*0.5+0.5; gl_Position=vec4(p,0.0,1.0); }";
  function compile(type, src) {
    var s = gl.createShader(type);
    gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      if (window.console) console.warn("motion shader:", gl.getShaderInfoLog(s));
      return null;
    }
    return s;
  }
  function initGL(cv) {
    try {
      gl = cv.getContext("webgl", { antialias: false, alpha: false,
        powerPreference: "low-power", preserveDrawingBuffer: false }) ||
        cv.getContext("experimental-webgl");
    } catch (e) { gl = null; }
    if (!gl) return false;
    var vs = compile(gl.VERTEX_SHADER, VERT), fs = compile(gl.FRAGMENT_SHADER, FRAG);
    if (!vs || !fs) { gl = null; return false; }
    glProg = gl.createProgram();
    gl.attachShader(glProg, vs); gl.attachShader(glProg, fs);
    gl.linkProgram(glProg);
    if (!gl.getProgramParameter(glProg, gl.LINK_STATUS)) { gl = null; return false; }
    gl.useProgram(glProg);
    var buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 3,-1, -1,3]), gl.STATIC_DRAW);
    var loc = gl.getAttribLocation(glProg, "p");
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    ["u_res","u_time","u_a0","u_a1","u_a2","u_a3","u_b0","u_b1","u_b2","u_b3",
     "u_zoom","u_paletteOff","u_gamma","u_iter","u_rot","u_shimmer",
     "u_pointerAmt","u_focus","u_pan","u_pointer"].forEach(function (n) {
      glU[n] = gl.getUniformLocation(glProg, n);
    });
    cv.setAttribute("data-motion-engine", "webgl");
    cv.addEventListener("webglcontextlost", function (e) {
      e.preventDefault();
      gl = null;
      var fresh = document.createElement("canvas");
      cv.parentNode.replaceChild(fresh, cv);
      canvas = fresh;
      init2d(fresh);
      fresh.setAttribute("data-motion-engine", "canvas2d-contextlost");
      resize(); draw(performance.now());
    });
    return true;
  }
  function glResize() {
    var r = band.getBoundingClientRect();
    var mobile = window.innerWidth < 760 || !hoverOk;
    var base = Math.min(window.devicePixelRatio || 1, 2) * (mobile ? 0.75 : 1);
    var scale = base * QSCALE[quality];
    canvas.width = Math.max(2, Math.round(r.width * scale));
    canvas.height = Math.max(2, Math.round(r.height * scale));
    gl.viewport(0, 0, canvas.width, canvas.height);
    canvas.setAttribute("data-quality", String(quality));
  }
  function drawGL(now) {
    var t = (now - t0) / 1000;
    gl.uniform2f(glU.u_res, canvas.width, canvas.height);
    gl.uniform1f(glU.u_time, reduced ? 0 : t);
    ["a", "b"].forEach(function (k) {
      for (var i = 0; i < 4; i++) {
        var c = rampCur[k][i];
        gl.uniform3f(glU["u_" + k + i], c[0] / 255, c[1] / 255, c[2] / 255);
      }
    });
    gl.uniform1f(glU.u_zoom, phaseCur.zoom + scrollCur * 0.10);
    gl.uniform2f(glU.u_focus,
      phaseCur.fx + (ptr.x - 0.5) * 0.04 * ptr.amt,
      phaseCur.fy - (ptr.y - 0.5) * 0.04 * ptr.amt);
    gl.uniform2f(glU.u_pan, phaseCur.panx, phaseCur.pany);
    gl.uniform1f(glU.u_paletteOff, phaseCur.off + scrollCur * 0.15);
    gl.uniform1f(glU.u_gamma, phaseCur.gamma);
    gl.uniform1f(glU.u_iter, Math.max(40, phaseCur.iter * QITER[quality]));
    gl.uniform1f(glU.u_rot, ptr.scrub * ptr.amt);
    gl.uniform1f(glU.u_shimmer, reduced ? 0 : shimmer());
    gl.uniform2f(glU.u_pointer, ptr.x, 1 - ptr.y);
    gl.uniform1f(glU.u_pointerAmt, reduced ? 0 : ptr.amt);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  // Adaptive quality governor: step down on sustained slow frames,
  // back up when headroom returns. (rAF delta EMA; vsync floor ~16.7ms
  // at 60Hz, so "fast" means holding vsync, not beating it.)
  function govern(deltaMs) {
    frameEma = frameEma * 0.95 + deltaMs * 0.05;
    if (frameEma > 20) { slowFrames++; fastFrames = 0; }
    else if (frameEma < 17.5) { fastFrames++; slowFrames = 0; }
    else { slowFrames = 0; fastFrames = 0; }
    var slowNeed = frameEma > 50 ? 10 : 60; // very slow devices step down fast
    if (slowFrames >= slowNeed && quality < 2) {
      quality++; slowFrames = 0; frameEma = 16.7; glResize();
    } else if (fastFrames >= 240 && quality > 0) {
      quality--; fastFrames = 0; frameEma = 16.7; glResize();
    }
  }

  // ================= Canvas2d (Lab band + home fallback) =================
  var ctx = null, W = 0, H = 0, field = null;
  var off = document.createElement("canvas"), offCtx = off.getContext("2d");
  function init2d(cv) {
    ctx = cv.getContext("2d");
    if (ctx && !cv.getAttribute("data-motion-engine"))
      cv.setAttribute("data-motion-engine", "canvas2d");
    return !!ctx;
  }
  function resize2d() {
    var r = band.getBoundingClientRect();
    var dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    if (fullBg) {
      var scale = Math.min(480 / Math.max(1, r.width), 540 / Math.max(1, r.height), dpr / 2);
      W = Math.max(160, Math.round(r.width * scale));
      H = Math.max(90, Math.round(r.height * scale));
    } else {
      W = Math.max(160, Math.min(360, Math.round(r.width * dpr / 3)));
      H = Math.max(60, Math.round(W * r.height / Math.max(1, r.width)));
    }
    canvas.width = W; canvas.height = H;
    field = null;
  }
  function mandelField() {
    if (field) return field;
    field = new Float32Array(W * H);
    var maxIter = 60;
    for (var y = 0; y < H; y++) {
      for (var x = 0; x < W; x++) {
        var spanY = 2.1, spanX = spanY * W / H;
        var cx = -0.7 - spanX / 2 + spanX * x / W, cy = -spanY / 2 + spanY * y / H;
        var zx = 0, zy = 0, i = 0;
        while (zx*zx + zy*zy <= 4 && i < maxIter) {
          var xt = zx*zx - zy*zy + cx; zy = 2*zx*zy + cy; zx = xt; i++;
        }
        field[y*W+x] = i >= maxIter ? -1 : i / maxIter;
      }
    }
    return field;
  }
  function drawMandel2d(now) {
    var t = (now - t0) / 1000, R = rampCur, f = mandelField();
    var img = offCtx.createImageData(W, H), d = img.data;
    var phase = ((reduced ? 0 : t * 0.02) + phaseCur.off + scrollCur * 0.15) % 1;
    for (var i = 0; i < f.length; i++) {
      var v = f[i], c;
      if (v < 0) c = R.a[0];
      else c = rampAt(R.a, (Math.pow(v, phaseCur.gamma) + phase) % 1);
      var o = i * 4;
      d[o] = c[0]; d[o+1] = c[1]; d[o+2] = c[2]; d[o+3] = 255;
    }
    if (off.width !== W || off.height !== H) { off.width = W; off.height = H; }
    offCtx.putImageData(img, 0, 0);
    if (fullBg) {
      var zoom = phaseCur.zoom + scrollCur * 0.10;
      var fx = W * phaseCur.fx, fy = H * phaseCur.fy;
      ctx.save();
      ctx.translate(fx, fy); ctx.scale(zoom, zoom);
      ctx.translate(-fx + phaseCur.panx * W, -fy + phaseCur.pany * H);
      ctx.drawImage(off, 0, 0);
      ctx.restore();
    } else ctx.drawImage(off, 0, 0);
  }
  function tri(x, y, s, depth, maxDepth, R) {
    var h = s * 0.866;
    if (depth === maxDepth) {
      var c = rampAt(depth % 2 ? R.b : R.a, 0.15 + 0.7 * (depth / maxDepth));
      ctx.fillStyle = "rgb(" + (c[0]|0) + "," + (c[1]|0) + "," + (c[2]|0) + ")";
      ctx.beginPath();
      ctx.moveTo(x, y); ctx.lineTo(x + s/2, y - h); ctx.lineTo(x + s, y);
      ctx.closePath(); ctx.fill();
      return;
    }
    var hs = s / 2, hh = h / 2;
    tri(x, y, hs, depth+1, maxDepth, R);
    tri(x + hs, y, hs, depth+1, maxDepth, R);
    tri(x + hs/2, y - hh, hs, depth+1, maxDepth, R);
  }
  function drawSierpinski(now) {
    var t = (now - t0) / 1000, R = rampCur;
    var bg = rampAt(R.b, 0.85);
    ctx.fillStyle = "rgb(" + (bg[0]|0) + "," + (bg[1]|0) + "," + (bg[2]|0) + ")";
    ctx.fillRect(0, 0, W, H);
    var cyc = Math.floor(t / 4) % 4;
    var depth = 4 + (cyc === 1 ? 1 : cyc === 2 ? 2 : cyc === 3 ? 1 : 0);
    var s = H / 0.866 * 0.96;
    var n = Math.max(1, Math.floor(W / (s * 1.08)));
    var total = n * s + (n - 1) * s * 0.08;
    for (var k = 0; k < n; k++) tri((W - total) / 2 + k * s * 1.08, H * 0.97, s, 0, depth, R);
  }

  function drawGeneric2d(now) {
    var t = reduced ? 0 : (now - t0) / 1000, R = rampCur;
    var bg = rampAt(R.b, 0.85), fg = rampAt(R.a, (0.3 + phaseCur.off) % 1);
    var fg2 = rampAt(R.a, (0.75 + phaseCur.off) % 1);
    function css(c) { return "rgb(" + (c[0]|0) + "," + (c[1]|0) + "," + (c[2]|0) + ")"; }
    ctx.fillStyle = css(bg); ctx.fillRect(0, 0, W, H);
    ctx.strokeStyle = css(fg); ctx.fillStyle = css(fg);
    var cx = W / 2, cy = H / 2, u = Math.min(W, H);
    if (kind === "horizon") {
      ctx.beginPath(); ctx.moveTo(0, H);
      for (var x = 0; x <= W; x += 4) {
        var y = cy + Math.sin(x / W * 6 + t * 0.4) * u * 0.09
              + Math.sin(x / W * 13 - t * 0.3) * u * 0.04;
        ctx.lineTo(x, y);
      }
      ctx.lineTo(W, H); ctx.closePath(); ctx.fill();
    } else if (kind === "mobius") {
      ctx.lineWidth = u * 0.13;
      ctx.beginPath(); ctx.ellipse(cx, cy, u * 0.36, u * 0.27, t * 0.05, 0, 6.29); ctx.stroke();
      ctx.strokeStyle = css(fg2); ctx.lineWidth = u * 0.05;
      ctx.beginPath(); ctx.ellipse(cx, cy, u * 0.36, u * 0.27, t * 0.05, 0, 3.14); ctx.stroke();
    } else if (kind === "klein") {
      ctx.beginPath(); ctx.arc(cx - u * 0.05, cy + u * 0.08, u * 0.30, 0, 6.29); ctx.fill();
      ctx.strokeStyle = css(fg2); ctx.lineWidth = u * 0.09;
      ctx.beginPath(); ctx.moveTo(cx + u * 0.1, cy - u * 0.12);
      ctx.quadraticCurveTo(cx + u * 0.34, cy - u * 0.3, cx + u * 0.28, cy - u * 0.42); ctx.stroke();
    } else if (kind === "lorenz") {
      [-0.24, 0.24].forEach(function (off, wi) {
        ctx.strokeStyle = css(wi ? fg2 : fg); ctx.lineWidth = 2;
        ctx.beginPath();
        for (var i = 0; i <= 220; i++) {
          var a = i / 220 * 12.6 + t * 0.2, r = u * 0.30 * i / 220;
          var x = cx + off * W + Math.cos(a) * r, y = cy - u * 0.05 + Math.sin(a) * r * 0.8;
          i ? ctx.lineTo(x, y) : ctx.moveTo(x, y);
        }
        ctx.stroke();
      });
    } else drawMandel2d(now);
  }
  // ---- Engine selection: WebGL full-bg any motif, canvas2d fallback
  var useGL = fullBg && initGL(canvas);
  if (!useGL && !init2d(canvas)) return;
  function resize() { if (gl) glResize(); else resize2d(); }
  function draw(now) {
    if (gl) drawGL(now);
    else if (kind === "sierpinski") drawSierpinski(now);
    else if (kind === "mandelbrot") drawMandel2d(now);
    else drawGeneric2d(now);
  }
  var lastDraw = 0;
  function loop(now) {
    if (!running) return;
    var delta = lastFrame ? now - lastFrame : 16.7;
    lastFrame = now;
    if (gl) {
      updateState(now, Math.min(0.1, delta / 1000));
      var s = performance.now();
      draw(now);
      canvas.setAttribute("data-draw-ms", (performance.now() - s).toFixed(1));
      govern(delta);
    } else if (now - lastDraw > 66) { // canvas2d ~15fps cap
      updateState(now, Math.min(0.1, (now - lastDraw) / 1000 || 0.066));
      var s2 = performance.now();
      draw(now);
      canvas.setAttribute("data-draw-ms", (performance.now() - s2).toFixed(1));
      lastDraw = now;
    }
    raf = requestAnimationFrame(loop);
  }
  function start() {
    if (reduced) { updateState(performance.now(), 0); draw(performance.now()); return; }
    if (!running) { running = true; lastFrame = 0; raf = requestAnimationFrame(loop); }
  }
  function stop() { running = false; cancelAnimationFrame(raf); }

  resize();
  updateState(performance.now(), 0);
  draw(performance.now());
  if ("IntersectionObserver" in window) {
    new IntersectionObserver(function (es) {
      es.forEach(function (e) { e.isIntersecting ? start() : stop(); });
    }, { threshold: 0.05 }).observe(band);
  } else start();
  document.addEventListener("visibilitychange", function () {
    document.hidden ? stop() : start();
  });
  if ("ResizeObserver" in window) {
    var rzT;
    new ResizeObserver(function () {
      clearTimeout(rzT);
      rzT = setTimeout(function () { resize(); draw(performance.now()); }, 120);
    }).observe(band);
  } else {
    var rz;
    window.addEventListener("resize", function () {
      clearTimeout(rz);
      rz = setTimeout(function () { resize(); draw(performance.now()); }, 180);
    });
  }
  var link = document.getElementById("theme-css");
  if (link) link.addEventListener("load", retargetRamps);
  if ("MutationObserver" in window) {
    new MutationObserver(function () {
      setTimeout(retargetRamps, 60);
    }).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  }
})();
"##;

fn head(title: &str, desc: &str, canonical: &str, prefix: &str, jsonld: bool) -> String {
    let ld = if jsonld {
        r##"<script type="application/ld+json">{"@context":"https://schema.org","@type":"Organization","name":"Authentic Human","url":"https://authentichuman.co/","foundingDate":"2018","address":{"@type":"PostalAddress","addressLocality":"Houston","addressRegion":"TX","addressCountry":"US"},"sameAs":["https://github.com/pjrny","https://pjrny.com"]}</script>"##
    } else { "" };
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="minimalist">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{desc}">
<link rel="canonical" href="{canonical}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Authentic Human">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta property="og:url" content="{canonical}">
<link rel="icon" type="image/svg+xml" href="{prefix}assets/logo/favicon.svg">
<link rel="icon" type="image/png" sizes="32x32" href="{prefix}assets/logo/favicon-32.png">
<link rel="apple-touch-icon" sizes="180x180" href="{prefix}assets/logo/apple-touch-icon.png">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="{fonts}" rel="stylesheet">
<link rel="stylesheet" href="{prefix}assets/base.css?v={v}">
<link id="theme-css" data-base="{prefix}" rel="stylesheet" href="{prefix}assets/themes/minimalist.css?v={v}">
<script>try{{var t=localStorage.getItem('ah-theme');if(t){{document.getElementById('theme-css').href='{prefix}assets/themes/'+t+'.css?v={v}';document.documentElement.setAttribute('data-theme',t);}}}}catch(e){{}}</script>
{ld}
</head>
"##,
        title = title, desc = desc, canonical = canonical, prefix = prefix, fonts = FONTS_LINK, ld = ld, v = ASSET_V
    )
}

fn header(prefix: &str) -> String {
    format!(
        r##"<body>
<header class="site"><div class="wrap header-in">
<a class="brand" href="{p}"><img id="brand-logo" src="{p}assets/logo/logo-minimalist-head.webp" alt="Authentic Human blank-face logo"> Authentic&nbsp;Human</a>
<nav class="main">
<details class="nav-group"><summary><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/><path d="m9 12 2 2 4-4"/></svg></span>Services</summary><div class="nav-drop">
<span class="nav-head">By segment / domain</span>
<a href="{p}playbooks/events-festivals-ticketing/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M4 8a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v2a2 2 0 1 0 0 4v2a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-2a2 2 0 1 0 0-4z"/><path d="M14 6v12" stroke-dasharray="2 3"/></svg></span>Events, Festivals &amp; Ticketing</a>
<a href="{p}playbooks/creators-musicians-likeness/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M10 8.5v7l6-3.5z"/></svg></span>Creators, Musicians &amp; Likeness</a>
<a href="{p}playbooks/research-labs-universities/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/></svg></span>Research, Labs &amp; Universities</a>
<a href="{p}playbooks/campaigns-public-decisions/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 4v16M6 20h12M12 6H5m7 0h7"/><path d="M5 6l-2.5 6a3.5 3.5 0 0 0 5 0zM19 6l-2.5 6a3.5 3.5 0 0 0 5 0z"/></svg></span>Campaigns &amp; Public Decisions</a>
<span class="nav-head">By type</span>
<a href="{p}services/resources/identify/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6-10-6-10-6z"/><circle cx="12" cy="12" r="3"/></svg></span>Identity Verification resources</a>
<a href="{p}services/resources/protect/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/><path d="m9 12 2 2 4-4"/></svg></span>Protect resources</a>
<a href="{p}services/resources/monetization/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 7v10M15 9.5c-.7-1-4.8-1.2-4.8 1 0 2.8 5.6 1.4 5.6 4 0 2.2-4.1 2-4.8 1"/></svg></span>Monetization resources</a>
<a href="{p}services/resources/simulation/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/></svg></span>Simulation resources</a>
<a href="{p}services/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/><path d="m9 12 2 2 4-4"/></svg></span>All services</a>
</div></details>
<details class="nav-group"><summary><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/></svg></span>Lab</summary><div class="nav-drop">
<a href="{p}services/likeness-agent/bearer-bond/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z"/><path d="M4 19a2 2 0 0 1 2-2h13"/></svg></span>Paper — Your Face Is a Bearer Bond</a>
<a href="{p}observatory/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6-10-6-10-6z"/><circle cx="12" cy="12" r="3"/></svg></span>Observatory</a>
<a href="{p}lab/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/></svg></span>Lab board</a>
<a href="{p}lab/?f=tool"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M14.5 6.5a4 4 0 0 1 5.6-3.6l-3 3 1.4 2.4 3.4-.6a4 4 0 0 1-5.3 4L7 21.2a2 2 0 0 1-2.8-2.8l9.5-9.5a4 4 0 0 1 .8-2.4z"/></svg></span>Tools</a>
<a href="{p}lab/?f=thought"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z"/><path d="M4 19a2 2 0 0 1 2-2h13"/></svg></span>Thoughts — big picture</a>
<a href="{p}lab/?f=internal"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.5-4 5-6 8-6s6.5 2 8 6"/></svg></span>Internal projects</a>
<a href="https://info.authentichuman.co/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.5-4 5-6 8-6s6.5 2 8 6"/></svg></span>Client login</a>
</div></details>
<a href="{p}about/"><span class="mi" aria-hidden="true"><svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.5-4 5-6 8-6s6.5 2 8 6"/></svg></span>About</a>
<span class="contact-cluster"><a class="contact-word" href="{p}about/#contact">Contact</a><a class="menu-icon-btn" href="mailto:message+contact@pjrny.com?subject=Contact%20Authentic%20Human" aria-label="Email Authentic Human" title="Email"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 7 9 6 9-6"/></svg></a><button type="button" class="menu-icon-btn wa-icon-btn" data-wa-open aria-label="WhatsApp Authentic Human" title="WhatsApp"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 0 0-7.8 13.5L3 21l4.6-1.2A9 9 0 1 0 12 3z"/><path d="M9 8.5c.3 3.4 3.1 6.2 6.5 6.5l1-2-2.5-1.2-1 .8a6.6 6.6 0 0 1-2.1-2.1l.8-1L10.5 7z"/></svg></button></span>
<button type="button" class="menu-sound icon-btn" id="menu-sound" aria-pressed="false" aria-label="Environment sound off — turn on" title="Environment sound"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16 9.5a4 4 0 0 1 0 5M18.5 7a7.5 7.5 0 0 1 0 10"/><path class="slash" d="M3 3l18 18"/></svg></button>
</nav>
<label class="switcher"><span class="switcher-icon" aria-hidden="true" title="Switch Reality"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3.2"/><ellipse cx="12" cy="12" rx="10" ry="4.2" transform="rotate(-24 12 12)"/><ellipse cx="12" cy="12" rx="10" ry="4.2" transform="rotate(52 12 12)"/><circle cx="20.5" cy="7.5" r="1.3" fill="currentColor" stroke="none"/></svg></span><select id="theme-select" aria-label="Switch visual style (reality)">{options}</select>
<button type="button" class="icon-btn" id="scroll-colors" aria-pressed="true" aria-label="Scroll reality colors on — turn off" title="Scrolling switches reality colors only, not fonts"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="7" y="2.5" width="10" height="19" rx="5"/><path d="M12 6v3.5"/><path d="m9.5 15.5 2.5 2.5 2.5-2.5"/><path class="slash" d="M3 3l18 18"/></svg></button>
<span id="scroll-reality" aria-live="polite" hidden></span>
</label>
</div></div></header>
"##,
        p = prefix, options = theme_options()
    )
}

fn footer(prefix: &str) -> String {
    format!(
        r##"<footer class="site"><div class="wrap">
<p><strong>Authentic Human</strong> &bull; Houston, TX &bull; authentichuman.co &bull; Since 2018 &bull; Verify. Protect. Monetize.</p>
<p>The human in the loop. Human-first AI that builds the tools that build you.</p>
<p><a href="{p}services/">Services</a> &bull; <a href="{p}playbooks/">Playbooks</a> &bull; <a href="{p}lab/">Lab</a> &bull; <a href="{p}services/likeness-agent/bearer-bond/">Paper</a> &bull; <a href="{p}observatory/">Observatory</a> &bull; <a href="https://info.authentichuman.co/">Client login</a> &bull; <a href="https://github.com/pjrny">github.com/pjrny</a></p>
<nav class="footer-icons" aria-label="Areas"><a class="crumb-icon" data-crumb="identify" href="{p}services/resources/identify/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6-10-6-10-6z"/><circle cx="12" cy="12" r="3"/></svg>Identify</a><a class="crumb-icon" data-crumb="verify" href="{p}services/likeness-agent/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 5a5 5 0 0 1 10 0v4"/><path d="M5 9a7 7 0 0 1 14 0v3"/><path d="M12 8v6a4 4 0 0 1-1 3"/><path d="M8.5 11.5V15a5 5 0 0 1-1.4 3.6"/><path d="M15.5 11.5V15a6 6 0 0 1-1.8 4.4"/></svg>Verify</a><a class="crumb-icon" data-crumb="protect" href="{p}services/resources/protect/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6z"/><path d="m9 12 2 2 4-4"/></svg>Protect</a><a class="crumb-icon" data-crumb="likeness" href="{p}services/likeness-agent/"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M10 8.5v7M14 8.5v7"/></svg>Likeness</a><a class="crumb-icon" data-crumb="lab" href="{p}lab/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10 3h4M11 3v6l-5 9a2 2 0 0 0 2 3h8a2 2 0 0 0 2-3l-5-9V3"/><path d="M8 15h8"/></svg>Lab</a><a class="crumb-icon" data-crumb="playbooks" href="{p}playbooks/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6c-2-1.6-5-2-8-2v14c3 0 6 .4 8 2 2-1.6 5-2 8-2V4c-3 0-6 .4-8 2z"/><path d="M12 6v14"/></svg>Playbooks</a><a class="crumb-icon" data-crumb="governance" href="{p}governance/"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v16M6 20h12M12 6H5m7 0h7"/><path d="M5 6l-2.5 6a3.5 3.5 0 0 0 5 0zM19 6l-2.5 6a3.5 3.5 0 0 0 5 0z"/></svg>Governance</a><a class="crumb-icon" data-crumb="profile" href="https://info.authentichuman.co/"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4 21c1.5-4 5-6 8-6s6.5 2 8 6"/><path d="m15.5 5.5 1.8 1.8 3.2-3.3"/></svg>Profile</a></nav>
<p>Projects &amp; partners include Patron Journey (<a href="https://pjrny.com">pjrny.com</a>) — free ticketing, free websites and free event tools.</p>
</div></footer>
<a class="sticky-cta" href="{p}services/likeness-agent/">Verify My Likeness &rarr;</a>

<dialog class="wa-dialog" id="wa-dialog" aria-labelledby="wa-dialog-title">
<form id="wa-form" method="dialog">
<h2 id="wa-dialog-title">WhatsApp us</h2>
<p class="texture">Tell us what you want answered and a little about you — this builds your WhatsApp message, you press send there.</p>
<label for="wa-name">Your name</label><input id="wa-name" name="name" autocomplete="name" required>
<label for="wa-about">About you / your project</label><textarea id="wa-about" name="about" rows="2" placeholder="Who you are, what you run, where"></textarea>
<label for="wa-topic">Topic</label><input id="wa-topic" name="topic" placeholder="Service, tool, or page you came from">
<label for="wa-question">What do you want answered?</label><textarea id="wa-question" name="question" rows="4" required placeholder="Your question, goal, timeline, budget if you have one"></textarea>
<div class="row"><button type="submit" class="btn primary">Open WhatsApp with this message &rarr;</button><button type="button" class="btn" id="wa-cancel">Cancel</button></div>
</form></dialog>
<script src="{p}assets/app.js?v={v}" defer></script>
</body>
</html>
"##,
        p = prefix, v = ASSET_V
    )
}

// Motion mapping 2026-12-27 (approved spec): route -> mathematical motif.
// Geometry is colorless; the active reality's ramps recolor it in motion.js.
#[allow(dead_code)]
fn motion_for(canonical: &str, prefix: &str) -> String {
    let route = canonical.trim_start_matches("https://authentichuman.co");
    let (motif, label) = match route {
        "/" => ("mandelbrot", "Identify &bull; Mandelbrot field"),
        "/about/" => ("mandelbrot", "About &bull; Mandelbrot return"),
        "/services/" | "/tools/" => ("mobius", "Verify &bull; M&ouml;bius field"),
        "/services/likeness-agent/" | "/services/scientific-simulator/" =>
            ("lorenz", "Likeness &bull; Lorenz field"),
        "/services/local-llm/" | "/lab/" | "/observatory/" =>
            ("sierpinski", "Lab &bull; Sierpi&#324;ski field"),
        "/services/ethical-framework/" | "/governance/" =>
            ("klein", "Protect &bull; Klein field"),
        "/services/story-factory/" | "/playbooks/" | "/blog/" | "/thoughts/" =>
            ("horizon", "Story &bull; Horizon field"),
        r if r.starts_with("/playbooks/") || r.starts_with("/blog/") || r.starts_with("/thoughts/") =>
            ("horizon", "Story &bull; Horizon field"),
        r if r.starts_with("/services/resources/simulation") =>
            ("sierpinski", "Simulation &bull; Sierpi&#324;ski field"),
        r if r.starts_with("/services/resources/") || r.starts_with("/tools/") =>
            ("mobius", "Verify &bull; M&ouml;bius field"),
        _ => ("mobius", "Verify &bull; M&ouml;bius field"),
    };
    format!(
        "<div class=\"motion-bg\" style=\"position:fixed;inset:0;z-index:0;pointer-events:none;overflow:hidden\" data-motion=\"{motif}\" data-label=\"{label}\" aria-hidden=\"true\"><canvas style=\"display:block;width:100%;height:100%\"></canvas><span class=\"motion-cap\">{label} &mdash; recolored by reality</span></div>\n<script src=\"{prefix}assets/motion.js?v={v}\" defer></script>\n",
        motif = motif, label = label, prefix = prefix, v = ASSET_V)
}

// Qwen clear-overlay scenes (style pack v5, 2026-12-29): three core
// reality images as bounded scene cards — Landing lava/snow, Services
// thundercloud/wheat, Lab desert/snow. The overlay SVGs ship WITHOUT
// their embedded <script> (stripped at import); the reviewed script is
// loaded once as an external asset. No full-page background image.
const SCENE_JS: &str = include_str!("../assets/scenes/singular-overlay.js");
const OVERLAY_LAVA: &str = include_str!("../assets/scenes/lava-snow.overlay.svg");
const OVERLAY_DESERT: &str = include_str!("../assets/scenes/desert-snow.overlay.svg");
const OVERLAY_THUNDER: &str = include_str!("../assets/scenes/thundercloud-wheat.overlay.svg");

fn scene_for(canonical: &str, prefix: &str) -> String {
    let route = canonical.trim_start_matches("https://authentichuman.co");
    // (kind, alt, overlay) — full-screen, very-in-background layer;
    // parallax + sound live in app.js / menu. No bounded preview card.
    let (kind, alt, overlay) = if route == "/" || route == "/about/" {
        ("lava-snow", "", OVERLAY_LAVA)
    } else if route.starts_with("/lab") || route.starts_with("/observatory")
        || route.starts_with("/tools") || route.starts_with("/thoughts")
        || route.contains("simulation") || route.contains("scientific-simulator") {
        ("desert-snow", "", OVERLAY_DESERT)
    } else {
        ("thundercloud-wheat", "", OVERLAY_THUNDER)
    };
    format!(
        r##"<div class="scene-bg" data-kind="{kind}" data-ah-reality="{kind}" aria-hidden="true"><img class="reality-bg" src="{prefix}assets/scenes/{kind}-bg.svg?v={v}" alt="{alt}">{overlay}</div>
<script src="{prefix}assets/singular-overlay.js?v={v}" defer></script>
"##,
        kind = kind, alt = alt, overlay = overlay, prefix = prefix, v = ASSET_V)
}

fn page(title: &str, desc: &str, canonical: &str, prefix: &str, jsonld: bool, body: &str) -> String {
    let mut s = head(title, desc, canonical, prefix, jsonld);
    s.push_str(&header(prefix));
    // Scene is a full-screen, low-opacity parallax background layer
    // behind translucent content panels (2026-12-29e).
    s.push_str(&scene_for(canonical, prefix));
    s.push_str(body);
    s.push_str(&footer(prefix));
    s
}

// ---------------------------------------------------------------------------
// Home page
// ---------------------------------------------------------------------------

fn home_body() -> String {
    let mut blog_cards = String::new();
    for seg in SEGMENTS {
        blog_cards.push_str(&segment_card(seg, ""));
    }
    let mut service_cards = String::new();
    for s in SERVICES {
        service_cards.push_str(&format!(
            r##"<article class="card"><div class="tag">{tag}</div><h3>{name}</h3><p>{hook}</p><p class="mono" style="font-size:13px">{price}</p><a class="more" href="services/{slug}/">{name} &rarr;</a></article>"##,
            tag = s.tag, name = s.name, hook = s.hook, price = s.pricing[0], slug = s.slug
        ));
    }

    let mut s = String::new();
    // 1 — Hero
    s.push_str(r##"<main>
<section style="border-bottom:none;padding-top:44px"><div class="wrap">
<img class="hero-logo" id="hero-logo" src="assets/logo/logo-minimalist-head.webp" alt="Authentic Human — blank face logo">
<div class="eyebrow">Human-first AI agency &bull; Houston, TX</div>
<h1>Authentic<br><span class="serif-i">Human</span></h1>
<p class="lede">Verify. Protect. Monetize. <strong>The human in the loop.</strong></p>
<p class="lede" style="font-size:19px">We build AI for the people AI will try to replace — private, local, ownable tools that make authentic humans impossible to replace.</p>
<div><span class="chip solid">Verify. Protect. Monetize.</span><span class="chip">The human in the loop</span><span class="chip">Since 2018 — Jukebox &rarr; Music AI</span></div>
<div class="cta-row"><a class="btn primary" href="lab/?f=tool">Use the free tools</a><a class="btn" href="#services">Verify / work with us</a></div>
</div></section>
"##);
    // 2 — Value prop
    s.push_str(r##"<section id="value"><div class="wrap">
<div class="eyebrow">Value proposition</div>
<h2>Free tools. Private AI. Pay when you sell.</h2>
<div class="grid c2">
<div class="card"><h3>Free platform tools</h3><p>Websites, ticketing, CRM and email on an open platform — free for ideal customers. The subscription starts when <em>you</em> start charging <em>your</em> customers. Until then, it costs you nothing.</p></div>
<div class="card"><h3>Private / local AI</h3><p>Models run on hardware you control. Your likeness, voice, documents and customer data are <strong>never trained on</strong> and never leave without you. That is the whole model card, and it is public on our Governance page.</p></div>
<div class="card"><h3>No enterprise SaaS rent</h3><p>The incumbent stack — Salesforce + HubSpot + Mailchimp at real scale — runs about <strong>$2,025/mo, roughly $24K a year</strong> (our market research, 2026). Our platform is the free alternative underneath, and the services are where we earn.</p></div>
<div class="card"><h3>Knowledge is everywhere</h3><p>Implementation is what gets you success. Every niche blog below gives away the DIY version — free tools, the actual stack, the mistakes. Original ideas and follow-through are the core value of an authentic human.</p></div>
</div>
</div></section>
"##);
    // 3 — About
    s.push_str(r##"<section id="about"><div class="wrap">
<div class="eyebrow">About — short version</div>
<h2>Human-first. Irreplaceable.</h2>
<p class="lede">Authentic Human is a creative AI agency in Houston, TX. Purpose: build tools that make authentic humans impossible to replace. Mission: verify, protect and monetize authentic human identity, while forecasting instability through storytelling and simulation.</p>
<p>It started in 2018 with music generation in the Jukebox era (1M+ views, 2018–2020) — and with the realization that the tools creating human culture would next come for human identity itself. From Jukebox to Music AI: since 2018.</p>
<div class="grid c3">
<div class="tile"><div class="tag">Pillar 01</div><h3>Authenticity</h3><p>To make human authenticity — physically and creatively — the most valuable currency there is. Verified, protected, and owned by the human it belongs to.</p></div>
<div class="tile"><div class="tag">Pillar 02</div><h3>Storytelling</h3><p>One idea becomes social, PR, ebook, audio, music and poster. Stories are how humans learn what the data means.</p></div>
<div class="tile"><div class="tag">Pillar 03</div><h3>Forecasting Instability &amp; Simulation Gameplay</h3><p>Simulation and research on what AI does to jobs, markets and politics — before it does it. Fusion, policy and political-economic simulators: real forecasting you can play with, not entertainment.</p></div>
</div>
</div></section>
"##);
    // 4 — Winners / Losers (sourced research only)
    s.push_str(r##"<section id="winners"><div class="wrap">
<div class="eyebrow">Winners / Losers — the research</div>
<h2>The market is splitting, not just growing</h2>
<p>Commodity AI output gets cheaper every month. What commands a premium is integration, compliance and private infrastructure — and the demand numbers say so (sources labeled inline):</p>
<div class="grid c3">
<div class="tile"><div class="stat">+178%<small>Growth in AI integration work, year over year — Upwork</small></div></div>
<div class="tile"><div class="stat">+329%<small>Growth in AI video generation work — Upwork</small></div></div>
<div class="tile"><div class="stat">+109%<small>Growth in demand for AI skills overall — Upwork</small></div></div>
<div class="tile"><div class="stat">#1 / #2<small>LinkedIn Jobs on the Rise 2026: #1 AI Engineers, #2 AI Consultants &amp; Strategists</small></div></div>
<div class="tile"><div class="stat">77%<small>Of employers plan AI training for their people — WEF Future of Jobs</small></div></div>
<div class="tile"><div class="stat">DIY + DFY<small>Learn it yourself from our free blogs — or have us build it. Both doors stay open.</small></div></div>
</div>
<div class="grid c2" style="margin-top:18px">
<div class="card win"><h3>Winners</h3><ul class="tight">
<li>Wire AI into a real workflow — ticketing, dubbing, documentation — instead of chatting at it.</li>
<li>Own the pipeline and the data: local models, own platform, provenance on every asset.</li>
<li>Train their people (77% of employers plan to — WEF) and keep the human in the loop.</li>
<li>Sell the thing AI cannot copy: verified, authentic human identity and judgment.</li>
</ul></div>
<div class="card"><h3>Losers</h3><ul class="tight">
<li>Rent everything — avatar, audience, data — from platforms that can change the terms or take the account.</li>
<li>Keep paying 2019 prices for work AI collapsed the cost of (dubbing, ticketing, first-draft code).</li>
<li>Paste sensitive data into cloud models with no governance, no model card, no policy.</li>
<li>Wait for a perfect plan while competitors ship an imperfect one.</li>
</ul></div>
</div>
</div></section>
"##);
    // 5 — Diagram (Master System Map) + other 9 captions
    s.push_str(r##"<section id="diagram"><div class="wrap">
<div class="eyebrow">How it connects</div>
<h2>One platform, watched end to end</h2>
<p>This is the master map of everything Authentic Human runs — the same architecture our client work is built on.</p>
<div class="diagram" role="img" aria-label="Master system map: actors around an Odoo core, with home AI factory, code and edge, communications, money, and client site zones, plus the watched update loop">
<div class="d-row">
<span class="d-box">OPERATOR<br>(Authentic Human)</span>
<span class="d-box">CLIENT ADMIN</span>
<span class="d-box">CLIENT STAFF</span>
<span class="d-box">END CUSTOMERS / ATTENDEES</span>
<span class="d-box">AI AGENTS / MACHINES</span>
</div>
<div class="d-arrow">&#8595; requests &bull; orders &bull; portal &bull; API calls &#8595;</div>
<div class="d-row"><span class="d-box core">ODOO CORE — many databases, connected by APIs<br>CRM &bull; Websites &bull; eCommerce &bull; Events &bull; Invoicing</span></div>
<div class="d-arrow">&#8595; the core talks to five zones &#8595;</div>
<div class="d-row">
<span class="d-box zone"><strong>HOME AI FACTORY</strong><br>Coding box: Qwen + DeepSeek (open, uncensored) &rarr; coding agents<br>Graphics box: Wan + image models &rarr; media</span>
<span class="d-box zone"><strong>CODE &amp; EDGE</strong><br>Multiple GitHub repos<br>Multiple Cloudflare accounts<br>Domains on GoDaddy</span>
<span class="d-box zone"><strong>COMMS</strong><br>Mailjet = primary email sender<br>Odoo = backup sender</span>
<span class="d-box zone"><strong>MONEY</strong><br>Stripe &bull; Authorize.net + high-risk MID &bull; PayPal<br>x402 for machine / AI-service metering<br>Crypto wallets &rarr; 3 banks &rarr; Odoo invoicing</span>
<span class="d-box zone"><strong>CLIENT SITE</strong><br>Watched local node + on-site database<br>Configured / repurposed hardware<br>Online hosted version</span>
</div>
<div class="d-arrow">WATCHED LOOP: node reports health &rarr; operator monitors &rarr; updates (OS, models, config) pushed back &rarr; node reports new version</div>
</div>
<h3 style="margin-top:28px">The full diagram set — our build guide</h3>
<ol>
<li><strong>Master System Map</strong> — what exists, and who talks to whom (above).</li>
<li><strong>Multi-Odoo Topology</strong> — many databases, one API contract; source of truth per data type; the Pi is backup only, never live failover.</li>
<li><strong>Payments</strong> — payer + risk decides the rail: Stripe, Authorize.net + MID, PayPal, x402, wallets, banks, Odoo reconciliation.</li>
<li><strong>Data Flow &amp; Residency</strong> — what stays on the client node, what syncs to Odoo, what goes public, what is never stored (card numbers: tokens only).</li>
<li><strong>Domains, DNS &amp; Email</strong> — GoDaddy registrar, Cloudflare DNS (ours vs. the client's own), Mailjet primary / Odoo backup, SPF/DKIM/DMARC per sending subdomain.</li>
<li><strong>Users &amp; Permissions</strong> — who can do what, in which database; machines get scoped API keys, never a UI.</li>
<li><strong>Home AI Factory</strong> — coding lane and graphics lane, separate computers, both ending at a human approval gate.</li>
<li><strong>Code, Repos &amp; Deployment</strong> — core fork, shared modules, per-pack modules, per-client config, infrastructure; no secrets in Git.</li>
<li><strong>Client Lifecycle</strong> — free tools &rarr; client starts charging &rarr; subscription triggers &rarr; node installed &rarr; watched &rarr; next pack.</li>
<li><strong>Backup &amp; Failure</strong> — what keeps running when power, a platform, or a processor fails — and the restore drill that decides if a backup earns its place.</li>
</ol>
</div></section>
"##);
    // 6 — Blogs
    s.push_str(&format!(r##"<section id="blogs"><div class="wrap">
<div class="eyebrow">Services &bull; Playbooks by segment — free DIY tools, insights, case studies</div>
<h2>Learn it here. Free.</h2>
<p>Four segments, consolidated from six industries: ideal customers named, hired proof separated from owned R&amp;D, industry chapters inside. <a href="playbooks/">All segment playbooks &rarr;</a></p>
<div class="grid c2">{cards}</div>
</div></section>
"##, cards = blog_cards));
    // 7 — Partners / Projects
    s.push_str(r##"<section id="projects"><div class="wrap">
<div class="eyebrow">Proof — hired vs owned, labeled honestly</div>
<h2>Hired work vs. our own R&amp;D</h2>
<p>Case studies are work the founder was hired to build. Owned projects are our internal R&amp;D — labeled as such, never dressed up as client work.</p>
<h3>HIRED &bull; Case studies &amp; partners</h3>
<div class="grid c3">
<article class="card"><div class="tag">Hired &bull; Festival + Archive</div><h3>WorldFest-Houston</h3><p>One festival, two systems: <strong>flix.worldfest.org</strong> — film database + streaming, independent films, AI subtitles and dubbing, provenance on deliverables; and <strong>database.worldfest.org</strong> — the taxonomy archive / scientific database behind the festival's decades of films.</p><a class="more" href="https://flix.worldfest.org">flix.worldfest.org &rarr;</a><br><a class="more" href="https://database.worldfest.org">database.worldfest.org &rarr;</a></article>
<article class="card"><div class="tag">Hired &bull; Event OS</div><h3>Patron Journey</h3><p>Free ticketing and event OS for organizers at <strong>pjrny.com/organizers</strong> — QR check-in, organizer dashboard, zero ticket fees, organizers own their data — plus free websites and free tools like the event simulator at <strong>patronjourney.com</strong>, built for organizers and venues.</p><a class="more" href="https://pjrny.com/organizers">Free ticketing — pjrny.com/organizers &rarr;</a><br><a class="more" href="https://events-patronjourney.message-0ad.workers.dev/forecaster/">Event Simulator &rarr;</a><br><a class="more" href="https://patronjourney.com">patronjourney.com &rarr;</a></article>
<article class="card"><div class="tag">Hired &bull; Festival OS</div><h3>festival.marketing</h3><p>Festival OS work with the Houston WorldFest partnership — the operating layer under festival marketing.</p><a class="more" href="https://festival.marketing">festival.marketing &rarr;</a></article>
</div>
<h3 style="margin-top:30px">OWNED &bull; Internal R&amp;D</h3>
<div class="grid c3">
<article class="card"><div class="tag">Owned &bull; R&amp;D</div><h3>LMA — OIMO</h3><p>The likeness monetization agent: Identify, Protect, Monetize authentic human likeness. Our long-term product, sold as the Likeness Agent service.</p><a class="more" href="services/likeness-agent/">Likeness Agent &rarr;</a><br><a class="more" href="https://opal-flora-opal-forest.grok.me/">Make a Scene — free SFW preview &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; R&amp;D</div><h3>DBE — Dimensions Beyond Energy Scarcity</h3><p>The bigger-picture project: a scientific simulator and taxonomy observatory (DBE_V0) modeling complex systems beyond energy scarcity, running on local AI agents.</p><a class="more" href="https://pjrny.github.io/DBE_V0/">Open DBE_V0 &rarr;</a><br><a class="more" href="https://pjrny.github.io/DBE_V0/research/lab.html#papers">Research Lab — papers &rarr;</a><br><a class="more" href="services/scientific-simulator/">Scientific Simulator &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; R&amp;D</div><h3>PoliSim</h3><p>A political / business / economic simulator: test policy and strategy against Monte Carlo forecasts of instability before you commit.</p><a class="more" href="https://poli-eco-sim.kimi.page/">Try the Political Economic Simulator &rarr;</a><br><a class="more" href="blog/political-campaigns/">PoliSim playbook &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; Simulator</div><h3>Political Eco Festival Traffic Sim</h3><p>Another simulation in the family: political, economic and festival-traffic dynamics in one playable model.</p><a class="more" href="https://void-c.ai.studio/">Open the sim &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; Simulator</div><h3>Festival Simulator</h3><p>Forecast your festival before you commit: attendance, revenue and risk scenarios for organizers.</p><a class="more" href="https://events-patronjourney.message-0ad.workers.dev/forecaster/">Open the Festival Simulator &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; Public research</div><h3>Discovery Flywheel</h3><p>Our public research flywheel: open, version-tagged discovery runs where results are catalogued, checked, and fed back into the next round — the method behind the Lab.</p><a class="more" href="https://flywheel-overview.message-0ad.workers.dev/">Flywheel overview &rarr;</a><br><a class="more" href="https://github.com/pjrny/dynamic-discovery-flywheel">GitHub — dynamic-discovery-flywheel &rarr;</a></article>
<article class="card"><div class="tag">Owned &bull; Live protocol</div><h3>AssetID Protocol</h3><p>Blind pedigree for assets, upstream and downstream: register an image, paper or code asset and recognise copies later from the fingerprint itself — resized, cropped, metadata stripped. Mint and register your own, camera included.</p><a class="more" href="https://assetidprotocol.message-0ad.workers.dev/">Register an asset &rarr;</a></article>
<article class="card"><div class="tag">Client &amp; internal access</div><h3>Client login</h3><p>Sign-in required: admin workspace, your account, and the internal hub behind one door. No login yet? Request access on WhatsApp.</p><a class="more" href="https://info.authentichuman.co">info.authentichuman.co — client login &rarr;</a></article>
</div>
</div></section>
"##);
    // 8 — Services
    s.push_str(&format!(r##"<section id="services"><div class="wrap">
<div class="eyebrow">Services</div>
<h2>What you can hire — and what is free</h2>
<div class="grid c3">
<article class="card"><div class="tag">Platform &bull; Free until you sell</div><h3>The Platform</h3><p>Free Odoo-based tools — websites, ticketing, CRM, email via Mailjet — plus a watched private node, coding-agent builds, and education / training. Free until you charge your own customers; then a subscription, with x402 metering for machine and AI services.</p><p class="mono" style="font-size:13px">Free tools &rarr; subscription when you sell</p><a class="more" href="#value">How the model works &rarr;</a></article>
{cards}
</div>
</div></section>
"##, cards = service_cards));
    // 9 — Governance teaser
    s.push_str(r##"<section id="governance"><div class="wrap">
<div class="eyebrow">Governance</div>
<h2>Governance is a product feature here</h2>
<div class="grid c2">
<article class="tile"><h3>C2PA provenance policy</h3><p>Every asset we produce carries Content Credentials, embedded at export. If no manifest — we didn't make it.</p></article>
<article class="tile"><h3>Model Card</h3><p>Training data: none of yours. Ever. Local inference only for client work; opt-out is automatic.</p></article>
<article class="tile"><h3>Ethics — NIST AI RMF + WCAG 2.2 AA</h3><p>Map, Measure, Manage, Govern — plus digital accessibility as a requirement, not an afterthought.</p></article>
<article class="tile"><h3>AI Disclosure TOS</h3><p>A copyable disclosure you can put in your own contracts — the same one we run under.</p></article>
</div>
<p style="margin-top:18px"><a class="btn" href="governance/">Read the full Governance page &rarr;</a></p>
</div></section>
</main>
"##);
    s
}


// ---------------------------------------------------------------------------
// Menu reorganization 2026-12-25 (local build): Services / Lab / Projects /
// About / Contact. Old URLs (/blog/, /thoughts/, /tools/, /observatory/,
// /governance/) all keep working; /playbooks/, /services/, /lab/, /about/
// are the new grouping doors.
// ---------------------------------------------------------------------------

fn protect_body() -> String {
    r##"<main>
<section><div class="wrap">
<div class="eyebrow">Protect &bull; Free &bull; No login</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Protect your identity and likeness</h1>
<p class="lede">Every free tool we have for identity, likeness and creativity, in one place. No account, no login. Tools on this page run in your browser — your files are not uploaded. Missing provenance means <strong>no verification survived</strong>, not fake. Present provenance means a signer made claims, not that consent exists.</p>
<p>Start here if something is wrong: a picture of you online, an impersonator, a cloned voice, a stolen identity. Work top to bottom — Identify, Verify, Protect, Monetize.</p>

<h2 id="identify" style="margin-top:40px">Identify — find where you are used</h2>
<div class="grid c3">
<article class="card"><div class="tag">Free &bull; External</div><h3>Reverse image search</h3><p>Search where a picture of you appears. You run the search yourself; we never see the image.</p><a class="more" href="https://lens.google.com/">Google Lens &rarr;</a><br><a class="more" href="https://tineye.com/">TinEye &rarr;</a></article>
<article class="card"><div class="tag">Free &bull; External</div><h3>Breach check</h3><p>Check whether your email appears in known data breaches, then freeze and rotate what leaked.</p><a class="more" href="https://haveibeenpwned.com/">Have I Been Pwned &rarr;</a></article>
<article class="card"><div class="tag">Ours</div><h3>AssetID recognizer</h3><p>Registered likeness assets stay re-recognizable after platforms strip metadata — exact, resized, recompressed and screenshot copies.</p><a class="more" href="https://assetidprotocol.message-0ad.workers.dev/">AssetID registry &rarr;</a><br><a class="more" href="assetid-beta/">AssetID benchmark catalog (beta / WIP) &rarr;</a></article>
</div>

<h2 id="verify" style="margin-top:40px">Verify — prove what is yours</h2>
<div class="grid c3">
<article class="card"><div class="tag">Runs here</div><h3>Hash a file you own</h3><p>Compute the SHA-256 fingerprint of an original, locally. That hash is what AssetID intake registers — the file itself stays with you.</p><input type="file" id="hashfile"><p id="hashout" style="word-break:break-all"></p></article>
<article class="card"><div class="tag">Ours &bull; Preview</div><h3>AssetID intake gate</h3><p>Hash-only registration: original, provenance, consent and decision on record. States from claimed to licensable; screenshots can never become licensable.</p><a class="more" href="https://authentic-human-intake.message-0ad.workers.dev/health">Intake preview status &rarr;</a></article>
<article class="card"><div class="tag">Paper</div><h3>Your Face Is a Bearer Bond</h3><p>Why verified origin matters when copies are free — the research behind these tools, with the interactive workbench.</p><a class="more" href="../services/likeness-agent/bearer-bond/">Open the paper &rarr;</a></article>
</div>

<h2 id="protect-tools" style="margin-top:40px">Protect — consent, takedowns, vault</h2>
<div class="grid c3">
<article class="card"><div class="tag">Runs here</div><h3>Consent receipt generator</h3><p>Plain-language record of who consented to what, for which uses, until when — revocable. Fill, copy, keep with the asset.</p><input id="cname" placeholder="Your name"><input id="cscope" placeholder="Allowed uses (e.g. SFW images, paid license)"><input id="cexp" placeholder="Expires (YYYY-MM-DD)"><button type="button" id="cgen">Generate</button><pre id="cout" style="white-space:pre-wrap"></pre></article>
<article class="card"><div class="tag">Runs here</div><h3>Takedown letter generator</h3><p>Impersonation, non-consensual image or copyright — a clear letter you can send to a platform.</p><input id="tname" placeholder="Your name"><input id="turl" placeholder="URL of the content"><button type="button" id="tgen">Generate</button><pre id="tout" style="white-space:pre-wrap"></pre></article>
<article class="card"><div class="tag">Ours</div><h3>Lingua Mortalis vault</h3><p>Client-side encrypted vault for originals and builds. Your masters stay yours — we deliberately do not store likeness originals.</p><a class="more" href="../services/likeness-agent/">Likeness Agent &rarr;</a></article>
</div>

<h2 id="open-stack" style="margin-top:40px">Open protection stack — free DIY building blocks</h2>
<p>Open-source tools we catalog and build on. They run locally, so your originals never leave your machine. Perceptual hashes match near-duplicates, not identity or consent; watermarks can degrade under heavy edits. We benchmark before we claim robustness.</p>
<div class="grid c3">
<article class="card"><div class="tag">Open source &bull; BSD</div><h3>ImageHash</h3><p>Perceptual image hashes in Python — average, pHash, dHash, wavelet, color and crop-resistant. Tell whether two images look nearly identical.</p><a class="more" href="https://github.com/JohannesBuchner/imagehash">ImageHash on GitHub &rarr;</a></article>
<article class="card"><div class="tag">Open source &bull; MIT</div><h3>Blockhash</h3><p>Block-mean perceptual hashing with a JavaScript implementation — fingerprint an image in the browser, no upload.</p><a class="more" href="https://github.com/commonsmachinery/blockhash">Blockhash on GitHub &rarr;</a></article>
<article class="card"><div class="tag">Open source &bull; MIT</div><h3>Invisible Watermark</h3><p>Embed and extract invisible watermarks in Python (DWT/DCT and RivaGAN) — mark work before you post it.</p><a class="more" href="https://github.com/ShieldMnt/invisible-watermark">Invisible Watermark on GitHub &rarr;</a></article>
<article class="card"><div class="tag">Open source &bull; Apache-2.0</div><h3>ISCC Semantic Image-Code</h3><p>Content-derived image codes from the ISCC project — a proof of concept for identifying images by what they show.</p><a class="more" href="https://github.com/iscc/iscc-sci">ISCC-SCI on GitHub &rarr;</a></article>
<article class="card"><div class="tag">Benchmark</div><h3>TwinSpect</h3><p>Near-duplicate detection benchmark from ISCC — how we test hash and matcher thresholds honestly before making claims.</p><a class="more" href="https://eval.iscc.codes">TwinSpect evaluation &rarr;</a></article>
<article class="card"><div class="tag">C2PA reference</div><h3>Soft Binding Algorithm List</h3><p>The C2PA list of watermarks and fingerprints that can recover a provenance manifest after metadata is stripped.</p><a class="more" href="https://c2pa.org/specifications/specifications/2.0/specs/C2PA_Specification.html#_soft_binding">C2PA soft binding &rarr;</a></article>
</div>

<h2 id="monetize" style="margin-top:40px">Monetize — earn from what is yours</h2>
<div class="grid c3">
<article class="card"><div class="tag">SFW first</div><h3>Make a Scene</h3><p>The first SFW output: your verified likeness in a scene, AssetID-registered, with a connect-with-me frame.</p><a class="more" href="../services/likeness-agent/">Likeness Agent &rarr;</a></article>
<article class="card"><div class="tag">Research</div><h3>Observatory</h3><p>The evidence catalog behind Verify / Protect / Monetize — updated from daily research.</p><a class="more" href="../observatory/">Open the Observatory &rarr;</a></article>
<article class="card"><div class="tag">Workbench</div><h3>All free tools</h3><p>Every interactive tool and resource, filterable — including the research calculators behind this page.</p><a class="more" href="../tools/">Open the Workbench &rarr;</a></article>
</div>
<p style="margin-top:32px">More tools land here weekly from our daily identity and likeness research. If you need help with a live case, <a href="../services/likeness-agent/">talk to the Likeness Agent team</a>.</p>
<script>
document.getElementById('hashfile').addEventListener('change',async e=>{const f=e.target.files[0];if(!f)return;const b=await f.arrayBuffer();const d=await crypto.subtle.digest('SHA-256',b);document.getElementById('hashout').textContent='SHA-256: '+[...new Uint8Array(d)].map(x=>x.toString(16).padStart(2,'0')).join('')+' ('+f.size+' bytes, computed locally)';});
document.getElementById('cgen').addEventListener('click',()=>{const n=document.getElementById('cname').value,s=document.getElementById('cscope').value,x=document.getElementById('cexp').value;document.getElementById('cout').textContent='CONSENT RECEIPT\nI, '+n+', consent to the following uses of my likeness: '+s+'.\nExpires: '+x+'. This consent is revocable at any time; revocation stops new generation and licensing.\nDate: '+new Date().toISOString().slice(0,10);});
document.getElementById('tgen').addEventListener('click',()=>{const n=document.getElementById('tname').value,u=document.getElementById('turl').value;document.getElementById('tout').textContent='To the platform trust and safety team,\nI, '+n+', did not consent to the use of my likeness at: '+u+'\nPlease remove it and confirm removal. I can provide identity verification on request.\nDate: '+new Date().toISOString().slice(0,10);});
</script>
</div></section></main>
"##.to_string()
}

fn assetid_beta_body() -> String {
    r##"<main>
<section><div class="wrap">
<div class="eyebrow">AssetID &bull; Beta / WIP &bull; Benchmark catalog</div>
<h1 style="font-size:clamp(38px,6vw,60px)">AssetID benchmark catalog (beta)</h1>
<p class="lede">First-run benchmark catalog for the unified AssetID build. Continuously updated resource: every stage, asset type and copy generation asks one question — can we still read who owns it, confidently enough to notify the owner their asset is being used? Soft binding recovers a candidate, never auto-assigns ownership. Similarity is not registration. Signatures authenticate records, not identity or consent.</p>
<h2 style="margin-top:40px">Dimensions</h2>
<p>Asset types: picture (current), video, audio, article/text, code, 3D/model, dataset. Stages: Identify, Verify, Protect, Recognize, Notify, Monetize. Generations: G0 original, G1 platform upload, G2 screenshot/re-encode, G3 edit, G4 derivative, G5 adversarial, G-clone synthetic clone, G-context asset inside other content, G1000 1000-generation lineage resilience.</p>
<h2 style="margin-top:40px">First run results (synthetic, labelled)</h2>
<div class="grid c3">
<article class="card"><div class="tag">Picture &bull; Watermark</div><h3>Ownership read G0-G5</h3><p>10/10 at every synthetic generation, confidence ~0.999. Caveat: noise/quantization proxies are easy for spread-spectrum; real JPEG/resize/crop benchmark next.</p></article>
<article class="card"><div class="tag">Picture &bull; Matcher v2</div><h3>Multi-hash separation</h3><p>Brightness, noise, quantize, resize50: same-image 0.98-1.00 vs different-image max 0.75. Full-frame crop fails; region variants exist for crops.</p></article>
<article class="card"><div class="tag">Baseline</div><h3>PDQ comparison</h3><p>PDQ-style 256-bit baseline separates on synthetic, thinner margin than v2 here. Real-photo benchmark decides; no product claim yet.</p></article>
</div>
<h2 style="margin-top:40px">Standards pinned</h2>
<p>C2PA 2.5 soft binding (candidate recovery only), ISO 24138 ISCC (similarity, not ownership), PDQ/TMK baselines, AudioSeal/OmniSeal references. Our watermark/blockhash are private soft bindings, not yet on the C2PA approved list (87 algorithms checked).</p>

<h2 style="margin-top:40px">Use the beta now — fingerprint and compare, in your browser</h2>
<p>Nothing is uploaded. Pick your original, get its SHA-256 and perceptual fingerprints. Pick a suspect copy, compare: near-duplicate score with the same separation logic as the benchmark. This recovers a candidate match; it does not assign ownership.</p>
<div class="grid c3">
<article class="card"><div class="tag">Runs here</div><h3>1. Your original</h3><input type="file" id="orig" accept="image/*"><pre id="origout" style="white-space:pre-wrap;word-break:break-all"></pre></article>
<article class="card"><div class="tag">Runs here</div><h3>2. Suspect copy</h3><input type="file" id="sus" accept="image/*"><pre id="susout" style="white-space:pre-wrap;word-break:break-all"></pre></article>
<article class="card"><div class="tag">Beta verdict</div><h3>Compare</h3><button type="button" id="cmp">Compare fingerprints</button><pre id="cmpout" style="white-space:pre-wrap"></pre></article>
</div>
<script>
let F={};
async function fp(file){const buf=await file.arrayBuffer();const d=await crypto.subtle.digest('SHA-256',buf);
 const sha=[...new Uint8Array(d)].map(x=>x.toString(16).padStart(2,'0')).join('');
 const bmp=await createImageBitmap(file);
 const gray=(tw,th)=>{const c=document.createElement('canvas');c.width=tw;c.height=th;const x=c.getContext('2d');x.drawImage(bmp,0,0,tw,th);const px=x.getImageData(0,0,tw,th).data;const o=[];for(let i=0;i<px.length;i+=4)o.push(0.299*px[i]+0.587*px[i+1]+0.114*px[i+2]);return o;};
 const hex=b=>{let s='';for(let i=0;i<b.length;i+=4)s+=((+b[i]<<3)|(+b[i+1]<<2)|(+b[i+2]<<1)|+b[i+3]).toString(16);return s;};
 const g8=gray(8,8),mean=g8.reduce((a,b)=>a+b,0)/64,ahash=hex(g8.map(v=>v>mean));
 const g9=gray(9,8),db=[];for(let y=0;y<8;y++)for(let x=0;x<8;x++)db.push(g9[y*9+x+1]>g9[y*9+x]);const dhash=hex(db);
 const g16=gray(16,16),med=[...g16].sort((a,b)=>a-b)[128],blockhash=hex(g16.map(v=>v>med));
 return{sha,ahash,dhash,blockhash};}
const show=(id,f)=>document.getElementById(id).textContent='SHA-256 '+f.sha+'\naHash '+f.ahash+'\ndHash '+f.dhash+'\nblockhash '+f.blockhash;
document.getElementById('orig').addEventListener('change',async e=>{F.orig=await fp(e.target.files[0]);show('origout',F.orig);});
document.getElementById('sus').addEventListener('change',async e=>{F.sus=await fp(e.target.files[0]);show('susout',F.sus);});
const ham=(a,b)=>{let n=0;for(let i=0;i<a.length;i++){let x=parseInt(a[i],16)^parseInt(b[i],16);while(x){n+=x&1;x>>=1;}}return n;};
document.getElementById('cmp').addEventListener('click',()=>{const o=document.getElementById('cmpout');
 if(!F.orig||!F.sus){o.textContent='Pick both images first.';return;}
 if(F.orig.sha===F.sus.sha){o.textContent='Exact copy: SHA-256 identical.';return;}
 const score=0.4*(1-ham(F.orig.dhash,F.sus.dhash)/64)+0.4*(1-ham(F.orig.blockhash,F.sus.blockhash)/256)+0.2*(1-ham(F.orig.ahash,F.sus.ahash)/64);
 o.textContent='Near-duplicate score: '+score.toFixed(3)+'\n'+(score>=0.85?'Strong candidate match — hold for owner review, do not auto-assign ownership.':score>=0.7?'Possible match — review manually.':'No match at beta thresholds.');});
</script>
<p style="margin-top:32px">Internal version: AssetID unified v2.0.1-beta (recognizer multi-hash v2, watermark v1, benchmark catalog v1). Main AssetID Cloudflare/GitHub updates only when a version is worth promoting. <a href="../">Back to Protect</a></p>
</div></section></main>
"##.to_string()
}

fn about_body() -> String {
    r##"<main>
<section><div class="wrap">
<div class="eyebrow">About</div>
<h1 style="font-size:clamp(38px,6vw,60px)">About Authentic Human</h1>
<p class="lede">Verify. Protect. Monetize. <strong>The human in the loop.</strong> A creative AI agency in Houston, TX, since 2018 (Jukebox &rarr; Music AI), building tools that make authentic humans impossible to replace.</p>
<p>The statement behind it all is the paper: <a href="../services/likeness-agent/bearer-bond/"><strong>Your Face Is a Bearer Bond</strong> — verified origin in the age of free copies</a>.</p>
</div></section>
<section id="value"><div class="wrap">
<div class="eyebrow">Value</div>
<h2>Free tools. Private AI. Pay when you sell.</h2>
<div class="grid c2">
<div class="card"><h3>Free platform tools</h3><p>Websites, ticketing, CRM and email on an open platform — free until you start charging your customers.</p></div>
<div class="card"><h3>Private / local AI</h3><p>Models run on hardware you control. Your likeness, voice and data are never trained on.</p></div>
<div class="card"><h3>No enterprise SaaS rent</h3><p>The incumbent stack runs about $2,025/mo at real scale (our market research, 2026). Our platform is the free alternative underneath.</p></div>
<div class="card"><h3>Knowledge is everywhere</h3><p>Implementation is what gets you success. Original ideas and follow-through are the core value of an authentic human.</p></div>
</div>
</div></section>
<section id="system"><div class="wrap">
<div class="eyebrow">System</div>
<h2>One platform, watched end to end</h2>
<p>An Odoo core (CRM, websites, eCommerce, events, invoicing) connected by APIs to a home AI factory, code and edge, communications, money rails, and a watched node at the client site. The full master map is on the <a href="../#diagram">home page</a>.</p>
<div class="grid c3">
<div class="tile"><div class="tag">Pillar 01</div><h3>Authenticity</h3><p>Make human authenticity — physically and creatively — the most valuable currency there is.</p></div>
<div class="tile"><div class="tag">Pillar 02</div><h3>Storytelling</h3><p>One idea becomes social, PR, ebook, audio, music and poster.</p></div>
<div class="tile"><div class="tag">Pillar 03</div><h3>Forecasting Instability &amp; Simulation</h3><p>Simulation and research on what AI does to jobs, markets and politics — before it does it.</p></div>
</div>
</div></section>
<section id="governance"><div class="wrap">
<div class="eyebrow">Governance</div>
<h2>Governance is a product feature here</h2>
<div class="grid c2">
<article class="tile"><h3>C2PA provenance policy</h3><p>Every asset we produce carries Content Credentials. If no manifest — we didn't make it.</p></article>
<article class="tile"><h3>Model Card</h3><p>Training data: none of yours. Ever. Local inference only for client work.</p></article>
<article class="tile"><h3>NIST AI RMF + WCAG 2.2 AA</h3><p>Map, Measure, Manage, Govern — plus digital accessibility as a requirement.</p></article>
<article class="tile"><h3>AI Disclosure TOS</h3><p>A copyable disclosure for your own contracts — the same one we run under.</p></article>
</div>
<p style="margin-top:18px"><a class="btn" href="../governance/">Read the full Governance page &rarr;</a></p>
</div></section>
<section id="staff"><div class="wrap">
<div class="eyebrow">Staff</div>
<h2>Who runs it</h2>
<div class="grid c2">
<article class="card"><div class="tag">Owner / Creator</div><h3>Oscar</h3><p>Owner and creator of Authentic Human, Houston, TX. One human in the loop, by design.</p></article>
</div>
</div></section>
<section id="partnerships"><div class="wrap">
<div class="eyebrow">Partnerships</div>
<h2>Partners &amp; platforms</h2>
<div class="grid c2">
<article class="tile"><h3>Google Co-Scientist</h3><p>Research collaborator platform for the discovery work.</p></article>
<article class="tile"><h3>odoo.sh</h3><p>The open platform underneath the free tools — CRM, websites, events, eCommerce — with deployment and staging for Odoo builds.</p></article>
<article class="tile"><h3>Harmony ONE</h3><p>The blockchain protocol in our money and provenance rails.</p></article>
</div>
<p style="margin-top:18px">We heavily use <strong>Muse</strong>, <strong>Gemini</strong> and <strong>OpenAI</strong> — the human in the loop decides.</p>
</div></section>
<section id="contact"><div class="wrap">
<div class="eyebrow">Contact</div>
<h2>Text us</h2>
<p>Fastest is WhatsApp — tell us what you want answered and a little about you. It goes straight to the founder in Houston, TX.</p>
<div class="cta-row"><a class="btn primary" href="https://wa.me/17134109994" target="_blank" rel="noopener">WhatsApp us &rarr;</a><a class="btn" href="mailto:message+about@pjrny.com">Email &rarr;</a></div>
<p style="margin-top:18px"><strong>Talk to an agent instead?</strong> Our projects are built with AI agents working alongside the founder, connected through a private agent gateway. If you would rather contact an AI that is working on a project for us — or plug your own agent into ours — text or email us and ask for agent access; we will set up the connection.</p>
</div></section>
</main>
"##.to_string()
}

// ---------------------------------------------------------------------------
// Governance page (no people, no placeholder signatures — policy only)
// ---------------------------------------------------------------------------

fn governance_body() -> String {
    r##"<main>
<section><div class="wrap">
<div class="eyebrow">Governance &bull; Authentic Human</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Governance</h1>
<p class="lede">How we handle likeness, data and AI output — in public, in writing. No client data in training. Ever. A human in the loop for every release.</p>
<div><span class="chip">C2PA: policy on every asset</span><span class="chip">Local first: client data stays put</span><span class="chip">Train on client data: NEVER</span></div>
</div></section>
<section><div class="wrap">
<div class="eyebrow">B &bull; C2PA Manifesto</div>
<h2>If no manifest &rarr; we didn't make it</h2>
<p>Every asset we produce gets Content Credentials. Not a sticker: a cryptographic manifest bonded to the file at creation. We sign in Houston, anyone can verify anywhere. If an asset claiming to be ours has no manifest, we didn't make it.</p>
<p>Verification tooling is the open C2PA standard: <span class="mono">c2patool --verify asset.jpg</span> shows the manifest, the actions taken, and the issuer. This page states the policy; each asset carries its own proof.</p>
</div></section>
<section><div class="wrap">
<div class="eyebrow">C &bull; Model Card</div>
<h2>Training data: none of yours</h2>
<table>
<tr><th>Component</th><th>Purpose</th><th>Data handling</th></tr>
<tr><td>Whisper.cpp (local)</td><td>Transcription / dubbing</td><td>Self-hosted, no data leaves our machines, working audio held in memory only</td></tr>
<tr><td>pyannote (local fork)</td><td>Speaker diarization</td><td>Local inference; speaker embeddings are ephemeral and deleted after the job</td></tr>
<tr><td>CLIP / SigLIP (local)</td><td>Likeness search</td><td>Local inference only; no vector database retention without consent</td></tr>
<tr><td>Foundation models</td><td>Caption, alt-text, summarization</td><td>Inference only; no fine-tuning on client likeness, film or event data</td></tr>
</table>
<h3 style="margin-top:24px">Opt-out policy</h3>
<p>All clients are automatically opted out of training. Any model-improvement use requires written opt-in, compensated. We keep a do-not-train registry. No dark patterns.</p>
<h3>What we don't do</h3>
<ul class="tight">
<li>No scraping festival submissions for training.</li>
<li>No training on patron or customer emails.</li>
<li>No biometric storage without documented consent.</li>
<li>No offshore labeling of sensitive likeness data.</li>
</ul>
<h3>Retention &amp; locality</h3>
<ul class="tight">
<li>Self-hosted in Houston, TX where possible; US-based infrastructure otherwise.</li>
<li>Client data deleted per the retention policy in your agreement — default 30 days after delivery.</li>
<li>Embeddings are ephemeral and are not persisted across jobs without consent.</li>
<li>Audit logs are retained, access-controlled, so provenance claims can be checked later.</li>
</ul>
</div></section>
<section><div class="wrap">
<div class="eyebrow">D &bull; Ethics / OrgLogic</div>
<h2>NIST AI RMF + OAI.co + digital ADA</h2>
<div class="grid c3">
<div class="tile"><h3>NIST AI RMF</h3><p><strong>Map</strong> the controls for likeness, festival and patron data. <strong>Measure</strong> bias and error — e.g. transcription accuracy across accents. <strong>Manage</strong> with human-review triggers for low confidence and any likeness of minors. <strong>Govern</strong> with a quarterly governance review and a full audit trail.</p></div>
<div class="tile"><h3>OAI.co alignment</h3><p>Model: inference only, no fine-tuning on client work. Data: no client data in training, ever. Human oversight: a human in the loop for all public-facing likeness use.</p></div>
<div class="tile"><h3>Digital ADA — WCAG 2.2 AA</h3><p>Caption-first media, screen-reader testing, keyboard navigation, 200% zoom, reduced motion respected, alt text on imagery — including the free tools we ship for clients.</p></div>
</div>
<h3 style="margin-top:24px">Risk matrix</h3>
<table>
<tr><th>Risk level</th><th>Examples</th><th>Handling</th></tr>
<tr><td>Low &rarr; automated</td><td>Automated captioning, transcription</td><td>Runs automatically, spot-checked</td></tr>
<tr><td>High &rarr; human review</td><td>Likeness search, public distribution, minors</td><td>Nothing ships without a human review</td></tr>
</table>
<p>Data is processed in the US, self-hosted in Texas where possible. Labeling, when needed, is done by reviewers under NDA in Houston.</p>
</div></section>
<section><div class="wrap">
<div class="eyebrow">E &bull; AI Disclosure</div>
<h2>AI Disclosure &amp; Data Use — copy this</h2>
<p>Copy-paste for your own contracts and counsel (MSA appendix-ready):</p>
<pre class="copy">AI Disclosure &amp; Data Use: Authentic Human and its projects do not train any AI model on client data, likeness, film submissions, or patron data. Ever. All assets include C2PA Content Credentials. Client data is processed locally or in US-based infrastructure and deleted per the retention policy in your agreement. You may opt out of all analytics. Contact: governance@authentichuman.co</pre>
</div></section>
</main>
"##.to_string()
}

// ---------------------------------------------------------------------------
// Service + blog pages
// ---------------------------------------------------------------------------

fn service_body(s: &Service) -> String {
    let mut proc = String::new();
    for p in s.process { proc.push_str(&format!("<li>{}</li>", p)); }
    let mut price = String::new();
    for p in s.pricing { price.push_str(&format!("<li>{}</li>", p)); }
    // The Likeness Agent page carries a card for the research workbench —
    // the paper behind the service, hosted in this service's own area at
    // services/likeness-agent/bearer-bond/ (see bearer_bond_page()).
    let research = if s.slug == "likeness-agent" {
        r##"<h3>The research behind it</h3>
<article class="card"><h3>Your Face Is a Bearer Bond — the research workbench</h3>
<p>The research behind the Likeness Agent: the full paper on how verified human origin becomes a priced asset as copies become free. Run the scenarios, explore the audit, download the current paper.</p>
<a class="more" href="bearer-bond/">Open the research workbench &rarr;</a></article>
"##
    } else {
        ""
    };
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; {tag}</div>
<h1 style="font-size:clamp(34px,5.4vw,56px)">{title}</h1>
<p class="lede">{hook}</p>
<h3>Who this is for</h3><p>{icp}</p>
<h3>The pain</h3><p>{pain}</p>
<h3>How it works</h3><ol>{proc}</ol>
<h3>Pricing — the model</h3><ul class="tight">{price}</ul>
<h3>Proof</h3><p>{case}</p>
{links}
{research}
<h3>Next step</h3><p>{cta} — or just reach out, it goes straight to the founder (Houston, TX):</p>
{contact}
{sales}
<p><a href="../../#services">&larr; All services</a></p>
</div></section></main>
"##,
        tag = s.tag, title = s.title, hook = s.hook, icp = s.icp, pain = s.pain,
        proc = proc, price = price, case = s.case, cta = s.cta,
        links = links_row(s.links), contact = contact_cta(s.name, s.slug),
        sales = sales_cta(s.name, s.slug),
        research = research
    )
}

fn blog_body(b: &Blog) -> String {
    let mut rows = String::new();
    for (k, v) in b.tools { rows.push_str(&format!("<tr><th>{}</th><td>{}</td></tr>", k, v)); }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Playbook chapter &bull; {niche} &bull; {maker}</div>
<h1 style="font-size:clamp(34px,5.4vw,56px)">{niche}</h1>
<p class="texture">Hero — drastic difference: {texture}</p>
<p class="lede">{hook}</p>
<h3>Who is this for?</h3><p>{who}</p>
<h3>Who makes this?</h3><p>{maker} — the team behind the projects in this niche, writing up what actually worked.</p>
<h3>Problem — the big shift</h3><p>{problem}</p>
<h3>Losers + common mistakes</h3><p>{losers}</p>
<h3>Recommended approach</h3><p>{approach}</p>
<h3>Example + comparison</h3><p>{example}</p>
<h3>Winners + benefits</h3><p>{winners}</p>
<h3>Actionable tip — free tools list</h3>
<table>{rows}</table>
{links}
<h3 style="margin-top:24px">Next step</h3><p>{cta}</p>
{contact}
<p><a href="../../playbooks/">All segment playbooks &rarr;</a> &bull; <a href="../../lab/?f=playbook">Playbooks in the Lab &rarr;</a></p>
</div></section></main>
"##,
        niche = b.niche, maker = b.maker, texture = b.texture, hook = b.hook, who = b.who,
        problem = b.problem, losers = b.losers, approach = b.approach, example = b.example,
        winners = b.winners, rows = rows, cta = b.cta,
        links = links_row(b.links), contact = contact_cta(&format!("{} playbook", b.niche), b.slug)
    )
}

fn blog_index_body(link_prefix: &str) -> String {
    let mut cards = String::new();
    for b in BLOGS {
        cards.push_str(&format!(
            r##"<article class="card"><div class="tag">{maker}</div><h3>{niche}</h3><p>{hook}</p><p class="texture">Hero: {texture}</p><a class="more" href="{prefix}{slug}/">Read the playbook &rarr;</a></article>"##,
            maker = b.maker, niche = b.niche, hook = b.hook, texture = b.texture, slug = b.slug, prefix = link_prefix
        ));
    }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Playbooks by industry</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Free tools. Real playbooks.</h1>
<p class="lede">One playbook per industry — the big shift, who loses and why, the approach, a real example, and the free tools list. Knowledge is everywhere; implementation is what gets you success.</p>
<div class="grid c3">{cards}</div>
</div></section></main>
"##,
        cards = cards
    )
}

// ---------------------------------------------------------------------------
// The Observatory — the research catalog. Data lives in data/observatory.tsv
// (one tab-separated row per finding; see README for the column contract).
// The weekly research watch appends rows; nothing here is fetched at runtime.
// ---------------------------------------------------------------------------

const OBSERVATORY_TSV: &str = include_str!("../data/observatory.tsv");

struct ObsEntry {
    id: String,
    date: String,
    section: String,
    title: String,
    claim: String,
    key_fact: String,
    stance: String,
    status: String,
    source_name: String,
    source_type: String,
    peer_reviewed: String,
    evidence: String,
    confidence: String,
    importance: u8,
    tags: String,
    url: String,
    country: String,
    datasets: String,
    mission_fit: String,
    keep_digging: String,
    analysis: String,
}

fn obs_parse() -> Vec<ObsEntry> {
    let mut out = Vec::new();
    for (i, line) in OBSERVATORY_TSV.lines().enumerate() {
        if i == 0 || line.trim().is_empty() { continue; }
        let f: Vec<&str> = line.split('\t').collect();
        assert!(f.len() == 21, "observatory.tsv line {} has {} fields, expected 21", i + 1, f.len());
        out.push(ObsEntry {
            id: f[0].into(), date: f[1].into(), section: f[2].into(), title: f[3].into(),
            claim: f[4].into(), key_fact: f[5].into(), stance: f[6].into(), status: f[7].into(),
            source_name: f[8].into(), source_type: f[9].into(), peer_reviewed: f[10].into(),
            evidence: f[11].into(), confidence: f[12].into(),
            importance: f[13].parse().unwrap_or(0), tags: f[14].into(), url: f[15].into(),
            country: f[16].into(), datasets: f[17].into(), mission_fit: f[18].into(),
            keep_digging: f[19].into(), analysis: f[20].into(),
        });
    }
    out
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The Observatory catalog as JSON, emitted next to the Bearer Bond
/// workbench page (services/likeness-agent/bearer-bond/observatory.json)
/// so the workbench's "Insert from the Observatory" panel can offer
/// every catalogued finding for the run queue. Same build-time data as
/// the Observatory page (obs_parse()); nothing is fetched at build time.
fn observatory_json() -> String {
    let entries = obs_parse();
    let mut out = String::from("[\n");
    for (i, e) in entries.iter().enumerate() {
        out.push_str(&format!(
            "{{\"id\":\"{}\",\"date\":\"{}\",\"section\":\"{}\",\"title\":\"{}\",\"claim\":\"{}\",\"key_fact\":\"{}\",\"stance\":\"{}\",\"status\":\"{}\",\"source\":\"{}\",\"confidence\":\"{}\",\"importance\":{},\"url\":\"{}\",\"mission_fit\":\"{}\"}}",
            json_esc(&e.id), json_esc(&e.date), json_esc(&e.section),
            json_esc(&e.title), json_esc(&e.claim), json_esc(&e.key_fact),
            json_esc(&e.stance), json_esc(&e.status), json_esc(&e.source_name),
            json_esc(&e.confidence), e.importance, json_esc(&e.url),
            json_esc(&e.mission_fit),
        ));
        if i + 1 < entries.len() { out.push(','); }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

fn obs_section_name(code: &str) -> &'static str {
    match code {
        "A" => "A — Identification",
        "B" => "B — Protection / Quantum",
        "D" => "D — Monetization",
        "S" => "Storytelling",
        "E" => "E — Simulation",
        "F" => "F — Taxonomy",
        _ => "Other",
    }
}

fn obs_status_label(status: &str) -> &'static str {
    match status {
        "dossier" => "DOSSIER — BASELINE",
        "paper" => "IN PAPER",
        "watch-pending" => "WATCH — PENDING REVIEW",
        "watch-skip" => "RECOMMENDED SKIP",
        _ => "CATALOGUED",
    }
}

fn obs_stance_label(stance: &str) -> String {
    match stance {
        "FOR" => "FOR H1".to_string(),
        "AGAINST" => "AGAINST H1".to_string(),
        other => other.to_string(),
    }
}

const OBS_JS: &str = r##"
(function () {
  var q = document.getElementById("obs-q");
  var count = document.getElementById("obs-count");
  var rows = Array.prototype.slice.call(document.querySelectorAll(".obs-row"));
  var sel = {};
  ["section", "stance", "status", "type", "conf", "imp", "tag", "country", "fit", "domain", "kind"].forEach(function (k) {
    sel[k] = document.getElementById("obs-" + k);
  });
  function apply() {
    var query = (q.value || "").toLowerCase();
    var shown = 0;
    rows.forEach(function (r) {
      var ok = true;
      if (query && r.getAttribute("data-text").indexOf(query) < 0) ok = false;
      if (sel.section.value && r.getAttribute("data-section") !== sel.section.value) ok = false;
      if (sel.stance.value && r.getAttribute("data-stance") !== sel.stance.value) ok = false;
      if (sel.status.value && r.getAttribute("data-status") !== sel.status.value) ok = false;
      if (sel.type.value && r.getAttribute("data-type") !== sel.type.value) ok = false;
      if (sel.conf.value && r.getAttribute("data-conf") !== sel.conf.value) ok = false;
      if (sel.imp.value && parseInt(r.getAttribute("data-imp"), 10) < parseInt(sel.imp.value, 10)) ok = false;
      if (sel.tag.value && (";" + r.getAttribute("data-tags") + ";").indexOf(";" + sel.tag.value + ";") < 0) ok = false;
      if (sel.country.value && r.getAttribute("data-country") !== sel.country.value) ok = false;
      if (sel.fit.value && r.getAttribute("data-fit") !== sel.fit.value) ok = false;
      if (sel.domain.value && r.getAttribute("data-domain") !== sel.domain.value) ok = false;
      if (sel.kind.value && r.getAttribute("data-kind") !== sel.kind.value) ok = false;
      r.style.display = ok ? "" : "none";
      if (ok) shown++;
    });
    count.textContent = shown + " of " + rows.length + " entries";
  }
  q.addEventListener("input", apply);
  Object.keys(sel).forEach(function (k) { sel[k].addEventListener("change", apply); });
  apply();
})();
"##;

fn observatory_body() -> String {
    let mut entries = obs_parse();
    // Default sort: importance desc, then date desc.
    entries.sort_by(|a, b| b.importance.cmp(&a.importance).then_with(|| b.date.cmp(&a.date)));

    let total = entries.len();
    let latest = entries.iter().map(|e| e.date.as_str()).max().unwrap_or("").to_string();
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for code in ["A", "B", "D", "S", "E", "F"] {
        counts.push((code, entries.iter().filter(|e| e.section == code).count()));
    }
    let mut count_line = format!("{} entries", total);
    for (code, n) in &counts {
        count_line.push_str(&format!(" &bull; {}: {}", obs_section_name(code), n));
    }
    count_line.push_str(&format!(" &bull; latest entry {}", latest));

    // Distinct source types + tags + countries for the filter selects (built from data).
    let mut types: Vec<String> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    let mut countries: Vec<String> = Vec::new();
    for e in &entries {
        if !types.contains(&e.source_type) { types.push(e.source_type.clone()); }
        if !e.country.is_empty() && !countries.contains(&e.country) { countries.push(e.country.clone()); }
        for t in e.tags.split(';') {
            let t = t.trim().to_string();
            if !t.is_empty() && !tags.contains(&t) { tags.push(t); }
        }
    }
    types.sort();
    tags.sort();
    countries.sort();
    let mut type_opts = String::from("<option value=\"\">All source types</option>");
    for t in &types { type_opts.push_str(&format!("<option value=\"{}\">{}</option>", esc(t), esc(t))); }
    let mut tag_opts = String::from("<option value=\"\">All tags</option>");
    for t in &tags { tag_opts.push_str(&format!("<option value=\"{}\">{}</option>", esc(t), esc(t))); }
    let mut country_opts = String::from("<option value=\"\">All countries</option>");
    for c in &countries { country_opts.push_str(&format!("<option value=\"{}\">{}</option>", esc(c), esc(c))); }

    let mut rows = String::new();
    for e in &entries {
        let text = format!("{} {} {} {} {} {} {} {}", e.title, e.claim, e.key_fact, e.source_name, e.tags, e.id, e.country, e.mission_fit).to_lowercase();
        let pr = match e.peer_reviewed.as_str() {
            "yes" => " &bull; peer-reviewed",
            "no" => " &bull; not peer-reviewed",
            _ => "",
        };
        let source = if e.url.is_empty() {
            esc(&e.source_name)
        } else {
            format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener\">{}</a>", esc(&e.url), esc(&e.source_name))
        };
        // analysis column: papers/<ID>.md = digest link; anything else is
        // analyst prose (most rows) and renders as text, never as a path.
        let analysis = if e.analysis.is_empty() {
            String::new()
        } else if e.analysis.starts_with("papers/") && e.analysis.ends_with(".md") {
            format!(" &bull; <a href=\"../{}\">Analysis &rarr;</a>", esc(&e.analysis))
        } else {
            format!("</p><p class=\"obs-meta\">Analysis: {}", esc(&e.analysis))
        };
        rows.push_str(&format!(
            r##"<article class="obs-row" data-section="{section}" data-stance="{stance}" data-status="{status}" data-type="{typ}" data-conf="{conf}" data-imp="{imp}" data-tags="{tags}" data-country="{country}" data-fit="{fit}" data-domain="{domain}" data-kind="{kind}" data-text="{text}">
<div><span class="mono">{date}</span> <span class="obs-badge">{secname}</span> <span class="obs-badge">{id}</span> <span class="obs-badge">{statuslabel}</span></div>
<h3>{title}</h3>
<p>{claim}</p>
<p class="obs-fact">Key fact: {fact}</p>
<p class="obs-meta">{stancelabel} &bull; {statuslabel} &bull; {typ}{pr} &bull; evidence: {evidence} &bull; confidence: {conf} &bull; importance: {imp}/5 &bull; country: {country} &bull; datasets: {datasets} &bull; mission fit: {fit} &bull; keep digging: {digging} &bull; tags: {tags} &bull; source: {source}{analysis}</p>
</article>
"##,
            section = esc(&e.section), stance = esc(&e.stance), status = esc(&e.status),
            typ = esc(&e.source_type), conf = esc(&e.confidence), imp = e.importance,
            tags = esc(&e.tags), text = esc(&text), date = esc(&e.date),
            secname = obs_section_name(&e.section), id = esc(&e.id),
            statuslabel = obs_status_label(&e.status), title = esc(&e.title),
            claim = esc(&e.claim), fact = esc(&e.key_fact),
            stancelabel = obs_stance_label(&e.stance), pr = pr,
            evidence = esc(&e.evidence), source = source,
            domain = obs_domain(e), kind = obs_kind(e),
            country = esc(&e.country), datasets = esc(&e.datasets),
            fit = esc(&e.mission_fit), digging = esc(&e.keep_digging),
            analysis = analysis
        ));
    }

    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">The Observatory &bull; Authentic Human research watch</div>
<h1 style="font-size:clamp(38px,6vw,60px)">The Observatory</h1>
<p class="lede">Authentic Human research watch: every finding we track on whether authenticity becomes the most valuable asset. Catalogued, rated, and open.</p>
<p class="mono" style="font-size:13px">{count_line}</p>
<p>The paper these findings feed: <a href="../services/likeness-agent/bearer-bond/"><strong>Your Face Is a Bearer Bond — the research workbench</strong></a> — run the scenarios behind the findings in the paper&rsquo;s interactive edition, or <a href="../services/likeness-agent/bearer-bond/paper.pdf">download the current paper (PDF)</a>.</p>
<p>Six sections, one question per section, every claim tested against its null. Entries marked <strong>WATCH — PENDING REVIEW</strong> are catalogued from the weekly watch and have <em>not</em> been adopted as findings — they sit here, rated, until they are approved, edited, or skipped. <strong>DOSSIER — BASELINE</strong> entries are the six founding research scans (30 Oct 2026). Importance runs 1–5: 5 moves a verdict, 1 is a footnote. Confidence reflects how the source was verified: primary source, measured test, or vendor claim.</p>
<div class="obs-tools">
<input type="search" id="obs-q" placeholder="Search titles, claims, facts, tags…" aria-label="Search the Observatory">
<label>Section <select id="obs-section"><option value="">All sections</option><option value="A">A — Identification</option><option value="B">B — Protection / Quantum</option><option value="D">D — Monetization</option><option value="S">Storytelling</option><option value="E">E — Simulation</option><option value="F">F — Taxonomy</option></select></label>
<label>Stance <select id="obs-stance"><option value="">Any stance</option><option value="FOR">FOR H1</option><option value="AGAINST">AGAINST H1</option><option value="MIXED">MIXED</option></select></label>
<label>Status <select id="obs-status"><option value="">Any status</option><option value="dossier">DOSSIER — BASELINE</option><option value="paper">IN PAPER</option><option value="watch-pending">WATCH — PENDING REVIEW</option><option value="watch-skip">RECOMMENDED SKIP</option></select></label>
<label>Source <select id="obs-type">{type_opts}</select></label>
<label>Confidence <select id="obs-conf"><option value="">Any confidence</option><option value="High">High</option><option value="Medium">Medium</option><option value="Low">Low</option></select></label>
<label>Importance <select id="obs-imp"><option value="">Any importance</option><option value="2">2+</option><option value="3">3+</option><option value="4">4+</option><option value="5">5 only</option></select></label>
<label>Tag <select id="obs-tag">{tag_opts}</select></label>
<label>Country <select id="obs-country">{country_opts}</select></label>
<label>Industry / domain <select id="obs-domain"><option value="">All industries</option><option value="events">Events &amp; festivals</option><option value="creators">Creators &amp; likeness</option><option value="campaigns">Campaigns &amp; political</option><option value="research">Research &amp; labs</option><option value="simulation">Simulation</option><option value="identity-protect">Identity / protect</option><option value="other">Other</option></select></label>
<label>Kind <select id="obs-kind"><option value="">All kinds</option><option value="tool">Tool / resource</option><option value="paper">Research paper</option><option value="law-official">Law / official</option><option value="other">Other</option></select></label>
<label>Mission fit <select id="obs-fit"><option value="">Any fit</option><option value="core">core</option><option value="adjacent">adjacent</option><option value="peripheral">peripheral</option></select></label>
</div>
<p class="obs-count" id="obs-count">{total} of {total} entries</p>
<div id="obs-list">
{rows}</div>
</div></section></main>
<script>{obs_js}</script>
"##,
        count_line = count_line, type_opts = type_opts, tag_opts = tag_opts,
        country_opts = country_opts,
        total = total, rows = rows, obs_js = OBS_JS
    )
}

// ---------------------------------------------------------------------------
// Generator
// ---------------------------------------------------------------------------

fn hex_rgb(h: &str) -> Option<(u8, u8, u8)> {
    let h = h.trim().strip_prefix('#')?;
    if h.len() != 6 { return None; }
    Some((
        u8::from_str_radix(&h[0..2], 16).ok()?,
        u8::from_str_radix(&h[2..4], 16).ok()?,
        u8::from_str_radix(&h[4..6], 16).ok()?,
    ))
}

fn mix_hex(a: &str, b: &str, t: f32) -> String {
    let (a, b) = match (hex_rgb(a), hex_rgb(b)) {
        (Some(a), Some(b)) => (a, b),
        _ => return a.to_string(),
    };
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    format!("#{:02X}{:02X}{:02X}", m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Motion ramps (prototype 2026-12-27): FIELD_A = fg -> accent family,
/// FIELD_B = line -> bg/surface family, derived from the theme's own
/// colors so every reality recolors the same colorless geometry.
/// TempleOS keeps the template's pure grayscale ramp.
fn theme_ramps(t: &Theme) -> ([String; 4], [String; 4]) {
    if t.slug == "templeos" {
        return (
            ["#0A0A0A".into(), "#2B2B2B".into(), "#5A5A5A".into(), "#8A8A8A".into()],
            ["#B8B8B8".into(), "#D8D8D8".into(), "#F2F2F2".into(), "#FFFFFF".into()],
        );
    }
    match t.slug {
        "lava-snow" => return (["#12060A".into(),"#A31612".into(),"#E63A17".into(),"#FF6A2A".into()],["#5A211B".into(),"#7D93B8".into(),"#B9C9E8".into(),"#EEF3FB".into()]),
        "desert-snow" => return (["#3A1E0C".into(),"#8A4A1F".into(),"#B45F24".into(),"#D07A33".into()],["#D8C3A8".into(),"#CFD8DE".into(),"#F4F6F8".into(),"#FFFFFF".into()]),
        "thundercloud-wheat" => return (["#14306E".into(),"#2456B8".into(),"#4A7FD4".into(),"#DFE9F5".into()],["#B7D96A".into(),"#5DA244".into(),"#1F7A3A".into(),"#FFF6D8".into()]),
        "organizer-event" => return (["#000000".into(),"#2E2A22".into(),"#A8842C".into(),"#B98A1E".into()],["#E5D9B8".into(),"#F7EFDC".into(),"#F7F0DF".into(),"#FFFDF6".into()]),
        _ => {}
    }
    if t.slug == "glassmorphism" {
        // line/surface are rgba(); B ramp from its body gradient instead.
        return (
            [t.fg.into(), mix_hex(t.fg, t.accent, 0.45), t.accent.into(), mix_hex(t.accent, t.bg, 0.35)],
            ["#B8D2FF".into(), "#D9E6FF".into(), "#E8E9F0".into(), "#F5E9C9".into()],
        );
    }
    let surface = if hex_rgb(t.surface).is_some() { t.surface } else { t.bg };
    let line = if hex_rgb(t.line).is_some() { t.line } else { t.bg };
    (
        [
            t.fg.to_string(),
            mix_hex(t.fg, t.accent, 0.45),
            t.accent.to_string(),
            mix_hex(t.accent, t.bg, 0.35),
        ],
        [
            line.to_string(),
            mix_hex(line, t.bg, 0.45),
            t.bg.to_string(),
            surface.to_string(),
        ],
    )
}

fn theme_css(t: &Theme) -> String {
    let (ra, rb) = theme_ramps(t);
    format!(
        "/* Authentic Human — theme: {name} ({slug})\n   {vibe} */\n:root{{\n--bg:{bg};\n--fg:{fg};\n--accent:{accent};\n--surface:{surface};\n--line:{line};\n--font-display:{fd};\n--font-body:{fb};\n--font-mono:{fm};\n--radius:{radius};\n--a1:{a1};--a2:{a2};--a3:{a3};--a4:{a4};\n--b1:{b1};--b2:{b2};--b3:{b3};--b4:{b4};\n}}\n{extra}\n",
        name = t.name, slug = t.slug, vibe = t.vibe, bg = t.bg, fg = t.fg, accent = t.accent,
        surface = t.surface, line = t.line, fd = t.font_display, fb = t.font_body,
        fm = t.font_mono, radius = t.radius, extra = t.extra,
        a1 = ra[0], a2 = ra[1], a3 = ra[2], a4 = ra[3],
        b1 = rb[0], b2 = rb[1], b3 = rb[2], b4 = rb[3]
    )
}

// ---------------------------------------------------------------------------
// Thoughts — long-form posts authored as markdown files in thoughts/.
// One .md file per post: front matter (title, slug, date, tags, summary,
// video, video_note) between --- lines, then a constrained markdown subset
// (## / ### headings, paragraphs, **bold**, *italic*, [text](url),
// ![alt](src), - lists, > blockquotes, --- rules, pipe tables, and
// :::scoreboard verdict blocks). Media for a post lives
// in thoughts/<slug>/ and is copied next to the rendered page in dist.
// A post may instead name `html_file:` in its front matter — a standalone
// HTML canvas in thoughts/<slug>/ that is served verbatim (plus a slim
// site nav strip) so interactive pieces keep their own dynamics.
// ---------------------------------------------------------------------------

struct Thought {
    title: String,
    slug: String,
    date: String,
    tags: Vec<String>,
    summary: String,
    video: String,
    video_note: String,
    html_file: String,
    body_md: String,
}

fn load_thoughts(root: &Path) -> Vec<Thought> {
    let dir = root.join("thoughts");
    let mut out: Vec<Thought> = Vec::new();
    if !dir.is_dir() { return out; }
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(&dir).expect("read thoughts") {
        let entry = entry.expect("thought entry");
        let p = entry.path();
        if p.extension().map(|e| e == "md").unwrap_or(false) { files.push(p); }
    }
    files.sort();
    for f in files {
        let raw = fs::read_to_string(&f).unwrap_or_else(|e| panic!("read {:?}: {}", f, e));
        let text = raw.replace("\r\n", "\n");
        if !text.starts_with("---\n") { continue; }
        let rest = &text[4..];
        let idx = match rest.find("\n---") { Some(i) => i, None => continue };
        let front = &rest[..idx];
        let after = &rest[idx + 4..];
        let body = after.strip_prefix('\n').unwrap_or(after);
        let mut t = Thought {
            title: String::new(),
            slug: f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
            date: String::new(), tags: Vec::new(), summary: String::new(),
            video: String::new(), video_note: String::new(), html_file: String::new(),
            body_md: body.trim_start().to_string(),
        };
        for line in front.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let v = v.trim().to_string();
                match k.trim() {
                    "title" => t.title = v,
                    "slug" => if !v.is_empty() { t.slug = v },
                    "date" => t.date = v,
                    "tags" => t.tags = v.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
                    "summary" => t.summary = v,
                    "video" => t.video = v,
                    "video_note" => t.video_note = v,
                    "html_file" => t.html_file = v,
                    _ => {}
                }
            }
        }
        out.push(t);
    }
    out.sort_by(|a, b| b.date.cmp(&a.date)); // newest first (ISO dates)
    out
}

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn parse_md_link(s: &str, start: usize) -> Option<(String, String, usize)> {
    // s[start..] begins just after "[" (link) or "![" (image)
    let close = s[start..].find("](")? + start;
    let label = s[start..close].to_string();
    let tstart = close + 2;
    let tend = s[tstart..].find(')')? + tstart;
    Some((label, s[tstart..tend].to_string(), tend + 1))
}

fn md_inline_e(t: &str) -> String {
    // t is already HTML-escaped; render the inline subset.
    let b = t.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if t[i..].starts_with("![") {
            if let Some((alt, src, next)) = parse_md_link(t, i + 2) {
                out.push_str(&format!("<img src=\"{}\" alt=\"{}\">",
                    src.replace('"', "&quot;"), alt.replace('"', "&quot;")));
                i = next; continue;
            }
        }
        if b[i] == b'[' {
            if let Some((label, href, next)) = parse_md_link(t, i + 1) {
                out.push_str(&format!("<a href=\"{}\">{}</a>",
                    href.replace('"', "&quot;"), md_inline_e(&label)));
                i = next; continue;
            }
        }
        if t[i..].starts_with("**") {
            if let Some(end) = t[i + 2..].find("**") {
                if end > 0 {
                    out.push_str("<strong>");
                    out.push_str(&md_inline_e(&t[i + 2..i + 2 + end]));
                    out.push_str("</strong>");
                    i += end + 4; continue;
                }
            }
        }
        if b[i] == b'*' {
            if let Some(end) = t[i + 1..].find('*') {
                if end > 0 {
                    out.push_str("<em>");
                    out.push_str(&t[i + 1..i + 1 + end]);
                    out.push_str("</em>");
                    i += end + 2; continue;
                }
            }
        }
        let ch = t[i..].chars().next().unwrap();
        out.push_str(&t[i..i + ch.len_utf8()]);
        i += ch.len_utf8();
    }
    out
}

fn md_inline(s: &str) -> String { md_inline_e(&esc_html(s)) }

/// Verdict bucket for a scoreboard row: (data-v key, filter-chip label).
/// The displayed verdict keeps its full wording; the bucket only drives
/// the filter. Prefix rules cover the dossiers' verdict vocabulary.
fn sb_bucket(verdict: &str) -> (&'static str, &'static str) {
    if verdict.starts_with("Supported") { ("sup", "Supported") }
    else if verdict.starts_with("Mixed") { ("mix", "Mixed") }
    else if verdict.starts_with("Unsupported") { ("uns", "Unsupported") }
    else if verdict.starts_with("Doesn't exist") || verdict.starts_with("Does not exist") { ("dne", "Doesn't exist") }
    else if verdict.starts_with("Documented") { ("doc", "Documented") }
    else if verdict.starts_with("Not proven") { ("np", "Not proven") }
    else { ("oth", "Other") }
}

const SB_SCRIPT: &str = r##"<script>
document.querySelectorAll('.sb-board').forEach(function(b){
  b.querySelectorAll('.sb-chip').forEach(function(ch){
    ch.addEventListener('click',function(){
      b.querySelectorAll('.sb-chip').forEach(function(c){c.classList.remove('on')});
      ch.classList.add('on');
      var f=ch.getAttribute('data-f');
      b.querySelectorAll('.sb-row').forEach(function(r){r.style.display=(f==='all'||r.getAttribute('data-v')===f)?'':'none'});
    });
  });
});
</script>
"##;

fn md_render(md: &str) -> String {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.is_empty() { i += 1; continue; }
        if t == "---" { out.push_str("<hr>\n"); i += 1; continue; }
        if let Some(h) = t.strip_prefix("### ") { out.push_str(&format!("<h3>{}</h3>\n", md_inline(h.trim()))); i += 1; continue; }
        if let Some(h) = t.strip_prefix("## ") { out.push_str(&format!("<h2>{}</h2>\n", md_inline(h.trim()))); i += 1; continue; }
        if let Some(h) = t.strip_prefix("# ") { out.push_str(&format!("<h2>{}</h2>\n", md_inline(h.trim()))); i += 1; continue; }
        if t.starts_with("![") {
            // Figure; an italic-only line right after it becomes the caption.
            let img = md_inline(t);
            let mut caption: Option<String> = None;
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() { j += 1; }
            if j < lines.len() {
                let c = lines[j].trim();
                if c.starts_with('*') && c.ends_with('*') && !c.starts_with("**") && c.len() > 2 {
                    caption = Some(c[1..c.len() - 1].to_string());
                }
            }
            match caption {
                Some(c) => { out.push_str(&format!("<figure>{}<figcaption>{}</figcaption></figure>\n", img, md_inline(&c))); i = j + 1; }
                None => { out.push_str(&format!("<figure>{}</figure>\n", img)); i += 1; }
            }
            continue;
        }
        if t == ":::scoreboard" {
            // Verdict scoreboard: one claim per line until ":::",
            // "Claim | Verdict | Strongest citation" per row. Rendered
            // with filter chips (see SB_SCRIPT, appended by thought_body).
            i += 1;
            let mut rows = String::new();
            let mut present: Vec<(&'static str, &'static str)> = Vec::new();
            while i < lines.len() && lines[i].trim() != ":::" {
                let row = lines[i].trim();
                i += 1;
                if row.is_empty() { continue; }
                let parts: Vec<&str> = row.splitn(3, " | ").collect();
                if parts.len() < 2 { continue; }
                let verdict = parts[1].trim();
                let (key, label) = sb_bucket(verdict);
                if !present.iter().any(|(k, _)| *k == key) { present.push((key, label)); }
                let cite = if parts.len() > 2 { parts[2].trim() } else { "" };
                rows.push_str(&format!(
                    "<div class=\"sb-row\" data-v=\"{}\"><div class=\"sb-claim\">{}</div><span class=\"sb-pill sb-{}\">{}</span><div class=\"sb-cite\">{}</div></div>\n",
                    key, md_inline(parts[0].trim()), key, esc_html(verdict), md_inline(cite)));
            }
            if i < lines.len() { i += 1; } // consume the closing :::
            let order = ["sup", "mix", "uns", "dne", "doc", "np", "oth"];
            let mut chips = String::from("<button type=\"button\" class=\"sb-chip on\" data-f=\"all\">All claims</button>");
            for k in order {
                if let Some((_, label)) = present.iter().find(|(pk, _)| *pk == k) {
                    chips.push_str(&format!("<button type=\"button\" class=\"sb-chip\" data-f=\"{}\">{}</button>", k, label));
                }
            }
            out.push_str(&format!("<div class=\"sb-board\"><div class=\"sb-filters\">{}</div>\n{}</div>\n", chips, rows));
            continue;
        }
        if t.starts_with('|') {
            // Pipe table: header row, a |---|---| separator row, body rows.
            let mut raw_rows: Vec<Vec<String>> = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                let r = lines[i].trim().trim_matches('|');
                raw_rows.push(r.split('|').map(|c| c.trim().to_string()).collect());
                i += 1;
            }
            let is_sep = |r: &Vec<String>| !r.is_empty() && r.iter().all(|c| {
                let c = c.trim().trim_matches(':');
                !c.is_empty() && c.chars().all(|ch| ch == '-')
            });
            out.push_str("<table>\n");
            let mut body_start = 0;
            if raw_rows.len() >= 2 && is_sep(&raw_rows[1]) {
                out.push_str("<thead><tr>");
                for c in &raw_rows[0] { out.push_str(&format!("<th>{}</th>", md_inline(c))); }
                out.push_str("</tr></thead>\n");
                body_start = 2;
            }
            out.push_str("<tbody>\n");
            for r in &raw_rows[body_start..] {
                if is_sep(r) { continue; }
                out.push_str("<tr>");
                for c in r { out.push_str(&format!("<td>{}</td>", md_inline(c))); }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody></table>\n");
            continue;
        }
        if t.starts_with("- ") {
            out.push_str("<ul>\n");
            while i < lines.len() && lines[i].trim().starts_with("- ") {
                out.push_str(&format!("<li>{}</li>\n", md_inline(lines[i].trim()[2..].trim())));
                i += 1;
            }
            out.push_str("</ul>\n");
            continue;
        }
        if t.starts_with("> ") {
            let mut q = String::new();
            while i < lines.len() && lines[i].trim().starts_with("> ") {
                if !q.is_empty() { q.push(' '); }
                q.push_str(lines[i].trim()[2..].trim());
                i += 1;
            }
            out.push_str(&format!("<blockquote><p>{}</p></blockquote>\n", md_inline(&q)));
            continue;
        }
        // Paragraph: gather until a blank line or another block starts.
        let mut para = String::new();
        while i < lines.len() {
            let lt = lines[i].trim();
            if lt.is_empty() || lt == "---" || lt.starts_with("## ") || lt.starts_with("### ")
                || lt.starts_with("# ") || lt.starts_with("- ") || lt.starts_with("> ") || lt.starts_with("![")
                || lt.starts_with('|') || lt.starts_with(":::") { break; }
            if !para.is_empty() { para.push(' '); }
            para.push_str(lt);
            i += 1;
        }
        if !para.is_empty() { out.push_str(&format!("<p>{}</p>\n", md_inline(&para))); }
    }
    out
}

/// A standalone-canvas post (front matter `html_file:`) keeps its own
/// visualizations and interactions; the generator applies only a thin
/// site layer on top of the author's file:
/// 1. A branded Authentic Human header bar injected right after <body>,
///    so the page reads as part of the site (home / Thoughts /
///    Observatory / Blogs / Services / Governance).
/// 2. Two mobile-usability patches: the canvas's own sticky header
///    (title + tab nav + KPI ribbon) sticks only on xl screens — on a
///    phone it is tall enough to fill the viewport and trap the page —
///    and its inspector panel scrolls internally only on xl screens,
///    so touch-scrolling on mobile always moves the page.
/// Content, sources, ordering and dynamics are never touched. The canvas
/// keeps its own design and does not take the site themes.
fn standalone_thought_page(canvas: &str, paired: Option<&Thought>) -> String {
    // Full site menu above the canvas (same items as the site header),
    // in the branded bar styling so it sits cleanly over any canvas.
    let mut bar = concat!(
        "<div style=\"background:#070b14;border-bottom:2px solid #f59e0b;",
        "padding:12px 16px;font-family:Inter,system-ui,sans-serif;",
        "display:flex;gap:14px 22px;flex-wrap:wrap;align-items:baseline;",
        "position:relative;z-index:50\">",
        "<a href=\"../../\" style=\"color:#f59e0b;font-weight:800;font-size:15px;",
        "letter-spacing:.06em;text-decoration:none\">AUTHENTIC HUMAN</a>",
        "<span style=\"color:#94a3b8;font-size:11px;letter-spacing:.14em\">VERIFY &middot; PROTECT &middot; MONETIZE</span>",
        "<span style=\"margin-left:auto;display:flex;gap:16px;flex-wrap:wrap;",
        "font-size:12px;letter-spacing:.08em\">",
        "<a href=\"../../services/\" style=\"color:#e2e8f0;text-decoration:none\">SERVICES</a>",
        "<a href=\"../../lab/\" style=\"color:#e2e8f0;text-decoration:none\">LAB</a>",
        "<a href=\"../../playbooks/\" style=\"color:#e2e8f0;text-decoration:none\">PLAYBOOKS</a>",
        "<a href=\"../../observatory/\" style=\"color:#e2e8f0;text-decoration:none\">OBSERVATORY</a>",
        "<a href=\"../\" style=\"color:#e2e8f0;text-decoration:none\">THOUGHTS</a>",
        "<a href=\"../../tools/\" style=\"color:#e2e8f0;text-decoration:none\">TOOLS</a>",
        "<a href=\"../../about/\" style=\"color:#e2e8f0;text-decoration:none\">ABOUT</a>",
        "<a href=\"https://wa.me/17134109994\" style=\"color:#e2e8f0;text-decoration:none\">WHATSAPP (TEXT)</a>",
        "</span></div>\n"
    ).to_string();
    // Tool pages carry their paired explainer Thought combined into the
    // page: title, summary and the link to the full piece, above the tool.
    if let Some(p) = paired {
        bar.push_str(&format!(
            concat!(
                "<div style=\"background:#0b1220;border-bottom:1px solid #1e293b;",
                "padding:18px 16px;font-family:Inter,system-ui,sans-serif;color:#e2e8f0\">",
                "<div style=\"max-width:800px;margin:0 auto\">",
                "<div style=\"color:#f59e0b;font-size:11px;letter-spacing:.14em\">THE THOUGHT BEHIND THIS TOOL</div>",
                "<div style=\"font-size:20px;font-weight:700;margin:6px 0\">{title}</div>",
                "<p style=\"margin:0 0 8px;color:#cbd5e1;line-height:1.5\">{summary}</p>",
                "<a href=\"../{slug}/\" style=\"color:#f59e0b;text-decoration:none;font-size:13px;letter-spacing:.06em\">READ THE FULL THOUGHT &rarr;</a>",
                "</div></div>\n"
            ),
            title = esc_html(&p.title), summary = esc_html(&p.summary), slug = p.slug
        ));
    }
    let patched = canvas
        .replace("backdrop-blur sticky top-0 z-40", "backdrop-blur xl:sticky xl:top-0 z-40")
        .replace("max-h-[820px] overflow-y-auto", "xl:max-h-[820px] xl:overflow-y-auto");
    match patched.find("<body") {
        Some(b) => match patched[b..].find('>') {
            Some(e) => {
                let cut = b + e + 1;
                format!("{}{}{}", &patched[..cut], bar, &patched[cut..])
            }
            None => format!("{}{}", bar, patched),
        },
        None => format!("{}{}", bar, patched),
    }
}

/// The Bearer Bond workbench — the interactive edition of the research
/// paper "Your Face Is a Bearer Bond", placed in the LMA area at
/// services/likeness-agent/bearer-bond/. Same standalone approach as the
/// ledger canvas: the canvas file (services/likeness-agent/bearer-bond/
/// canvas.html) is served byte-identical apart from two class-string
/// mobile patches, and everything site-specific lives in the layer the
/// generator injects right after <body>:
/// 1. A branded Authentic Human header bar (Home / Likeness Agent /
///    Observatory / Thoughts) with a prominent download button for the
///    current paper (the sibling paper.pdf — regenerated from the
///    canonical draft by tools/build-paper-pdf.sh).
/// 2. An edition note stating plainly that the workbench is the
///    interactive workbench edition (v1.0.3) whose built-in manuscript is
///    that edition's text, while the downloads serve the current edition
///    (Version 6, December 2026).
/// 3. A capture-phase click interceptor for the workbench's own
///    "Download Latest Paper (PDF)" button: the canvas registers its
///    handler directly on that button, and a capture listener on
///    `document` fires before the event reaches the button, so the
///    canvas file needs no edit — its button serves paper.pdf instead of
///    rendering its older built-in text.
/// 4. Mobile patches, same pattern as the ledger fix: the canvas's
///    sticky header contains its title, both download buttons AND the
///    full tab navigation, so on a phone it would sit viewport-tall over
///    every scroll — it sticks only on xl screens; the ingestion hub's
///    resource list scrolls internally only on xl screens, so
///    touch-scrolling on mobile always moves the page.
/// The canvas keeps its own design and does not take the site themes.
fn bearer_bond_page(canvas: &str) -> String {
    let layer = r##"<div style="background:#070b14;border-bottom:2px solid #f59e0b;padding:12px 16px;font-family:Inter,system-ui,sans-serif;display:flex;gap:12px 22px;flex-wrap:wrap;align-items:center;position:relative;z-index:50">
<a href="../../../" style="color:#f59e0b;font-weight:800;font-size:15px;letter-spacing:.06em;text-decoration:none">AUTHENTIC HUMAN</a>
<span style="color:#94a3b8;font-size:11px;letter-spacing:.14em">VERIFY &middot; PROTECT &middot; MONETIZE</span>
<span style="margin-left:auto;display:flex;gap:16px;flex-wrap:wrap;align-items:center;font-size:12px;letter-spacing:.08em">
<a href="../" style="color:#e2e8f0;text-decoration:none">LIKENESS AGENT</a>
<a href="../../../observatory/" style="color:#e2e8f0;text-decoration:none">OBSERVATORY</a>
<a href="../../../lab/" style="color:#e2e8f0;text-decoration:none">LAB</a>
<a href="../../../tools/" style="color:#e2e8f0;text-decoration:none">TOOLS</a>
<a href="../../../thoughts/" style="color:#e2e8f0;text-decoration:none">THOUGHTS</a>
<a href="paper.pdf" download="Your_Face_Is_a_Bearer_Bond_v6.pdf" style="background:#f59e0b;color:#070b14;font-weight:800;padding:8px 14px;border-radius:6px;text-decoration:none;letter-spacing:.04em">DOWNLOAD THE CURRENT PAPER (PDF)</a>
</span></div>
<div style="background:#0b1220;border-bottom:1px solid #1e293b;border-left:4px solid #f59e0b;padding:10px 16px;font-family:Inter,system-ui,sans-serif;font-size:12.5px;line-height:1.55;color:#cbd5e1;position:relative;z-index:50">
<strong style="color:#f59e0b;letter-spacing:.06em">EDITION NOTE</strong> &mdash; This page is the interactive workbench edition (v1.0.3) of the paper: the scenarios, audit views and manuscript built into it are that edition&rsquo;s content, and everything here runs in your browser. The paper itself is now at <strong>Version 6 (December 2026)</strong> &mdash; the download buttons on this page serve that current edition, regenerated from the canonical draft as the research updates, not the older text built into the workbench.
</div>
<script>
(function () {
  document.addEventListener('click', function (e) {
    var t = e.target;
    var btn = (t && t.closest) ? t.closest('#btn-download-pdf') : null;
    if (!btn) return;
    e.preventDefault();
    e.stopPropagation();
    var a = document.createElement('a');
    a.href = 'paper.pdf';
    a.download = 'Your_Face_Is_a_Bearer_Bond_v6.pdf';
    document.body.appendChild(a);
    a.click();
    a.remove();
  }, true);
  document.addEventListener('DOMContentLoaded', function () {
    var b = document.getElementById('btn-download-pdf');
    if (b) b.title = 'Download the current paper (PDF) — Version 6, December 2026';
  });
})();
</script>
"##;
    let patched = canvas
        .replace("no-print sticky top-0 z-40", "no-print xl:sticky xl:top-0 z-40")
        .replace(
            "flex-1 overflow-y-auto max-h-[480px]",
            "flex-1 xl:overflow-y-auto xl:max-h-[480px]",
        );
    match patched.find("<body") {
        Some(b) => match patched[b..].find('>') {
            Some(e) => {
                let cut = b + e + 1;
                format!("{}{}{}", &patched[..cut], layer, &patched[cut..])
            }
            None => format!("{}{}", layer, patched),
        },
        None => format!("{}{}", layer, patched),
    }
}

fn thought_body(t: &Thought) -> String {
    let mut tags = String::new();
    for tag in &t.tags { tags.push_str(&format!("<span class=\"chip\">{}</span>", esc_html(tag))); }
    let mut video_block = String::new();
    if !t.video.is_empty() {
        if t.video.starts_with("http") {
            video_block = format!("<p style=\"margin-top:18px\"><a class=\"btn primary\" href=\"{}\">Watch the video &rarr;</a></p>", esc_html(&t.video));
        } else {
            video_block = format!("<p style=\"margin-top:18px\"><video controls preload=\"metadata\" src=\"{}\"></video></p>", esc_html(&t.video));
        }
    }
    if !t.video_note.is_empty() {
        video_block.push_str(&format!("<p class=\"texture\">{}</p>", esc_html(&t.video_note)));
    }
    let mut body_html = md_render(&t.body_md);
    if body_html.contains("sb-board") { body_html.push_str(SB_SCRIPT); }
    format!(
        r##"<main>
<section style="padding-bottom:24px"><div class="wrap">
<div class="eyebrow">Thoughts &bull; Authentic Human</div>
<h1 style="font-size:clamp(34px,5.5vw,56px)">{title}</h1>
<p class="post-meta">{date}</p>
<div>{tags}</div>
<p class="lede">{summary}</p>
{video_block}
</div></section>
<section style="padding-top:8px"><div class="wrap post-body">
{body}
</div></section>
</main>
"##,
        title = esc_html(&t.title), date = esc_html(&t.date), tags = tags,
        summary = esc_html(&t.summary), video_block = video_block, body = body_html
    )
}

fn is_tool(t: &Thought) -> bool {
    // The exact tag `tool` marks an interactive tool page.
    t.tags.iter().any(|x| x.eq_ignore_ascii_case("tool"))
}

fn is_resource(t: &Thought) -> bool {
    // The exact tag `resources` marks a resource-hub entry: data, free
    // APIs, datasets, and roundups. Lives in Resources & Tools, not
    // Thoughts (2026-12-21 resource-hub direction).
    t.tags.iter().any(|x| x.eq_ignore_ascii_case("resources"))
}

fn is_tool_thought(t: &Thought) -> bool {
    // The explainer Thought about a tool carries `interactive tool`:
    // it lives in BOTH filters — it is a Thought, and it belongs with
    // its tool in the Tools section.
    t.tags.iter().any(|x| x.eq_ignore_ascii_case("interactive tool"))
}

const KIND_SCRIPT: &str = r##"<script>
document.querySelectorAll('.kind-board').forEach(function(b){
  b.querySelectorAll('.sb-chip').forEach(function(ch){
    ch.addEventListener('click',function(){
      b.querySelectorAll('.sb-chip').forEach(function(c){c.classList.remove('on')});
      ch.classList.add('on');
      var f=ch.getAttribute('data-f');
      b.querySelectorAll('.card').forEach(function(r){r.style.display=(f==='all'||(' '+r.getAttribute('data-kinds')+' ').indexOf(' '+f+' ')>=0)?'':'none'});
    });
  });
});
</script>
"##;

// One listing, two doors: /thoughts/ defaults to the long-form pieces,
// /tools/ defaults to the tools. Membership: exact `tool` tag = Tools
// only; `interactive tool` (the explainer Thought about a tool) = both;
// everything else = Thoughts only. Filter chips switch between
// Thoughts / Tools / All on either page. Post URLs stay under
// thoughts/<slug>/ either way, so existing links never break.
fn thoughts_index_body(thoughts: &[Thought], default_kind: &str, link_prefix: &str) -> String {
    let n_tools = thoughts.iter().filter(|t| is_tool(t) || is_tool_thought(t)).count();
    let n_resources = thoughts.iter().filter(|t| is_resource(t)).count();
    let n_thoughts = thoughts.iter().filter(|t| !is_tool(t) && !is_resource(t)).count();
    let mut cards = String::new();
    for t in thoughts {
        let kinds = if is_tool(t) { "tool" } else if is_resource(t) { "resource" } else if is_tool_thought(t) { "thought tool" } else { "thought" };
        let visible = if default_kind == "tool" {
            kinds.split(' ').any(|k| k == "tool" || k == "resource")
        } else {
            kinds.split(' ').any(|k| k == default_kind)
        };
        let hidden = if visible { "" } else { " style=\"display:none\"" };
        let cta = if is_tool(t) { "Open the tool" } else if is_resource(t) { "Open the resources" } else { "Read the thought" };
        cards.push_str(&format!(
            r##"<article class="card" data-kinds="{kinds}"{hidden}><div class="tag">{date}</div><h3>{title}</h3><p>{summary}</p><p class="texture">{tags}</p><a class="more" href="{prefix}{slug}/">{cta} &rarr;</a></article>"##,
            kinds = kinds, hidden = hidden, date = esc_html(&t.date), title = esc_html(&t.title),
            summary = esc_html(&t.summary), tags = esc_html(&t.tags.join(" · ")),
            prefix = link_prefix, slug = t.slug, cta = cta
        ));
    }
    let (eyebrow, h1, lede) = if default_kind == "tool" {
        ("Lab &bull; Workbench &bull; Authentic Human", "Workbench",
         "The Lab workbench: free interactive tools with the Thought behind each tool, plus resources — data, free APIs, and roundups for getting accurate numbers. No signup. Run them, pull the data.")
    } else {
        ("Lab &bull; Thoughts &bull; Authentic Human", "Thoughts",
         "Long-form pieces in the author's own voice — the arguments behind the explainer videos, with the research, the slides, and the receipts. Not company copy. Thoughts.")
    };
    let on = |k: &str| if k == default_kind { " on" } else { "" };
    format!(
        r##"<main>
<section><div class="wrap">
<div class="eyebrow">{eyebrow}</div>
<h1 style="font-size:clamp(38px,6vw,60px)">{h1}</h1>
<p class="lede">{lede}</p>
<div class="kind-board">
<div class="sb-filters"><button type="button" class="sb-chip{on_thought}" data-f="thought">Thoughts ({n_thoughts})</button><button type="button" class="sb-chip{on_tool}" data-f="tool">Workbench ({n_tools})</button><button type="button" class="sb-chip" data-f="resource">Resources ({n_resources})</button><button type="button" class="sb-chip" data-f="all">All ({n_all})</button></div>
<div class="grid c2">
{cards}
</div>
</div>
</div></section>
</main>
{script}"##,
        eyebrow = eyebrow, h1 = h1, lede = lede, cards = cards, script = KIND_SCRIPT,
        on_thought = on("thought"), on_tool = on("tool"),
        n_thoughts = n_thoughts, n_tools = n_tools, n_resources = n_resources, n_all = thoughts.len()
    )
}


// ---------------------------------------------------------------------------
// Site cleanup v4 2026-12-29 (user-approved sketch, local build):
// Services segment/type toggle, 4 segment playbooks, resources by type,
// Lab one filtered board, one Tool post per pair, Thoughts big-picture
// only, internal projects in Lab, Observatory derived facets.
// ---------------------------------------------------------------------------

fn sales_cta(name: &str, tag: &str) -> String {
    let wa = url_encode(&format!("Hi Authentic Human — sales engineer quote please: {}. ", name));
    let subject = url_encode(&format!("Sales engineer quote: {}", name));
    let body = url_encode(&format!("Hi Authentic Human,\n\nI'd like a sales engineer quote for: {}\n\nWhat I want: \n\nMy budget: \n", name));
    format!(
        r##"<div class="cta-row"><a class="btn primary" href="https://wa.me/17134109994?text={wa}" target="_blank" rel="noopener">Contact us — sales engineer quote on WhatsApp &rarr;</a><a class="btn" href="mailto:message+{tag}@pjrny.com?subject={subject}&amp;body={body}">Email for a quote &rarr;</a></div><p class="texture">No public resource or live link for this yet — a sales engineer scopes it with you and quotes it. WhatsApp opens a short form first, then your message; email goes to message+{tag}@pjrny.com.</p>"##,
        wa = wa, tag = tag, subject = subject, body = body)
}

fn redirect_html(target: &str, canonical: &str, label: &str) -> String {
    format!("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Moved — Authentic Human</title><meta http-equiv=\"refresh\" content=\"0; url={target}\"><link rel=\"canonical\" href=\"{canonical}\"></head><body><p>This page moved: <a href=\"{target}\">{label}</a>.</p><script>location.replace({target:?});</script></body></html>\n",
        target = target, canonical = canonical, label = label)
}

struct Segment {
    slug: &'static str,
    title: &'static str,
    maker: &'static str,
    hook: &'static str,
    ideal: &'static str,
    hired: &'static str,
    owned: &'static str,
    chapters: &'static [&'static str],
    links: &'static [(&'static str, &'static str)],
    resource: (&'static str, &'static str),
}

const SEGMENTS: &[Segment] = &[
    Segment {
        slug: "events-festivals-ticketing",
        title: "Events, Festivals & Ticketing",
        maker: "Authentic Human x WorldFest-Houston x Patron Journey",
        hook: "Festivals die on subtitling costs and organizers pay to sell their own tickets. Own the pipeline, keep the fee money, keep the audience data.",
        ideal: "Festival directors with 50–300 films a year; independent organizers running 50–500-person events.",
        hired: "WorldFest-Houston (flix + database), Patron Journey free ticketing, festival.marketing.",
        owned: "Festival Simulator / Event Forecaster, organizer pricing checkers in Tools.",
        chapters: &["indie-film-festivals", "event-organizers"],
        links: &[("Free ticketing — pjrny.com/organizers", "https://pjrny.com/organizers"),
                 ("Event Simulator", "https://events-patronjourney.message-0ad.workers.dev/forecaster/"),
                 ("flix.worldfest.org", "https://flix.worldfest.org")],
        resource: ("Simulation resources", "services/resources/simulation/"),
    },
    Segment {
        slug: "creators-musicians-likeness",
        title: "Creators, Musicians & Likeness",
        maker: "Authentic Human x OIMO MAS",
        hook: "You've seen an ad with 'you' in it that you never shot. Identify it, protect it, monetize it — a likeness you own and can revoke, not a $29/mo rental.",
        ideal: "Creators and musicians, roughly 10k–1M followers, starting to see clones of themselves.",
        hired: "WorldFest filmmaker likeness protection and provenance on deliverables.",
        owned: "LMA–OIMO likeness agent, AssetID blind-pedigree registry and recognizer.",
        chapters: &["influencers-creators"],
        links: &[("Make a Scene — free SFW preview", "https://opal-flora-opal-forest.grok.me/"),
                 ("AssetID registry", "https://assetidprotocol.message-0ad.workers.dev/"),
                 ("Likeness Agent service", "services/likeness-agent/")],
        resource: ("Protect resources", "services/resources/protect/"),
    },
    Segment {
        slug: "research-labs-universities",
        title: "Research, Labs & Universities",
        maker: "Authentic Human x DOE Labs x Patron Journey Labs",
        hook: "Your simulator still runs on Fortran and a prayer, and AI without governance amplifies risk. Wrap the science, govern the release, keep the data home.",
        ideal: "Fusion/quantum researchers, university labs, and governance teams whose people already use AI weekly.",
        hired: "Governance stack work — our own public stack is the reference implementation.",
        owned: "DBE_V0 taxonomy observatory, Discovery Flywheel, public governance templates. Owned R&D, labelled as such.",
        chapters: &["fusion-clean-energy", "universities-labs"],
        links: &[("DBE_V0 — live", "https://pjrny.github.io/DBE_V0/"),
                 ("Discovery Flywheel", "https://flywheel-overview.message-0ad.workers.dev/"),
                 ("Governance page", "governance/")],
        resource: ("Simulation resources", "services/resources/simulation/"),
    },
    Segment {
        slug: "campaigns-public-decisions",
        title: "Campaigns & Public Decisions",
        maker: "Authentic Human x PoliSim",
        hook: "Your canvassing list is from 2022. Simulate the message against the district and the economy before you announce it — and make your media provably yours.",
        ideal: "Local candidates and issue organizations in districts of roughly 5k–50k voters.",
        hired: "Campaign simulation and verified-comms engagements, scoped per race.",
        owned: "PoliSim political-economic simulator, Festival Forecaster. Owned R&D, labelled as such.",
        chapters: &["political-campaigns"],
        links: &[("Political Economic Simulator — live", "https://poli-eco-sim.kimi.page/"),
                 ("Simulation resources", "services/resources/simulation/")],
        resource: ("Simulation resources", "services/resources/simulation/"),
    },
];

fn segment_card(seg: &Segment, prefix: &str) -> String {
    format!(
        r##"<article class="card" data-kinds="playbook resource"><div class="tag">{maker}</div><h3>{title}</h3><p>{hook}</p><p><strong>Ideal customers:</strong> {ideal}</p><p class="texture"><strong>Hired proof:</strong> {hired}<br><strong>Owned / internal:</strong> {owned}</p><a class="more" href="{p}playbooks/{slug}/">Read the playbook &rarr;</a></article>"##,
        maker = seg.maker, title = seg.title, hook = seg.hook, ideal = seg.ideal,
        hired = seg.hired, owned = seg.owned, p = prefix, slug = seg.slug)
}

fn segment_body(seg: &Segment) -> String {
    let mut chapters = String::new();
    for slug in seg.chapters {
        if let Some(b) = BLOGS.iter().find(|b| b.slug == *slug) {
            chapters.push_str(&format!(
                r##"<article class="card"><div class="tag">{maker}</div><h3>{niche}</h3><p>{hook}</p><p class="texture">Hero: {texture}</p><a class="more" href="../../blog/{slug}/">Read the {niche} chapter &rarr;</a></article>"##,
                maker = b.maker, niche = b.niche, hook = b.hook, texture = b.texture, slug = b.slug));
        }
    }
    let mut links = String::new();
    for (label, url) in seg.links {
        let href = if url.starts_with("http") { url.to_string() } else { format!("../../{}", url) };
        links.push_str(&format!(r##"<a class="btn" href="{href}">{label} &rarr;</a>"##, href = href, label = label));
    }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Playbooks by segment &bull; {maker}</div>
<h1 style="font-size:clamp(34px,5.4vw,56px)">{title}</h1>
<p class="lede">{hook}</p>
<h3>Ideal customers</h3><p>{ideal}</p>
<h3>Proof — labelled honestly</h3>
<div class="grid c2">
<article class="card"><div class="tag">Hired</div><p>{hired}</p></article>
<article class="card"><div class="tag">Owned / internal R&amp;D</div><p>{owned}</p><p class="texture">Owned work is never dressed up as client work.</p></article>
</div>
<h3 style="margin-top:28px">Industry chapters</h3>
<div class="grid c2">{chapters}</div>
<h3 style="margin-top:28px">Resources &amp; live work</h3>
<div class="cta-row">{links}<a class="btn" href="../../{resource_href}">{resource_label} &rarr;</a><a class="btn" href="../../lab/?f=tool">Tools in the Lab &rarr;</a></div>
<h3 style="margin-top:28px">Next step</h3>
{contact}
<p><a href="../">All segment playbooks &rarr;</a> &bull; <a href="../../services/">Services by segment / type &rarr;</a></p>
</div></section></main>
"##,
        maker = seg.maker, title = seg.title, hook = seg.hook, ideal = seg.ideal,
        hired = seg.hired, owned = seg.owned, chapters = chapters, links = links,
        resource_href = seg.resource.1, resource_label = seg.resource.0,
        contact = contact_cta(&format!("{} playbook", seg.title), seg.slug))
}

fn playbooks_index_body() -> String {
    let mut cards = String::new();
    for seg in SEGMENTS { cards.push_str(&segment_card(seg, "../")); }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Playbooks by segment / domain</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Free tools. Real playbooks.</h1>
<p class="lede">Four segments, consolidated from the six industry playbooks — ideal customers named, hired proof separated from owned R&amp;D, industry chapters inside. Knowledge is everywhere; implementation is what gets you success.</p>
<div class="grid c2">{cards}</div>
<p style="margin-top:24px">Browse them as resources on the <a href="../lab/?f=playbook">Lab board</a>, or by type on <a href="../services/">Services</a>.</p>
</div></section></main>
"##, cards = cards)
}

// --- Observatory derived facets (industry/domain + kind) ---
fn obs_domain(e: &ObsEntry) -> &'static str {
    let hay = format!("{} {} {}", e.tags, e.title, e.claim).to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| hay.contains(k));
    if has(&["festival", "ticket", "event organizer", "organizer"]) { "events" }
    else if has(&["campaign", "election", "voter", "political"]) { "campaigns" }
    else if has(&["likeness", "creator", "musician", "avatar", "voice clon", "nil", "publicity"]) { "creators" }
    else if e.section == "E" || has(&["simulation", "simulator", "abm", "agent-based"]) { "simulation" }
    else if e.section == "A" || e.section == "B" || has(&["identity", "provenance", "detector", "watermark", "c2pa"]) { "identity-protect" }
    else if has(&["university", "lab", "research", "fusion", "quantum"]) { "research" }
    else { "other" }
}

fn obs_kind(e: &ObsEntry) -> &'static str {
    let hay = format!("{} {}", e.tags, e.title).to_lowercase();
    if hay.contains("resources") || e.source_type == "dataset" || hay.contains("api") || hay.contains("tool") { "tool" }
    else if e.peer_reviewed == "yes" || e.source_type == "peer-reviewed" || e.source_type == "preprint" { "paper" }
    else if ["legislation", "court", "official-report", "standards-body"].contains(&e.source_type.as_str()) { "law-official" }
    else { "other" }
}

fn sim_domain(e: &ObsEntry) -> &'static str {
    let hay = format!("{} {}", e.tags, e.title).to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| hay.contains(k));
    if has(&["api", "dataset", "free-api", "data;"]) && !has(&["political", "supply", "epidemic"]) { "data-apis" }
    else if has(&["political", "voting", "voter", "election", "party"]) { "political" }
    else if has(&["supply", "logistics", "operations", "inventory"]) { "supply" }
    else if has(&["epidemic", "health", "disease", "epi"]) { "epidemic" }
    else if has(&["market", "pricing", "negotiat", "auction", "collusion", "prediction-market"]) { "markets" }
    else if has(&["crowd", "city", "traffic", "urban", "festival"]) { "crowd-city" }
    else if has(&["economic", "macro", "sfc", "econ"]) { "economic" }
    else { "methods" }
}

fn is_sim_row(e: &ObsEntry) -> bool {
    if let Some(n) = e.id.strip_prefix('W').and_then(|s| s.parse::<u32>().ok()) {
        (346..=359).contains(&n) || (566..=652).contains(&n)
    } else { false }
}

fn obs_row_card(e: &ObsEntry) -> String {
    let source = if e.url.is_empty() {
        format!("{} <span class=\"flag\">no verified URL — flagged</span>", esc(&e.source_name))
    } else {
        format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener\">{}</a>", esc(&e.url), esc(&e.source_name))
    };
    let flag = if e.status == "watch-pending" {
        " <span class=\"flag\">watch-pending — catalogued, not yet ruled</span>"
    } else { "" };
    format!(
        r##"<article class="card"><div class="tag">{id} &bull; {sec} &bull; importance {imp}/5</div><h3>{title}</h3><p>{claim}</p><p class="obs-fact">Key fact: {fact}</p><p class="obs-meta">{stance} &bull; {status}{flag} &bull; {typ} &bull; confidence {conf} &bull; tags: {tags} &bull; source: {source}</p></article>"##,
        id = esc(&e.id), sec = obs_section_name(&e.section), imp = e.importance,
        title = esc(&e.title), claim = esc(&e.claim), fact = esc(&e.key_fact),
        stance = obs_stance_label(&e.stance), status = obs_status_label(&e.status),
        flag = flag, typ = esc(&e.source_type), conf = esc(&e.confidence),
        tags = esc(&e.tags), source = source)
}

fn resource_library_body(kind: &str) -> String {
    let entries = obs_parse();
    match kind {
        "simulation" => {
            let sim: Vec<&ObsEntry> = entries.iter().filter(|e| is_sim_row(e)).collect();
            let domains: [(&str, &str); 8] = [
                ("political", "Political & voting"), ("economic", "Economic & macro ABM/SFC"),
                ("markets", "Markets, pricing & negotiation"), ("supply", "Supply chain & operations"),
                ("crowd-city", "Crowd, city & traffic"), ("epidemic", "Epidemic & health"),
                ("methods", "Methods & world models"), ("data-apis", "Data APIs & datasets"),
            ];
            let mut chips = String::from("<button type=\"button\" class=\"sb-chip on\" data-f=\"all\">All domains</button>");
            let mut sections = String::new();
            for (slug, label) in domains {
                let rows: Vec<&&ObsEntry> = sim.iter().filter(|e| sim_domain(e) == slug).collect();
                chips.push_str(&format!("<button type=\"button\" class=\"sb-chip\" data-f=\"{slug}\">{label} ({n})</button>", slug = slug, label = label, n = rows.len()));
                let mut cards = String::new();
                for e in &rows { cards.push_str(&obs_row_card(e)); }
                sections.push_str(&format!(
                    "<div class=\"sim-domain\" data-domain=\"{slug}\"><h2 style=\"margin-top:36px\">{label} ({n})</h2><div class=\"grid c2\">{cards}</div></div>",
                    slug = slug, label = label, n = rows.len(), cards = cards));
            }
            format!(
                r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Resources by type &bull; Simulation</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Simulation resources</h1>
<p class="lede">All {total} catalogued simulation tools, methods and data sources, grouped by domain. Catalogue is not endorsement: every row is flagged with its review status, blank URLs stay blank, licences are noted per row and most newer repos are licence-unchecked until ruled.</p>
<p>Ideal customers: campaigns, labs, organizers and operators who need a simulator or a clean data feed before they commit. Proof: PoliSim, DBE and the Festival Simulator run on this shelf.</p>
<div class="cta-row"><a class="btn" href="https://poli-eco-sim.kimi.page/">PoliSim — live</a><a class="btn" href="https://pjrny.github.io/DBE_V0/">DBE_V0 — live</a><a class="btn" href="../../../thoughts/simulation-resources-roundup-20261221/">Simulation roundup (licence-checked)</a><a class="btn" href="../../../thoughts/calibrate-then-optimize-20261222/">Calibrate Then Optimize</a></div>
<div class="sb-filters" style="margin-top:24px">{chips}</div>
{sections}
<h2 style="margin-top:40px">Want one wired into your decisions?</h2>
{sales}
</div></section></main>
<script>
document.querySelectorAll('.sb-chip').forEach(function(ch){{ch.addEventListener('click',function(){{
document.querySelectorAll('.sb-chip').forEach(function(c){{c.classList.remove('on')}});ch.classList.add('on');
var f=ch.getAttribute('data-f');
document.querySelectorAll('.sim-domain').forEach(function(d){{d.style.display=(f==='all'||d.getAttribute('data-domain')===f)?'':'none'}});
}})}});
</script>
"##, total = sim.len(), chips = chips, sections = sections,
                sales = sales_cta("Simulation resources — wired in", "simulation"))
        }
        "identify" | "monetization" => {
            let (section, title, lede, ideal, proof) = if kind == "identify" {
                ("A", "Identity Verification resources",
                 "Provenance, detectors, IDV/liveness and registries — how you prove what is real and whose it is.",
                 "Platforms, festivals, creators and anyone who must tell a real person from a copy.",
                 "AssetID recognizer (registered assets re-recognised after metadata stripping) and the Bearer Bond paper.")
            } else {
                ("D", "Monetization resources",
                 "Licensed likeness, revenue share and the market evidence — how verified origin earns.",
                 "Creators, musicians and rights holders with a likeness worth licensing.",
                 "WorldFest filmmaker likeness licensing; the Likeness Agent revenue-share model.")
            };
            let mut rows: Vec<&ObsEntry> = entries.iter()
                .filter(|e| e.section == section && e.importance >= 4).collect();
            rows.sort_by(|a, b| b.importance.cmp(&a.importance).then_with(|| b.date.cmp(&a.date)));
            let mut cards = String::new();
            for e in &rows { cards.push_str(&obs_row_card(e)); }
            let cta = if kind == "monetization" {
                format!("<h2 style=\"margin-top:40px\">No public live link yet</h2><p>Monetization engagements are scoped per rights holder — there is no self-serve page to link. Talk to a sales engineer:</p>{}", sales_cta("Monetization resources", "monetization"))
            } else {
                format!("<div class=\"cta-row\"><a class=\"btn\" href=\"https://assetidprotocol.message-0ad.workers.dev/\">AssetID registry — live</a><a class=\"btn\" href=\"../../../services/likeness-agent/bearer-bond/\">Bearer Bond paper</a><a class=\"btn\" href=\"../../../observatory/\">Full Observatory</a></div><h2 style=\"margin-top:40px\">Want verification wired in?</h2>{}", sales_cta("Identity Verification resources", "identity-verification"))
            };
            format!(
                r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Resources by type</div>
<h1 style="font-size:clamp(38px,6vw,60px)">{title}</h1>
<p class="lede">{lede}</p>
<p><strong>Ideal customers:</strong> {ideal}</p>
<p><strong>Proof:</strong> {proof}</p>
<p class="texture">Top catalogued evidence (importance 4–5, {n} rows). Catalogue is not endorsement; watch-pending rows are flagged, not adopted. Full catalog: <a href="../../../observatory/">the Observatory</a>.</p>
{cta_top}
<div class="grid c2" style="margin-top:24px">{cards}</div>
{cta}
</div></section></main>
"##, title = title, lede = lede, ideal = ideal, proof = proof, n = rows.len(),
                cards = cards, cta_top = if kind == "identify" { "" } else { "" }, cta = cta)
        }
        _ => { // protect: fold the free Protect tools page + B evidence
            let tools = protect_body()
                .replace("<main>\n<section><div class=\"wrap\">", "")
                .replace("</div></section></main>\n", "")
                .replace("href=\"../", "href=\"../../../")
                .replace("href=\"assetid-beta/\"", "href=\"../../../protect/assetid-beta/\"");
            let mut rows: Vec<&ObsEntry> = entries.iter()
                .filter(|e| e.section == "B" && e.importance >= 4).collect();
            rows.sort_by(|a, b| b.importance.cmp(&a.importance).then_with(|| b.date.cmp(&a.date)));
            let mut cards = String::new();
            for e in &rows { cards.push_str(&obs_row_card(e)); }
            format!(
                r##"<main><section><div class="wrap">
<div class="eyebrow">Services &bull; Resources by type &bull; Protect</div>
{tools}
<h2 style="margin-top:44px">Protect evidence library</h2>
<p class="texture">Top catalogued Protection evidence (importance 4–5, {n} rows): consent, watermark/hash stack, takedowns, vault, likeness law. Catalogue is not endorsement; watch-pending rows are flagged. Full catalog: <a href="../../../observatory/">the Observatory</a>.</p>
<div class="grid c2">{cards}</div>
<h2 style="margin-top:40px">Want protection run for you?</h2>
{sales}
</div></section></main>
"##, tools = tools, n = rows.len(), cards = cards,
                sales = sales_cta("Protect resources", "protect"))
        }
    }
}

fn services_index_body() -> String {
    let mut seg_cards = String::new();
    for seg in SEGMENTS { seg_cards.push_str(&segment_card(seg, "../")); }
    // By type: 4 resource libraries + 5 services, one card format.
    let type_cards_data: [(&str, &str, &str, &str, &str, &str); 9] = [
        ("Resources", "Identity Verification", "Provenance, detectors, IDV/liveness, registries — prove what is real and whose it is.", "Platforms, festivals, creators.", "AssetID recognizer, Bearer Bond paper.", "resources/identify/"),
        ("Resources", "Protect", "Consent, watermark/hash stack, takedowns, vault, likeness law — free tools first.", "Anyone whose face, voice or work is being used.", "AssetID intake, Lingua Mortalis vault.", "resources/protect/"),
        ("Resources", "Monetization", "Licensed likeness and revenue share — verified origin that earns. No self-serve link yet.", "Creators, musicians, rights holders.", "WorldFest filmmaker licensing.", "resources/monetization/"),
        ("Flagship", "Likeness Agent — OIMO MAS", "Identify. Protect. Monetize. Your likeness, voice and creativity — verifiably yours, earning for you, revocable by you.", "Influencers, musicians, filmmakers, 10k–1M followers.", "Make a Scene preview, Bearer Bond workbench.", "likeness-agent/"),
        ("Most requested", "Local LLM — Replace-a-Team", "A private LLM that runs local. No data leaves your building, nothing is trained on your data — watched and updated for you.", "Manufacturers, labs, service companies 50–500 people.", "DBE_V0 running on local models.", "local-llm/"),
        ("Governance", "Ethical AI Framework", "Governance first: model card, C2PA policy, AI disclosure TOS, training, human in the loop for every release.", "Universities, labs, HR teams.", "Our public governance stack.", "ethical-framework/"),
        ("Grants", "Scientific Simulator", "Fusion, quantum and policy simulations that forecast instability. Real data, real forecasting — not entertainment.", "Fusion/quantum researchers, labs, campaigns.", "DBE_V0, PoliSim live.", "scientific-simulator/"),
        ("Content", "Story Factory", "One idea in, a full story package out. No public live link yet — scoped per story.", "Festivals, organizers, campaigns.", "WorldFest story packages.", "story-factory/"),
        ("Resources", "Simulation Resources", "101 catalogued simulation tools, methods and data APIs by domain — flagged, licence-noted.", "Campaigns, labs, organizers, operators.", "PoliSim, DBE, Festival Simulator.", "resources/simulation/"),
    ];
    let mut type_cards = String::new();
    for (tag, name, hook, ideal, proof, href) in type_cards_data {
        type_cards.push_str(&format!(
            r##"<article class="card"><div class="tag">{tag}</div><h3>{name}</h3><p>{hook}</p><p><strong>Ideal client:</strong> {ideal}</p><p class="texture"><strong>Proof / resources:</strong> {proof}</p><a class="more" href="{href}">Open the playbook &rarr;</a></article>"##,
            tag = tag, name = name, hook = hook, ideal = ideal, proof = proof, href = href));
    }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Services</div>
<h1 style="font-size:clamp(38px,6vw,60px)">Services</h1>
<p class="lede">Free tools first. Pay when you sell. Browse by segment/domain — who you are — or by type — what you need. Every card opens a Playbook-format page with resources and proof.</p>
<div class="sb-filters" role="tablist" aria-label="Services view">
<button type="button" class="sb-chip on" data-view="segment">By segment / domain</button>
<button type="button" class="sb-chip" data-view="type">By type</button>
</div>
<div id="view-segment">
<h2>Playbooks — by segment</h2>
<div class="grid c2">{seg_cards}</div>
</div>
<div id="view-type" style="display:none">
<h2>Services &amp; resources — by type</h2>
<div class="grid c3">{type_cards}</div>
<p class="texture">Services without a resource or live link (Monetization, Story Factory today) route to a sales-engineer quote on their page — no dead ends.</p>
</div>
</div></section></main>
<script>
(function(){{var chips=document.querySelectorAll('[data-view]');
function show(v){{chips.forEach(function(c){{c.classList.toggle('on',c.getAttribute('data-view')===v)}});
document.getElementById('view-segment').style.display=v==='segment'?'':'none';
document.getElementById('view-type').style.display=v==='type'?'':'none';}}
chips.forEach(function(c){{c.addEventListener('click',function(){{show(c.getAttribute('data-view'))}})}});
var q=new URLSearchParams(location.search).get('view');if(q==='type')show('type');
}})();
</script>
"##, seg_cards = seg_cards, type_cards = type_cards)
}

// --- Lab board ---
const BIG_THOUGHTS: &[&str] = &[
    "the-cow-problem-black-october", "we-only-ever-stopped-the-cheap-stuff",
    "who-fares-best-in-the-ai-economy", "what-should-a-five-year-old-learn",
    "when-do-we-pay-attention", "the-humanization-of-pets",
    "why-ai-doesnt-need-better-rules", "on-chain-ledger-trump-wlf",
];

fn thought_media(slug: &str) -> (&'static str, &'static str) {
    // (poster, video) filenames inside thoughts/<slug>/, when they exist.
    match slug {
        "the-cow-problem-black-october" => ("slide-0-cow-hypothesis.png", "black-october-cow-problem.mp4"),
        "we-only-ever-stopped-the-cheap-stuff" => ("slide-1-hook.webp", "cheap-stuff.mp4"),
        "who-fares-best-in-the-ai-economy" => ("v1-slide-0-hook.png", "explainer-1-ai-economy.mp4"),
        "what-should-a-five-year-old-learn" => ("v2-slide-0-hook.png", "explainer-2-education.mp4"),
        "when-do-we-pay-attention" => ("slide-0-hook.png", "midterm-explainer.mp4"),
        _ => ("", ""),
    }
}

fn tool_domain(t: &Thought) -> &'static str {
    let tags = t.tags.join(" ").to_lowercase();
    if tags.contains("law") { "law" }
    else if tags.contains("events") || tags.contains("ticketing") { "events" }
    else if tags.contains("science") || tags.contains("math") { "science-math" }
    else { "general" }
}

const LAB_JS: &str = r##"
(function(){
var board=document.querySelector('.lab-board');if(!board)return;
var chips=board.querySelectorAll('[data-f]');
var cards=Array.prototype.slice.call(board.querySelectorAll('.lab-card'));
var domSel=document.getElementById('tool-domain');
var sortSel=document.getElementById('tool-sort');
var count=document.getElementById('lab-count');
var grid=document.getElementById('lab-grid');
var current=board.getAttribute('data-default')||'all';
function kinds(c){return ' '+(c.getAttribute('data-kinds')||'')+' ';}
function apply(){
  chips.forEach(function(c){c.classList.toggle('on',c.getAttribute('data-f')===current)});
  var dom=domSel?domSel.value:'';
  var shown=0;
  cards.forEach(function(c){
    var ok=(current==='all'||kinds(c).indexOf(' '+current+' ')>=0);
    if(ok&&dom&&kinds(c).indexOf(' tool ')>=0&&c.getAttribute('data-domain')!==dom)ok=false;
    c.style.display=ok?'':'none';if(ok)shown++;
  });
  // Tools sort / group: reorder tool cards among themselves via order.
  grid.querySelectorAll('.lab-group-head').forEach(function(h){h.remove()});
  var tools=cards.filter(function(c){return kinds(c).indexOf(' tool ')>=0});
  var mode=sortSel?sortSel.value:'newest';
  tools.sort(function(a,b){
    if(mode==='name')return a.getAttribute('data-title').localeCompare(b.getAttribute('data-title'));
    if(mode==='group'){var d=a.getAttribute('data-domain').localeCompare(b.getAttribute('data-domain'));if(d)return d;}
    return b.getAttribute('data-date').localeCompare(a.getAttribute('data-date'));
  });
  tools.forEach(function(c,i){c.style.order=1000+i});
  if(mode==='group'&&current==='tool'){
    var seen={};
    tools.forEach(function(c){
      var d=c.getAttribute('data-domain');
      if(!seen[d]&&c.style.display!=='none'){seen[d]=1;
        var h=document.createElement('div');h.className='lab-group-head';
        h.textContent=d.replace('-',' / ');h.style.order=c.style.order;
        grid.insertBefore(h,c);}
    });
  }
  if(count)count.textContent=shown+' cards shown';
}
chips.forEach(function(c){c.addEventListener('click',function(){current=c.getAttribute('data-f');apply();})});
if(domSel)domSel.addEventListener('change',apply);
if(sortSel)sortSel.addEventListener('change',apply);
var q=new URLSearchParams(location.search).get('f');
if(q&&board.querySelector('[data-f="'+q+'"]'))current=q;
apply();
// Thought video cards: muted hover + in-view autoplay, one at a time.
var vids=Array.prototype.slice.call(board.querySelectorAll('video.thought-video'));
var reduced=window.matchMedia&&window.matchMedia('(prefers-reduced-motion: reduce)').matches;
function play(v){vids.forEach(function(o){if(o!==v)o.pause()});var p=v.play();if(p&&p.catch)p.catch(function(){});}
if(!reduced&&vids.length){
  vids.forEach(function(v){
    var card=v.closest('.lab-card');
    if(card){card.addEventListener('mouseenter',function(){play(v)});
             card.addEventListener('mouseleave',function(){v.pause()});}
  });
  if('IntersectionObserver' in window){
    var io=new IntersectionObserver(function(es){
      es.forEach(function(e){if(e.intersectionRatio>=0.55)play(e.target);else e.target.pause();});
    },{threshold:[0,0.55,1]});
    vids.forEach(function(v){io.observe(v)});
  }
}
})();
"##;

fn lab_board_body(thoughts: &[Thought], default_kind: &str, h1: &str, lede: &str) -> String {
    let mut cards = String::new();
    // Paper + Observatory doors
    cards.push_str(r##"<article class="card lab-card" data-kinds="paper resource"><div class="tag">Paper</div><h3>Your Face Is a Bearer Bond</h3><p>The core paper: verified origin in the age of free copies — interactive workbench and current PDF.</p><a class="more" href="../services/likeness-agent/bearer-bond/">Open the paper &rarr;</a></article>"##);
    cards.push_str(r##"<article class="card lab-card" data-kinds="observatory resource"><div class="tag">Evidence catalog</div><h3>Observatory</h3><p>Every catalogued finding, filterable by section, industry/domain, kind, source, stance and status. Watch-pending rows are flagged, not adopted.</p><a class="more" href="../observatory/">Open the Observatory &rarr;</a></article>"##);
    // Playbooks as resources
    for seg in SEGMENTS { cards.push_str(&segment_card(seg, "../").replace("class=\"card\"", "class=\"card lab-card\"")); }
    // Resource posts
    for t in thoughts.iter().filter(|t| is_resource(t)) {
        cards.push_str(&format!(
            r##"<article class="card lab-card" data-kinds="resource"><div class="tag">Resource &bull; {date}</div><h3>{title}</h3><p>{summary}</p><a class="more" href="../thoughts/{slug}/">Open the resources &rarr;</a></article>"##,
            date = esc_html(&t.date), title = esc_html(&t.title),
            summary = esc_html(&t.summary), slug = t.slug));
    }
    // One Tool post per pair
    let mut n_tools = 0usize;
    for t in thoughts.iter().filter(|t| is_tool(t)) {
        let base_slug = t.slug.strip_suffix("-mini").unwrap_or(&t.slug);
        let base = thoughts.iter().find(|p| p.slug == base_slug);
        let summary = base.map(|b| b.summary.as_str()).unwrap_or(&t.summary);
        n_tools += 1;
        cards.push_str(&format!(
            r##"<article class="card lab-card" data-kinds="tool" data-domain="{domain}" data-date="{date}" data-title="{title}"><div class="tag">Tool &bull; {domain} &bull; {date}</div><h3>{title}</h3><p>{summary}</p><p class="texture">{tags}</p><a class="more" href="../tools/{base}/">Open the tool + thought &rarr;</a></article>"##,
            domain = tool_domain(t), date = esc_html(&t.date), title = esc_html(&t.title),
            summary = esc_html(summary), tags = esc_html(&t.tags.join(" · ")), base = base_slug));
    }
    // Thoughts: big-picture only, video cards
    let mut n_thoughts = 0usize;
    for slug in BIG_THOUGHTS {
        if let Some(t) = thoughts.iter().find(|p| p.slug == *slug) {
            n_thoughts += 1;
            let (poster, video) = thought_media(slug);
            let media = if !video.is_empty() {
                format!(r##"<video class="thought-video" muted loop playsinline preload="none" poster="../thoughts/{slug}/{poster}" src="../thoughts/{slug}/{video}"></video>"##, slug = slug, poster = poster, video = video)
            } else if !poster.is_empty() {
                format!(r##"<img class="thought-poster" src="../thoughts/{slug}/{poster}" alt="">"##, slug = slug, poster = poster)
            } else { String::new() };
            cards.push_str(&format!(
                r##"<article class="card lab-card" data-kinds="thought">{media}<div class="tag">Thought &bull; {date}</div><h3>{title}</h3><p>{summary}</p><a class="more" href="../thoughts/{slug}/">Read the thought &rarr;</a></article>"##,
                media = media, date = esc_html(&t.date), title = esc_html(&t.title),
                summary = esc_html(&t.summary), slug = t.slug));
        }
    }
    // Internal projects
    let internal: [(&str, &str, &str, &str); 9] = [
        ("Internal &bull; Simulator", "DBE — Dimensions Beyond Energy Scarcity", "Bigger-picture simulator and taxonomy observatory on local agents. Proof in Research, Labs & Universities.", "https://pjrny.github.io/DBE_V0/"),
        ("Internal &bull; Simulator", "PoliSim", "Political-economic simulator; calibration-gated, needs-more-evidence verdict kept honest. Proof in Campaigns.", "https://poli-eco-sim.kimi.page/"),
        ("Internal &bull; Research", "Discovery Flywheel", "Open, version-tagged discovery runs — catalogued, checked, fed back. The method behind the Lab.", "https://flywheel-overview.message-0ad.workers.dev/"),
        ("Internal &bull; Protocol", "AssetID Protocol", "Blind pedigree upstream and downstream: register once, recognise copies after metadata stripping.", "https://assetidprotocol.message-0ad.workers.dev/"),
        ("Internal &bull; Benchmark", "AssetID Benchmark Runs", "Can we still read who owns it? Recognizer runs, limits stated. Proof in Creators & Likeness.", "../thoughts/assetid-benchmark-runs/"),
        ("Internal &bull; Product", "LMA — OIMO", "Likeness monetization agent: Identify, Protect, Monetize. Sold as the Likeness Agent service.", "../services/likeness-agent/"),
        ("Internal &bull; Simulator", "Festival Simulator", "Attendance, revenue and risk scenarios for organizers. Proof in Events & Festivals.", "https://events-patronjourney.message-0ad.workers.dev/forecaster/"),
        ("Internal &bull; Simulator", "Political Eco Festival Traffic Sim", "Political, economic and festival-traffic dynamics in one playable model.", "https://void-c.ai.studio/"),
        ("Client & internal access", "Client login", "Sign-in required. One door: admin workspace, your account, and the internal hub behind it. Request access via WhatsApp if you don't have a login yet.", "https://info.authentichuman.co/"),
    ];
    for (tag, name, desc, href) in internal {
        cards.push_str(&format!(
            r##"<article class="card lab-card" data-kinds="internal"><div class="tag">{tag}</div><h3>{name}</h3><p>{desc}</p><a class="more" href="{href}">Open &rarr;</a></article>"##,
            tag = tag, name = name, desc = desc, href = href));
    }
    format!(
        r##"<main><section><div class="wrap">
<div class="eyebrow">Lab &bull; Authentic Human</div>
<h1 style="font-size:clamp(38px,6vw,60px)">{h1}</h1>
<p class="lede">{lede}</p>
<div class="lab-board" data-default="{default_kind}">
<div class="sb-filters">
<button type="button" class="sb-chip" data-f="all">All</button>
<button type="button" class="sb-chip" data-f="playbook">Playbooks · Resources (4)</button>
<button type="button" class="sb-chip" data-f="tool">Tools ({n_tools})</button>
<button type="button" class="sb-chip" data-f="thought">Thoughts — big picture ({n_thoughts})</button>
<button type="button" class="sb-chip" data-f="resource">Resources</button>
<button type="button" class="sb-chip" data-f="internal">Internal projects</button>
<button type="button" class="sb-chip" data-f="observatory">Observatory</button>
<button type="button" class="sb-chip" data-f="paper">Paper</button>
</div>
<div class="obs-tools">
<label>Tool domain <select id="tool-domain"><option value="">All domains</option><option value="science-math">Science / math</option><option value="events">Events &amp; ticketing</option><option value="law">Law</option><option value="general">General</option></select></label>
<label>Tool sort <select id="tool-sort"><option value="newest">Newest first</option><option value="name">Name A–Z</option><option value="group">Group by domain</option></select></label>
<span class="obs-count" id="lab-count"></span>
</div>
<div class="grid c2" id="lab-grid">
{cards}
</div>
</div>
</div></section></main>
<script>{lab_js}</script>
"##, h1 = h1, lede = lede, default_kind = default_kind, n_tools = n_tools,
        n_thoughts = n_thoughts, cards = cards, lab_js = LAB_JS)
}

// --- One Tool post: canvas top, full Thought below ---
fn tool_page_body(mini: &Thought, base: Option<&Thought>) -> String {
    let base_slug = mini.slug.strip_suffix("-mini").unwrap_or(&mini.slug);
    let (title, summary, date) = match base {
        Some(b) => (mini.title.clone(), b.summary.clone(), b.date.clone()),
        None => (mini.title.clone(), mini.summary.clone(), mini.date.clone()),
    };
    let mut thought_html = String::new();
    if let Some(b) = base {
        let mut body_html = md_render(&b.body_md);
        if body_html.contains("sb-board") { body_html.push_str(SB_SCRIPT); }
        // Relative media in the Thought body lives under thoughts/<slug>/.
        body_html = body_html
            .replace(&format!("href=\"../{}/\"", mini.slug), "href=\"#tool\"")
            .replace(&format!("href=\"../{}/\"", b.slug), "href=\"#thought\"")
            .replace("src=\"slide-", &format!("src=\"../../thoughts/{}/slide-", b.slug))
            .replace("src=\"v1-slide-", &format!("src=\"../../thoughts/{}/v1-slide-", b.slug))
            .replace("src=\"v2-slide-", &format!("src=\"../../thoughts/{}/v2-slide-", b.slug));
        let mut video_block = String::new();
        if !b.video.is_empty() && !b.video.starts_with("http") {
            video_block = format!("<p><video controls preload=\"metadata\" src=\"../../thoughts/{}/{}\"></video></p>", b.slug, esc_html(&b.video));
        }
        thought_html = format!(
            "<div class=\"post-body\">{video}{body}</div>", video = video_block, body = body_html);
    }
    let domain = tool_domain(mini);
    let resource_link = match domain {
        "events" => ("Events, Festivals & Ticketing playbook", "../../playbooks/events-festivals-ticketing/"),
        "law" => ("Identity Verification resources", "../../services/resources/identify/"),
        _ => ("Simulation resources", "../../services/resources/simulation/"),
    };
    format!(
        r##"<main>
<section style="padding-bottom:24px"><div class="wrap">
<div class="eyebrow">Lab &bull; Tools &bull; {domain}</div>
<h1 style="font-size:clamp(34px,5.5vw,56px)">{title}</h1>
<p class="post-meta">{date} &bull; one Tool post: the tool, then the full Thought behind it</p>
<p class="lede">{summary}</p>
</div></section>
<section id="tool" style="padding-top:8px"><div class="wrap">
<h2>The tool</h2>
<iframe class="tool-frame" src="../../thoughts/{mini_slug}/tool.html" title="{mini_title}" loading="lazy"></iframe>
<p class="texture">Tool canvas runs unchanged in your browser. <a href="../../thoughts/{mini_slug}/tool.html">Open it full-page &rarr;</a></p>
</div></section>
<section id="thought"><div class="wrap">
<h2>The Thought behind this tool</h2>
<h3>{thought_title}</h3>
{thought_html}
<h2 style="margin-top:36px">Results</h2>
<p>Results-first when a run is successful or interesting; when it breaks or the numbers are thin, that is the result and it is published here in the Thought above — social is skipped, the record is not.</p>
<h2>Resources</h2>
<div class="cta-row"><a class="btn" href="{resource_href}">{resource_label} &rarr;</a><a class="btn" href="../../observatory/">Observatory</a><a class="btn" href="../../lab/?f=tool">All Tools</a></div>
<p class="texture">Canonical Tool post: /tools/{base_slug}/ — older Thought and mini URLs redirect here.</p>
</div></section>
</main>
"##, domain = domain, title = esc_html(&title), date = esc_html(&date),
        summary = esc_html(&summary), mini_slug = mini.slug,
        mini_title = esc_html(&mini.title), thought_html = thought_html,
        thought_title = esc_html(base.map(|b| b.title.as_str()).unwrap_or("")),
        resource_href = resource_link.1, resource_label = resource_link.0,
        base_slug = base_slug)
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).expect("create dirs"); }
    fs::write(path, content).unwrap_or_else(|e| panic!("write {:?}: {}", path, e));
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dist = root.join("dist");
    if dist.exists() { fs::remove_dir_all(&dist).expect("clean dist"); }
    fs::create_dir_all(&dist).expect("create dist");

    // Assets: base css, app js, themes, logos (copied from assets/logo/)
    write(&dist.join("assets/base.css"), BASE_CSS);
    write(&dist.join("assets/app.js"), APP_JS);
    write(&dist.join("assets/motion.js"), MOTION_JS);
    write(&dist.join("assets/singular-overlay.js"), SCENE_JS);
    for name in ["lava-snow", "desert-snow", "thundercloud-wheat"] {
        let src = root.join(format!("assets/scenes/{}-bg.svg", name));
        let dst = dist.join(format!("assets/scenes/{}-bg.svg", name));
        if let Some(parent) = dst.parent() { fs::create_dir_all(parent).expect("scenes dir"); }
        fs::copy(&src, &dst).expect("copy scene bg");
    }
    for t in THEMES {
        write(&dist.join(format!("assets/themes/{}.css", t.slug)), &theme_css(t));
    }
    let logo_src = root.join("assets/logo");
    let logo_dst = dist.join("assets/logo");
    fs::create_dir_all(&logo_dst).expect("logo dir");
    let mut logo_count = 0;
    for entry in fs::read_dir(&logo_src).expect("read assets/logo") {
        let entry = entry.expect("logo entry");
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".png") || name.ends_with(".svg") || name.ends_with(".webp") {
            fs::copy(entry.path(), logo_dst.join(&name)).expect("copy logo");
            logo_count += 1;
        }
    }

    // Observatory paper digests: copied verbatim so each catalog row's
    // "Analysis ->" link (../papers/<ID>.md) resolves on the built site.
    let papers_src = root.join("papers");
    if papers_src.is_dir() {
        let papers_dst = dist.join("papers");
        fs::create_dir_all(&papers_dst).expect("papers dir");
        for entry in fs::read_dir(&papers_src).expect("read papers") {
            let entry = entry.expect("papers entry");
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".md") {
                fs::copy(entry.path(), papers_dst.join(&name)).expect("copy paper digest");
            }
        }
    }

    // Pages
    let thoughts = load_thoughts(&root);
    let mut urls: Vec<String> = Vec::new();
    let add = |urls: &mut Vec<String>, rel: &str, html: String| {
        write(&dist.join(rel), &html);
        urls.push(rel.replace("index.html", "").replace('\\', "/"));
    };

    add(&mut urls, "index.html", page(
        "Authentic Human — Verify. Protect. Monetize.",
        "Human-first AI agency in Houston, TX. Free platform tools, private local AI, likeness protection, simulators and storytelling. Verify. Protect. Monetize.",
        "https://authentichuman.co/", "", true, &home_body()));

    add(&mut urls, "governance/index.html", page(
        "Governance — Authentic Human",
        "Authentic Human governance: C2PA provenance policy, model card (training data: none of yours), NIST AI RMF ethics, WCAG 2.2 AA, AI disclosure TOS.",
        "https://authentichuman.co/governance/", "../", false, &governance_body()));

    add(&mut urls, "about/index.html", page(
        "About — Authentic Human",
        "About Authentic Human: value, system and governance in one place, plus the core paper Your Face Is a Bearer Bond. Houston, TX, since 2018.",
        "https://authentichuman.co/about/", "../", false, &about_body()));

    add(&mut urls, "services/index.html", page(
        "Services — Authentic Human",
        "Authentic Human services by segment/domain playbook or by type: Identity Verification, Protect, Monetization and Simulation resources plus the five services.",
        "https://authentichuman.co/services/", "../", false, &services_index_body()));

    // Resources by type (Playbook-format detail pages).
    for (kind, title, desc) in [
        ("identify", "Identity Verification Resources — Authentic Human", "Provenance, detectors, IDV/liveness and registries: prove what is real and whose it is."),
        ("protect", "Protect Resources — Free Identity and Likeness Tools, No Login — Authentic Human", "Every free Authentic Human identity and likeness protection tool plus the Protect evidence library. No login, nothing uploaded."),
        ("monetization", "Monetization Resources — Authentic Human", "Licensed likeness, revenue share and the market evidence. Scoped per rights holder — sales engineer quote."),
        ("simulation", "Simulation Resources by Domain — Authentic Human", "101 catalogued simulation tools, methods and data APIs grouped by domain, flagged by review status."),
    ] {
        add(&mut urls, &format!("services/resources/{}/index.html", kind), page(
            title, desc,
            &format!("https://authentichuman.co/services/resources/{}/", kind),
            "../../../", false, &resource_library_body(kind)));
    }

    add(&mut urls, "lab/index.html", page(
        "The Lab — Authentic Human",
        "The Authentic Human Lab board: playbooks as resources, one Tool post per pair, big-picture Thoughts, internal projects, the Observatory and the paper.",
        "https://authentichuman.co/lab/", "../", false,
        &lab_board_body(&thoughts, "all", "The Lab",
            "One filtered board: Playbooks as resources, Tools (tool + Thought in one post), big-picture Thoughts, internal projects, the Observatory and the paper.")));

    // /protect/ folded into Protect resources (v4 dedupe); old URL redirects.
    write(&dist.join("protect/index.html"), &redirect_html(
        "../services/resources/protect/",
        "https://authentichuman.co/services/resources/protect/",
        "Protect resources"));
    add(&mut urls, "protect/assetid-beta/index.html", page(
        "AssetID Benchmark Catalog (Beta / WIP) — Authentic Human",
        "First-run AssetID benchmark catalog: asset type x stage x generation, ownership-read and notify confidence. Beta, continuously updated.",
        "https://authentichuman.co/protect/assetid-beta/", "../../", false, &assetid_beta_body()));


    for s in SERVICES {
        add(&mut urls, &format!("services/{}/index.html", s.slug), page(
            &format!("{} — Authentic Human", s.title),
            s.meta,
            &format!("https://authentichuman.co/services/{}/", s.slug),
            "../../", false, &service_body(s)));
    }

    // The Bearer Bond workbench — the paper's interactive edition, in the
    // LMA area. The canvas (services/likeness-agent/bearer-bond/
    // canvas.html) is served plus the bearer_bond_page() site layer; its
    // sibling paper.pdf (the current edition of the paper — regenerate
    // with tools/build-paper-pdf.sh when the draft updates) is copied
    // next to the page so the layer's download links resolve, and the
    // Observatory catalog is emitted as observatory.json next to the
    // page for the workbench's "Insert from the Observatory" panel.
    {
        let bb_src = root.join("services/likeness-agent/bearer-bond");
        let canvas = fs::read_to_string(bb_src.join("canvas.html"))
            .unwrap_or_else(|e| panic!("read bearer-bond canvas: {}", e));
        add(&mut urls, "services/likeness-agent/bearer-bond/index.html",
            bearer_bond_page(&canvas));
        fs::copy(
            bb_src.join("paper.pdf"),
            dist.join("services/likeness-agent/bearer-bond/paper.pdf"),
        )
        .unwrap_or_else(|e| panic!("copy bearer-bond paper.pdf: {}", e));
        write(
            &dist.join("services/likeness-agent/bearer-bond/observatory.json"),
            &observatory_json(),
        );
    }

    add(&mut urls, "observatory/index.html", page(
        "The Observatory — Authentic Human Research Watch",
        "The Observatory: Authentic Human's open research catalog — every finding tracked on whether authenticity becomes the most valuable asset, searchable by section, stance, source type, confidence and importance.",
        "https://authentichuman.co/observatory/", "../", false, &observatory_body()));

    // Thoughts: posts authored as markdown in thoughts/; media in
    // thoughts/<slug>/ is copied next to each rendered post page.
    for t in &thoughts {
        let src_dir = root.join("thoughts").join(&t.slug);
        if src_dir.is_dir() {
            let dst_dir = dist.join("thoughts").join(&t.slug);
            fs::create_dir_all(&dst_dir).expect("thought media dir");
            for entry in fs::read_dir(&src_dir).expect("read thought media") {
                let entry = entry.expect("thought media entry");
                let p = entry.path();
                if p.is_file() {
                    fs::copy(&p, dst_dir.join(entry.file_name())).expect("copy thought media");
                }
            }
        }
    }
    add(&mut urls, "thoughts/index.html", page(
        "Thoughts — Authentic Human",
        "Thoughts: big-picture long-form explainers only, with video previews. Tool Thoughts live inside their one Tool post.",
        "https://authentichuman.co/thoughts/", "../", false,
        &lab_board_body(&thoughts, "thought", "Thoughts",
            "Big-picture explainers only. The Thought about a tool lives inside that tool's one Tool post — filter Tools to find them.")));

    add(&mut urls, "tools/index.html", page(
        "Tools — Authentic Human Lab",
        "Free interactive tools, each one post with the full Thought behind it. Filter by domain, sort or group.",
        "https://authentichuman.co/tools/", "../", false,
        &lab_board_body(&thoughts, "tool", "Tools",
            "One Tool post per pair: canvas on top, the full Thought below. Filter by domain, sort, or group by domain.")));

    // One Tool post per pair (v4): /tools/<base>/ = canvas #tool + full
    // Thought #thought. Old /thoughts/<base>/ and /thoughts/<base>-mini/
    // redirect to the anchors so published social links keep working.
    // Media files still copy under thoughts/<slug>/ (above).
    for t in &thoughts {
        if is_tool(t) {
            let base_slug = t.slug.strip_suffix("-mini").unwrap_or(&t.slug).to_string();
            let base = thoughts.iter().find(|p| p.slug == base_slug);
            add(&mut urls, &format!("tools/{}/index.html", base_slug), page(
                &format!("{} — Authentic Human", base.map(|b| b.title.as_str()).unwrap_or(&t.title)),
                base.map(|b| b.summary.as_str()).unwrap_or(&t.summary),
                &format!("https://authentichuman.co/tools/{}/", base_slug),
                "../../", false, &tool_page_body(t, base)));
            write(&dist.join(format!("thoughts/{}/index.html", t.slug)), &redirect_html(
                &format!("../../tools/{}/#tool", base_slug),
                &format!("https://authentichuman.co/tools/{}/", base_slug),
                "the one Tool post"));
            continue;
        }
        if is_tool_thought(t) && thoughts.iter().any(|p| p.slug == format!("{}-mini", t.slug)) {
            write(&dist.join(format!("thoughts/{}/index.html", t.slug)), &redirect_html(
                &format!("../../tools/{}/#thought", t.slug),
                &format!("https://authentichuman.co/tools/{}/", t.slug),
                "the one Tool post"));
            continue;
        }
        if !t.html_file.is_empty() {
            // Standalone canvas Thought (on-chain ledger): verbatim + strip.
            let src = root.join("thoughts").join(&t.slug).join(&t.html_file);
            let canvas = fs::read_to_string(&src)
                .unwrap_or_else(|e| panic!("read {:?}: {}", src, e));
            write(&dist.join(format!("thoughts/{}/index.html", t.slug)),
                &standalone_thought_page(&canvas, None));
            urls.push(format!("thoughts/{}/", t.slug));
            continue;
        }
        add(&mut urls, &format!("thoughts/{}/index.html", t.slug), page(
            &format!("{} — Authentic Human", t.title),
            &t.summary,
            &format!("https://authentichuman.co/thoughts/{}/", t.slug),
            "../../", false, &thought_body(t)));
    }

    // /blog/ duplicate index removed (v4): redirects to segment playbooks;
    // /blog/<slug>/ industry chapters are preserved below.
    write(&dist.join("blog/index.html"), &redirect_html(
        "../playbooks/", "https://authentichuman.co/playbooks/", "segment playbooks"));

    add(&mut urls, "playbooks/index.html", page(
        "Playbooks by Segment — Authentic Human",
        "Authentic Human playbooks by segment/domain: events and festivals, creators and likeness, research labs and universities, campaigns. Ideal customers, hired proof, owned R&D.",
        "https://authentichuman.co/playbooks/", "../", false, &playbooks_index_body()));

    for seg in SEGMENTS {
        add(&mut urls, &format!("playbooks/{}/index.html", seg.slug), page(
            &format!("{} Playbook — Authentic Human", seg.title),
            seg.hook,
            &format!("https://authentichuman.co/playbooks/{}/", seg.slug),
            "../../", false, &segment_body(seg)));
    }

    for b in BLOGS {
        add(&mut urls, &format!("blog/{}/index.html", b.slug), page(
            &format!("{} Playbook — Authentic Human", b.niche),
            &format!("{} Free tools and the playbook inside.", b.hook),
            &format!("https://authentichuman.co/blog/{}/", b.slug),
            "../../", false, &blog_body(b)));
    }

    // Musicians blog merged into Influencers/Creators 2026-10-27 — keep the
    // old URL working with a redirect (not in the sitemap).
    write(&dist.join("blog/musicians/index.html"),
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Moved — Authentic Human</title><meta http-equiv=\"refresh\" content=\"0; url=../influencers-creators/\"><link rel=\"canonical\" href=\"https://authentichuman.co/blog/influencers-creators/\"></head><body><p>The Musicians playbook now lives inside <a href=\"../influencers-creators/\">Influencers, Creators &amp; Musicians</a>.</p></body></html>\n");

    // 404 (absolute asset paths: Pages serves it at any depth)
    let mut nf = head("Page not found — Authentic Human",
        "That page does not exist. Authentic Human — Verify. Protect. Monetize.",
        "https://authentichuman.co/404.html", "/", false);
    nf.push_str("<body><main><section><div class=\"wrap\"><div class=\"eyebrow\">404</div><h1 style=\"font-size:clamp(38px,6vw,60px)\">Not found.</h1><p class=\"lede\">Thank you for looking. This human couldn't find that page either.</p><p><a class=\"btn primary\" href=\"/\">Back to Authentic Human</a></p></div></section></main></body></html>");
    write(&dist.join("404.html"), &nf);

    // robots, sitemap, CNAME
    write(&dist.join("robots.txt"),
        "User-agent: *\nAllow: /\nSitemap: https://authentichuman.co/sitemap.xml\nHost: https://authentichuman.co\n");
    let mut sm = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for u in &urls {
        sm.push_str(&format!("<url><loc>https://authentichuman.co/{}</loc></url>\n", u));
    }
    sm.push_str("</urlset>\n");
    write(&dist.join("sitemap.xml"), &sm);
    write(&dist.join("CNAME"), "authentichuman.co\n");

    println!("Built {} pages, {} theme files, {} logo assets into dist/", urls.len(), THEMES.len(), logo_count);
}
