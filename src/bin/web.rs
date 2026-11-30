use axum::extract::{DefaultBodyLimit, Multipart, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::{get, post};
use axum::Router;
use margin_workchart::parse::fmt_nzd;
use margin_workchart::pathway::{
    featured, headlines, Adherence, Check, Friction, LoopCase, OutcomeResult, QualityHeadlines,
    Rag, RedFlag, Scale, Verdict,
};
use margin_workchart::{project_root, run_dirs, run_example, Report};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

struct App {
    report: Mutex<Report>,
    root: PathBuf,
}

#[derive(Debug, Default, Deserialize)]
struct Q {
    person: Option<String>,
    practice: Option<String>,
    flag: Option<String>,
    check: Option<String>,
    view: Option<String>,
    /// Roll-ups: place level, service level, and "level:value" slices.
    place: Option<String>,
    service: Option<String>,
    pf: Option<String>,
    sf: Option<String>,
}

#[tokio::main]
async fn main() {
    let root = project_root();
    let report = run_example(&root).expect("example pipeline");
    let state = Arc::new(App {
        report: Mutex::new(report),
        root,
    });
    let app = Router::new()
        .route("/", get(home))
        .route("/operational", get(operational))
        .route("/analytical", get(analytical))
        .route("/tactical", get(tactical))
        .route("/strategic", get(strategic))
        .route("/rollups", get(rollups))
        .route("/about", get(about))
        .route("/reset", post(reset))
        .route("/upload", post(upload))
        .route("/health", get(|| async { "ok" }))
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024))
        .with_state(state);
    let addr = std::env::var("MW_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let listener = TcpListener::bind(&addr).await.expect("bind");
    eprintln!("margin-workchart listening on http://{addr}");
    axum::serve(listener, app).await.expect("server");
}

async fn home(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_landing(&r, &q))
}

async fn operational(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_operational(&r, &q))
}

async fn analytical(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_analytical(&r, &q))
}

async fn tactical(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_tactical(&r, &q))
}

async fn strategic(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_strategic(&r, &q))
}

async fn rollups(State(app): State<Arc<App>>, Query(q): Query<Q>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_rollups(&r, &q))
}

async fn about(State(app): State<Arc<App>>) -> Html<String> {
    let r = app.report.lock().unwrap();
    Html(render_about(&r))
}

async fn reset(State(app): State<Arc<App>>) -> impl IntoResponse {
    match run_example(&app.root) {
        Ok(rep) => {
            *app.report.lock().unwrap() = rep;
            Redirect::to("/").into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

async fn upload(State(app): State<Arc<App>>, mut mp: Multipart) -> impl IntoResponse {
    let tmp = std::env::temp_dir().join(format!("mw-upload-{}", std::process::id()));
    let raw = tmp.join("raw");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&raw).ok();
    let mut got = 0u32;
    while let Ok(Some(field)) = mp.next_field().await {
        let name = field.file_name().unwrap_or("file.csv").to_string();
        if !name.to_ascii_lowercase().ends_with(".csv") {
            continue;
        }
        let bytes = field.bytes().await.unwrap_or_default();
        let dest = raw.join(std::path::Path::new(&name).file_name().unwrap_or_default());
        if let Err(e) = std::fs::write(&dest, bytes) {
            return (StatusCode::BAD_REQUEST, e.to_string()).into_response();
        }
        got += 1;
    }
    if got == 0 {
        return (StatusCode::BAD_REQUEST, "no CSV files").into_response();
    }
    let fees = app.root.join("data/example/ref/service_fees.csv");
    match run_dirs(&raw, &fees, margin_workchart::as_of_default()) {
        Ok(rep) => {
            *app.report.lock().unwrap() = rep;
            Redirect::to("/").into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn rag_class(r: Rag) -> &'static str {
    match r {
        Rag::Red => "rag-red",
        Rag::Amber => "rag-amber",
        Rag::Green => "rag-green",
    }
}

fn verdict_class(v: Verdict) -> &'static str {
    match v {
        Verdict::Yes => "v-yes",
        Verdict::No => "v-no",
        Verdict::Unknown => "v-unk",
    }
}

fn result_class(r: OutcomeResult) -> &'static str {
    match r {
        OutcomeResult::Kept => "v-yes",
        OutcomeResult::Broken => "v-no",
        OutcomeResult::InProgress => "v-unk",
    }
}

fn pct(v: Option<f64>) -> String {
    match v {
        Some(x) => format!("{:.0}%", x * 100.0),
        None => "—".into(),
    }
}

fn qs(path: &str, person: &str, practice: &str, view: View, extra: &str) -> String {
    let mut s = format!(
        "{}?view={}&person={}&practice={}",
        path,
        view.as_str(),
        urlenc(person),
        urlenc(practice)
    );
    if !extra.is_empty() {
        s.push('&');
        s.push_str(extra);
    }
    s
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Client,
    Business,
}

impl View {
    fn parse(s: Option<&str>) -> Self {
        match s.map(|x| x.trim().to_ascii_lowercase()) {
            Some(ref x) if x == "client" || x == "person" || x == "journey" => View::Client,
            _ => View::Business,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            View::Client => "client",
            View::Business => "business",
        }
    }
    fn scale(self) -> Scale {
        match self {
            View::Client => Scale::Person,
            View::Business => Scale::Practice,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Landing,
    Operational,
    Analytical,
    Tactical,
    Strategic,
    Rollups,
    About,
}

impl Page {
    fn path(self) -> &'static str {
        match self {
            Page::Landing => "/",
            Page::Operational => "/operational",
            Page::Analytical => "/analytical",
            Page::Tactical => "/tactical",
            Page::Strategic => "/strategic",
            Page::Rollups => "/rollups",
            Page::About => "/about",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Page::Landing => "Landing",
            Page::Operational => "Operational",
            Page::Analytical => "Analytical",
            Page::Tactical => "Tactical",
            Page::Strategic => "Strategic",
            Page::Rollups => "Place × service",
            Page::About => "About",
        }
    }
}

#[derive(Clone, Copy)]
struct Stages {
    pain: bool,
    diagnosis: bool,
    plan: bool,
    goal: bool,
}

fn fmt_measure(value: &str, unit: &str) -> String {
    let v = value.trim();
    let u = unit.trim();
    if u.is_empty() {
        v.to_string()
    } else if u.starts_with('/') || u.starts_with('%') {
        format!("{v}{u}")
    } else {
        format!("{v} {u}")
    }
}

fn first_sentence(s: &str) -> String {
    let s = s.trim();
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'.' {
            let next = bytes.get(i + 1).copied();
            // Do not split on a decimal such as NZD 2365.00
            if matches!(next, Some(b'0'..=b'9')) {
                i += 1;
                continue;
            }
            return s[..=i].trim().to_string();
        }
        i += 1;
    }
    s.to_string()
}

fn cases_n(n: i64) -> String {
    if n == 1 {
        "1 case".into()
    } else if n <= 0 {
        String::new()
    } else {
        format!("{n} cases")
    }
}

fn milestone_tally(c: &LoopCase) -> String {
    let mut done = 0;
    let mut missed = 0;
    let mut planned = 0;
    for m in &c.plan.milestones {
        match m.status.to_ascii_lowercase().as_str() {
            "done" => done += 1,
            "missed" => missed += 1,
            _ => planned += 1,
        }
    }
    format!("{done} done · {missed} missed · {planned} planned")
}

fn headlines_for(cases: &[LoopCase], scale: Scale) -> QualityHeadlines {
    let subset: Vec<LoopCase> = cases.iter().filter(|c| c.scale == scale).cloned().collect();
    headlines(&subset)
}

fn selected<'a>(r: &'a Report, q: &Q) -> (View, Option<&'a LoopCase>, Option<&'a LoopCase>, &'a str, &'a str) {
    let view = View::parse(q.view.as_deref());
    let person = featured(&r.pathway.cases, Scale::Person, q.person.as_deref());
    let practice = featured(&r.pathway.cases, Scale::Practice, q.practice.as_deref());
    let person_id = person.map(|c| c.id.as_str()).unwrap_or("");
    let practice_id = practice.map(|c| c.id.as_str()).unwrap_or("");
    // Lifetime of ids is tied to person/practice which live in r — but we return &str from those.
    // We cannot return person_id as &'a str easily if it's a local. Return the options and extract outside.
    let _ = (view, person, practice, person_id, practice_id);
    (view, person, practice, person.map(|c| c.id.as_str()).unwrap_or(""), practice.map(|c| c.id.as_str()).unwrap_or(""))
}

fn urlenc(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' => c.to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

fn render_check(c: &Check) -> String {
    format!(
        r###"<div class="check">
  <div class="check-q">{q}</div>
  <span class="badge {cls}">{v}</span>
  <p class="evidence">{ev}</p>
</div>"###,
        q = esc(&c.question),
        cls = verdict_class(c.verdict),
        v = c.verdict.as_str(),
        ev = esc(&c.evidence),
    )
}

fn render_adherence(a: &Adherence) -> String {
    let dev: String = a
        .deviations
        .iter()
        .map(|d| format!("<li>{}</li>", esc(d)))
        .collect();
    let width = (a.pct * 100.0).clamp(0.0, 100.0);
    format!(
        r###"<div class="check">
  <div class="check-q">{q}</div>
  <span class="badge {cls}">{v} · {followed}/{total} steps · {pct:.0}%</span>
  <div class="bar"><span style="width:{width}%"></span></div>
  <ul class="deviations">{dev}</ul>
</div>"###,
        q = esc(&a.question),
        cls = verdict_class(a.verdict),
        v = a.verdict.as_str(),
        followed = a.steps_followed,
        total = a.steps_total,
        pct = a.pct * 100.0,
        width = width,
        dev = dev,
    )
}


fn footer() -> &'static str {
    "Harbour Physio (EXAMPLE) is fictional synthetic data, not a real clinic and not a real patient. Every client and staff name carries EXAMPLE. The figures are not a commercial result."
}

fn render_nav(page: Page, person: &str, practice: &str, view: View) -> String {
    let items = [
        Page::Landing,
        Page::Operational,
        Page::Analytical,
        Page::Tactical,
        Page::Strategic,
        Page::Rollups,
        Page::About,
    ];
    let links: String = items
        .iter()
        .map(|p| {
            let on = if *p == page { " on" } else { "" };
            let href = if *p == Page::About || *p == Page::Landing || *p == Page::Rollups {
                p.path().to_string()
            } else {
                qs(p.path(), person, practice, view, "")
            };
            format!(
                r#"<a class="{cls}" href="{href}">{label}</a>"#,
                cls = format!("nav-a{on}"),
                href = href,
                label = p.label(),
            )
        })
        .collect();
    format!(r#"<nav class="site-nav" aria-label="Dashboards">{links}</nav>"#, links = links)
}

fn render_perspective(page: Page, person: &str, practice: &str, view: View) -> String {
    if page == Page::Landing || page == Page::About || page == Page::Rollups {
        return String::new();
    }
    let client = if view == View::Client { " on" } else { "" };
    let business = if view == View::Business { " on" } else { "" };
    let c_href = qs(page.path(), person, practice, View::Client, "");
    let b_href = qs(page.path(), person, practice, View::Business, "");
    format!(
        r###"<div class="pview" role="navigation" aria-label="Perspective">
  <a class="pv{client}" href="{c_href}">Client · treatment journey</a>
  <a class="pv{business}" href="{b_href}">Business · friction and loss</a>
</div>"###,
        client = client,
        business = business,
        c_href = c_href,
        b_href = b_href,
    )
}

fn shared_css() -> &'static str {
    r###"
:root {
  --ink:#1b2430; --muted:#5c6773; --paper:#eef1f5; --card:#fff;
  --line:#d5dbe3; --red:#c0392b; --amber:#d68910; --green:#1e8449;
  --navy:#16324f; --flag:#c0392b; --okbg:#e8f6ee; --nobg:#fdecea; --unkbg:#f8f0e0;
}
* { box-sizing:border-box; }
body { margin:0; background:var(--paper); color:var(--ink);
  font:15px/1.45 "IBM Plex Sans", "Segoe UI", sans-serif; }
a { color:var(--navy); }
.wrap { max-width:1320px; margin:0 auto; padding:0 24px 64px; }
.top { background:var(--navy); color:#f4f7fb; padding:14px 0 12px; }
.top .wrap { display:flex; justify-content:space-between; align-items:flex-end; gap:24px; padding-bottom:0; }
.eyebrow { letter-spacing:.12em; text-transform:uppercase; font-size:11px; color:#c9d6e5; margin:0 0 6px; }
.top h1 { margin:0; font-family:"Iowan Old Style", Palatino, serif; font-size:26px; font-weight:600; }
.top .sub { margin:8px 0 0; max-width:46rem; color:#d5e0ec; }
.example { display:inline-block; border:1px solid #e8d9a8; color:#e8d9a8;
  font-size:11px; letter-spacing:.08em; text-transform:uppercase; padding:2px 8px; margin-bottom:8px; }
.site-nav { display:flex; flex-wrap:wrap; gap:4px; align-items:center; }
.site-nav a { color:#d5e0ec; text-decoration:none; font-size:13px; padding:6px 11px; border-radius:99px; }
.site-nav a.on { background:#fff; color:var(--navy); font-weight:600; }
.site-nav a:hover { background:rgba(255,255,255,.12); }
.pview { display:inline-flex; background:#fff; border:1px solid var(--line); border-radius:99px; padding:3px; margin:14px 0 8px; }
.pview a { text-decoration:none; color:var(--ink); padding:8px 16px; border-radius:99px; font-size:13px; font-weight:600; }
.pview a.on { background:var(--navy); color:#fff; }
.pview a:hover:not(.on) { background:#eef1f5; }
.headlines { display:grid; grid-template-columns:repeat(4,1fr); gap:12px; margin:20px 0 8px; }
.headline { background:var(--card); border:1px solid var(--line); border-radius:8px;
  padding:14px 16px; text-decoration:none; color:inherit; display:block; }
.headline.on, .headline:hover { border-color:var(--navy); }
.hl-l { display:block; font-size:11px; letter-spacing:.08em; text-transform:uppercase; color:var(--muted); }
.hl-v { display:block; font-size:36px; font-family:"Iowan Old Style", Palatino, serif; line-height:1.1; margin:4px 0; }
.hl-d { display:block; font-size:12px; color:var(--muted); }
.lg-row { display:grid; grid-template-columns: 160px 1fr 1fr; gap:12px; margin:0 0 10px; align-items:stretch; }
.lg-type { padding:10px 4px 4px; }
.lg-type h2 { margin:0 0 4px; font-family:"Iowan Old Style", Palatino, serif; font-size:22px; }
.lg-type p { margin:0; color:var(--muted); font-size:13px; }
.insight { background:#fff; border:1px solid var(--line); border-radius:12px; padding:12px 16px;
  text-decoration:none; color:inherit; display:flex; flex-direction:column; min-height:0; }
.insight:hover { border-color:var(--navy); }
.insight.client { border-top:4px solid var(--navy); }
.insight.business { border-top:4px solid var(--red); }
.ins-kicker { font-size:11px; letter-spacing:.12em; text-transform:uppercase; color:var(--muted); }
.insight h3 { margin:2px 0 4px; font-family:"Iowan Old Style", Palatino, serif; font-size:18px; font-weight:600;
  white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.ins-fig { font-size:26px; font-family:"Iowan Old Style", Palatino, serif; margin:0 0 4px; color:var(--navy); line-height:1.1; }
.insight.business .ins-fig { color:var(--red); }
.ins-body { margin:0 0 8px; flex:1; font-size:13px; display:-webkit-box; -webkit-line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; }
.ins-go { font-size:13px; font-weight:600; color:var(--navy); }
.lg-legend { display:grid; grid-template-columns: 160px 1fr 1fr; gap:12px; margin:8px 0 2px; font-size:11px;
  letter-spacing:.1em; text-transform:uppercase; color:var(--muted); }
.lg-legend span { text-align:left; }
.fr-list { display:flex; flex-direction:column; gap:6px; }
.fr { display:grid; grid-template-columns: 40px minmax(200px,1.4fr) minmax(130px,160px) 90px minmax(220px,1fr); gap:10px 12px; align-items:center;
  text-decoration:none; color:inherit; background:#fbfcfe; border:1px solid var(--line);
  border-radius:8px; padding:8px 12px; }
.fr.top { border-color:var(--red); background:#fdecea; }
.fr.on { outline:2px solid var(--navy); }
.fr-rank { font-size:22px; font-family:"Iowan Old Style", Palatino, serif; line-height:1; color:var(--navy); }
.fr.top .fr-rank { color:var(--red); }
.fr-title { font-weight:600; }
.fr-title small { display:block; font-weight:400; font-size:11px; color:var(--muted); margin-top:2px;
  white-space:nowrap; overflow:hidden; text-overflow:ellipsis; max-width:100%; }
.fr-loss { font-size:20px; font-family:"Iowan Old Style", Palatino, serif; white-space:nowrap; text-align:right; }
.fr-n { font-size:12px; color:var(--muted); white-space:nowrap; }
.fr-checks { font-size:12px; }
.fr-checks .badge { margin:0 2px 2px 0; }
.loss-line { margin:4px 0 8px; font-size:13px; color:var(--navy); }
@media (max-width: 1100px) {
  .fr { grid-template-columns: 40px 1fr 1fr; }
  .fr-n, .fr-checks { grid-column: 2 / -1; }
  .lg-row { grid-template-columns: 1fr; }
}
.lanes { display:grid; grid-template-columns:1fr; gap:20px; align-items:start; }
.lane { background:var(--card); border:1px solid var(--line); border-radius:10px; overflow:hidden; }
.lane-h { padding:18px 20px 12px; border-bottom:1px solid var(--line); }
.lane-h .scale { margin:0; font-size:11px; letter-spacing:.12em; text-transform:uppercase; color:var(--muted); }
.lane-h h2 { margin:4px 0 0; font-size:22px; font-family:"Iowan Old Style", Palatino, serif; }
.subject { margin:2px 0 8px; color:var(--muted); }
.case-tabs { display:flex; flex-wrap:wrap; gap:6px; }
.case-tab { font-size:12px; padding:3px 8px; border:1px solid var(--line); border-radius:99px; text-decoration:none; color:var(--ink); }
.case-tab.on { background:var(--navy); color:#fff; border-color:var(--navy); }
.stage { padding:16px 20px; border-top:1px solid var(--line); }
.stage h3 { margin:0 0 8px; font-size:13px; letter-spacing:.08em; text-transform:uppercase; color:var(--navy); }
.sn { display:inline-block; width:20px; height:20px; border-radius:50%; background:var(--navy); color:#fff;
  text-align:center; line-height:20px; font-size:11px; margin-right:6px; }
.statement { margin:0 0 8px; }
.measures { display:flex; flex-wrap:wrap; gap:8px; margin:8px 0; }
.measure { border:1px solid var(--line); border-radius:6px; padding:8px 10px; min-width:140px; }
.measure .mn { display:block; font-size:11px; color:var(--muted); text-transform:uppercase; letter-spacing:.06em; }
.measure .mv { display:block; font-size:22px; font-family:"Iowan Old Style", Palatino, serif; }
.measure .mt { display:block; font-size:11px; color:var(--muted); }
.rag-red { border-left:4px solid var(--red); }
.rag-amber { border-left:4px solid var(--amber); }
.rag-green { border-left:4px solid var(--green); }
.check { background:#f7f9fb; border-radius:6px; padding:10px 12px; margin:10px 0; }
.check-q { font-size:12px; letter-spacing:.06em; text-transform:uppercase; color:var(--muted); margin-bottom:4px; }
.badge { display:inline-block; font-size:12px; font-weight:600; padding:2px 8px; border-radius:99px; }
.v-yes { background:var(--okbg); color:var(--green); }
.v-no { background:var(--nobg); color:var(--red); }
.v-unk { background:var(--unkbg); color:var(--amber); }
.evidence { margin:6px 0 0; font-size:13px; color:var(--muted); }
.bar { height:6px; background:#e4e9ef; border-radius:99px; overflow:hidden; margin:8px 0; }
.bar span { display:block; height:100%; background:var(--navy); }
.deviations { margin:6px 0 0; padding-left:18px; font-size:13px; }
.milestones { list-style:none; margin:8px 0; padding:0; }
.ms { border-left:3px solid var(--line); padding:6px 0 6px 10px; margin:6px 0; }
.ms strong { display:block; }
.ms span { margin-right:10px; }
.ms.done { border-color:var(--green); }
.ms.missed { border-color:var(--red); }
.ms.planned { border-color:var(--line); }
.ms em { font-style:normal; font-size:11px; text-transform:uppercase; letter-spacing:.06em; color:var(--muted); }
.ms .notes { font-size:12px; color:var(--muted); }
.goal-grid { display:grid; grid-template-columns:1fr 1fr; gap:10px; margin:8px 0; }
.lbl { font-size:11px; letter-spacing:.06em; text-transform:uppercase; color:var(--muted); }
.goal-grid p { margin:2px 0 0; }
table.ev { width:100%; border-collapse:collapse; font-size:13px; margin-top:8px; }
table.ev th, table.ev td { text-align:left; padding:6px 8px; border-bottom:1px solid var(--line); vertical-align:top; }
td.num { text-align:right; font-variant-numeric:tabular-nums; }
.bad { color:#b42318; font-weight:600; }
.tbl { overflow-x:auto; }
table.ev th { font-size:11px; letter-spacing:.06em; text-transform:uppercase; color:var(--muted); }
.panel { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:18px 20px; margin:20px 0; }
.panel h2 { margin:0 0 6px; font-size:18px; }
.lede { margin:0 0 12px; color:var(--muted); }
.kpis { display:grid; grid-template-columns:repeat(4,1fr); gap:10px; }
.kpi { background:#fbfcfe; border:1px solid var(--line); border-radius:8px; padding:12px; }
.kpi .fn { margin:0; font-size:11px; letter-spacing:.08em; text-transform:uppercase; color:var(--muted); }
.kpi h3 { margin:2px 0 8px; font-size:14px; }
.kpi .big { margin:0; font-size:28px; font-family:"Iowan Old Style", Palatino, serif; }
.kpi .tgt { margin:4px 0 0; font-size:12px; color:var(--muted); }
.flags { display:grid; grid-template-columns:repeat(4,1fr); gap:10px; }
.flag { background:#c0392b; color:#fff; text-decoration:none; border-radius:6px; padding:14px 12px;
  display:flex; justify-content:space-between; align-items:center; min-height:72px; }
.flag.on { outline:3px solid var(--navy); }
.flag .fn { font-size:12px; letter-spacing:.04em; font-weight:600; padding-right:8px; }
.flag .fc { font-size:28px; font-family:"Iowan Old Style", Palatino, serif; }
.flow { display:flex; gap:8px; flex-wrap:wrap; }
.flow-step { background:#fbfcfe; border:1px solid var(--line); border-radius:8px; padding:10px 16px; min-width:140px; }
.fs-n { display:block; font-size:11px; letter-spacing:.08em; text-transform:uppercase; color:var(--muted); }
.fs-c { display:block; font-size:28px; font-family:"Iowan Old Style", Palatino, serif; }
.fs-d { display:block; font-size:12px; color:var(--red); }
.two { display:grid; grid-template-columns:1fr 1fr; gap:20px; }
.pain-list { display:flex; flex-direction:column; gap:8px; }
.pain-row { display:grid; grid-template-columns: 40px 1fr auto; gap:12px; align-items:start;
  text-decoration:none; color:inherit; background:#fbfcfe; border:1px solid var(--line);
  border-radius:8px; padding:10px 14px; }
.pain-row.on { outline:2px solid var(--navy); }
.pain-row.top { border-color:var(--red); background:#fdecea; }
.pain-row strong { display:block; }
.pain-row small { color:var(--muted); }
.pain-row .amt { font-family:"Iowan Old Style", Palatino, serif; font-size:20px; white-space:nowrap; }
footer { color:var(--muted); font-size:12px; margin:32px 0; }
@media (max-width: 960px) {
  .lanes, .headlines, .kpis, .two { grid-template-columns:1fr; }
  .flags { grid-template-columns:1fr 1fr; }
  .top .wrap { flex-direction:column; align-items:flex-start; }
}
"###
}

fn shell(title: &str, sub: &str, page: Page, person: &str, practice: &str, view: View, body: &str) -> String {
    format!(
        r###"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width, initial-scale=1"/>
<title>{title}</title>
<style>{css}</style>
</head>
<body>
<header class="top">
  <div class="wrap">
    <div>
      <span class="example">Synthetic example — not a real clinic or a real patient</span>
      <p class="eyebrow">Better Practice · Decisions Dashboard</p>
      <h1>{h1}</h1>
      <p class="sub">{sub}</p>
    </div>
    {nav}
  </div>
</header>
<main class="wrap">
  {perspective}
  {body}
  <footer>{footer}</footer>
</main>
</body>
</html>"###,
        title = esc(title),
        css = shared_css(),
        h1 = esc("Harbour Physio"),
        sub = esc(sub),
        nav = render_nav(page, person, practice, view),
        perspective = render_perspective(page, person, practice, view),
        body = body,
        footer = footer(),
    )
}

fn render_friction_ranking(frictions: &[Friction], person: &str, practice: &str, view: View) -> String {
    let rows: String = frictions
        .iter()
        .map(|f| {
            let href = qs("/analytical", person, &f.case_id, view, "");
            let on = if f.case_id == practice { " on" } else { "" };
            let top = if f.rank == 1 { " top" } else { "" };
            let loss = if f.loss_valued {
                fmt_nzd(f.loss_cents)
            } else {
                "Not valued".into()
            };
            let n = cases_n(f.evidence_n);
            let checks = format!(
                "<span class=\"badge {d}\">Dx {dv}</span> <span class=\"badge {p}\">Plan {pv}</span> <span class=\"badge {fo}\">Followed {fov}</span> <span class=\"badge {o}\">Outcome {ov}</span>",
                d = verdict_class(f.diagnosis_right),
                dv = f.diagnosis_right.as_str(),
                p = verdict_class(f.protocol_right),
                pv = f.protocol_right.as_str(),
                fo = verdict_class(f.followed),
                fov = f.followed.as_str(),
                o = verdict_class(f.outcome_aligned),
                ov = f.outcome_aligned.as_str(),
            );
            format!(
                r###"<a class="fr{top}{on}" href="{href}">
  <span class="fr-rank">{rank}</span>
  <span class="fr-title">{title}<small>{note}</small></span>
  <span class="fr-loss">{loss}</span>
  <span class="fr-n">{n}</span>
  <span class="fr-checks">{checks}</span>
</a>"###,
                top = top,
                on = on,
                href = href,
                rank = f.rank,
                title = esc(&f.title),
                note = esc(&f.loss_note),
                loss = esc(&loss),
                n = esc(&n),
                checks = checks,
            )
        })
        .collect();
    format!(
        r###"<section class="panel friction" id="friction">
  <h2>Friction where loss is happening</h2>
  <p class="lede">The same meta practice, applied to the practice: each leak is a Pain → Diagnosis → Plan → Goal chain, scored on the same four checks, ranked by derived loss. The top row is the priority. Dollar figures are upper bounds taken from the EXAMPLE extracts and the board’s targets — not a forecast, and not added together (some losses overlap).</p>
  <div class="fr-list">{rows}</div>
</section>"###,
        rows = rows,
    )
}

fn render_lane(
    c: &LoopCase,
    person: &str,
    practice: &str,
    all: &[LoopCase],
    path: &str,
    view: View,
    stages: Stages,
) -> String {
    let measures: String = c
        .pain
        .measures
        .iter()
        .map(|m| {
            let tgt = m.target.trim();
            let tgt_html = if tgt.is_empty() || tgt == "0" || tgt == "0.00" || tgt == "0%" {
                String::new()
            } else {
                format!(r#"<span class="mt">target {}</span>"#, esc(tgt))
            };
            let vu = fmt_measure(&m.value, &m.unit);
            format!(
                r###"<div class="measure {rag}"><span class="mn">{n}</span><span class="mv">{vu}</span>{tgt}</div>"###,
                rag = rag_class(m.rag),
                n = esc(&m.name),
                vu = esc(&vu),
                tgt = tgt_html,
            )
        })
        .collect();
    let ev_rows: String = c
        .diagnosis
        .evidence_rows
        .iter()
        .take(12)
        .map(|r| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                esc(&r.key),
                esc(&r.when),
                esc(&r.who),
                esc(&r.what),
                esc(&r.amount)
            )
        })
        .collect();
    let ev_table = if c.diagnosis.evidence_rows.is_empty() {
        String::new()
    } else {
        format!(
            r###"<table class="ev"><thead><tr><th>Ref</th><th>When</th><th>Who</th><th>What</th><th></th></tr></thead><tbody>{}</tbody></table>"###,
            ev_rows
        )
    };
    let miles: String = c
        .plan
        .milestones
        .iter()
        .map(|m| {
            format!(
                r###"<li class="ms {st}"><strong>{step}</strong><span>{due}</span> <em>{st}</em><div class="notes">{notes}</div></li>"###,
                st = esc(&m.status),
                step = esc(&m.step),
                due = esc(&m.due_text),
                notes = esc(&m.notes),
            )
        })
        .collect();
    let mut peers: Vec<&LoopCase> = all.iter().filter(|o| o.scale == c.scale).collect();
    peers.sort_by_key(|o| o.friction_rank.unwrap_or(999));
    let others: String = peers
        .iter()
        .map(|o| {
            let href = if c.scale == Scale::Person {
                qs(path, &o.id, practice, view, "")
            } else {
                qs(path, person, &o.id, view, "")
            };
            let on = if o.id == c.id { " on" } else { "" };
            format!(
                r###"<a class="case-tab{on}" href="{href}">{title}</a>"###,
                on = on,
                href = href,
                title = esc(&o.title),
            )
        })
        .collect();
    let loss_line = if c.scale == Scale::Practice {
        if c.loss_valued {
            format!(
                r###"<p class="loss-line">{rank}Derived loss <strong>{amt}</strong> — recovered margin committed in advance, an upper bound.</p>"###,
                rank = c.friction_rank.map(|r| format!("Priority #{} · ", r)).unwrap_or_default(),
                amt = fmt_nzd(c.loss_cents),
            )
        } else {
            format!(
                r###"<p class="loss-line">{rank}No dollar recovery is derived from this friction.</p>"###,
                rank = c.friction_rank.map(|r| format!("#{} · ", r)).unwrap_or_default(),
            )
        }
    } else {
        String::new()
    };
    let mut stages_html = String::new();
    if stages.pain {
        stages_html.push_str(&format!(
            r###"<section class="stage" id="{scale}-pain">
    <h3><span class="sn">1</span> Pain</h3>
    <p class="statement">{pain}</p>
    <div class="measures">{measures}</div>
  </section>"###,
            scale = c.scale.as_str(),
            pain = esc(&c.pain.statement),
            measures = measures,
        ));
    }
    if stages.diagnosis {
        stages_html.push_str(&format!(
            r###"<section class="stage" id="{scale}-diagnosis">
    <h3><span class="sn">2</span> Analysis / Diagnosis / Problem</h3>
    <p class="statement">{diagnosis}</p>
    <p class="evidence">{diag_ev}</p>
    {ev_table}
    {diag_check}
  </section>"###,
            scale = c.scale.as_str(),
            diagnosis = esc(&c.diagnosis.statement),
            diag_ev = esc(&c.diagnosis.evidence_text),
            ev_table = ev_table,
            diag_check = render_check(&c.review.diagnosis_right),
        ));
    }
    if stages.plan {
        stages_html.push_str(&format!(
            r###"<section class="stage" id="{scale}-plan">
    <h3><span class="sn">3</span> Plan / Protocol / Milestone</h3>
    <p class="statement"><strong>Protocol:</strong> {protocol}</p>
    <p class="owner"><strong>Owner:</strong> {owner}</p>
    {prot_check}
    <ol class="milestones">{miles}</ol>
    {follow_check}
  </section>"###,
            scale = c.scale.as_str(),
            protocol = esc(&c.plan.protocol_name),
            owner = esc(&c.plan.owner),
            prot_check = render_check(&c.review.protocol_right),
            miles = miles,
            follow_check = render_adherence(&c.review.protocol_followed),
        ));
    }
    if stages.goal {
        stages_html.push_str(&format!(
            r###"<section class="stage" id="{scale}-goal">
    <h3><span class="sn">4</span> Goal / Success</h3>
    <p class="statement">{goal}</p>
    <div class="goal-grid">
      <div><span class="lbl">Expected (set in advance)</span><p>{expected}</p></div>
      <div><span class="lbl">Actual</span><p>{actual}</p></div>
      <div><span class="lbl">Success criteria</span><p>{criteria}</p></div>
      <div><span class="lbl">Result</span><p><span class="badge {res_cls}">{result}</span></p></div>
    </div>
    {out_check}
  </section>"###,
            scale = c.scale.as_str(),
            goal = esc(&c.goal.statement),
            expected = esc(&c.goal.expected),
            actual = esc(&c.goal.actual),
            criteria = esc(&c.goal.success_criteria),
            res_cls = result_class(c.goal.result),
            result = c.goal.result.as_str(),
            out_check = render_check(&c.review.outcome_aligned),
        ));
    }
    format!(
        r###"<article class="lane {scale}">
  <header class="lane-h">
    <p class="scale">{scale_title}</p>
    <h2>{title}</h2>
    <p class="subject">{subject}</p>
    {loss_line}
    <div class="case-tabs">{others}</div>
  </header>
  {stages}
</article>"###,
        scale = c.scale.as_str(),
        scale_title = c.scale.lane_title(),
        title = esc(&c.title),
        subject = esc(&c.subject_name),
        loss_line = loss_line,
        others = others,
        stages = stages_html,
    )
}

fn insight_figure_person(c: &LoopCase) -> String {
    if let Some(m) = c.pain.measures.first() {
        format!("{} {}", m.name, fmt_measure(&m.value, &m.unit))
    } else {
        first_sentence(&c.pain.statement)
    }
}

fn render_insight_card(
    class: &str,
    href: &str,
    title: &str,
    figure: &str,
    body: &str,
    go: &str,
) -> String {
    format!(
        r###"<a class="insight {class}" href="{href}">
  <h3>{title}</h3>
  <p class="ins-fig">{figure}</p>
  <p class="ins-body">{body}</p>
  <span class="ins-go">{go}</span>
</a>"###,
        class = class,
        href = href,
        title = esc(title),
        figure = esc(figure),
        body = esc(body),
        go = esc(go),
    )
}

fn render_landing(r: &Report, q: &Q) -> String {
    let (_view, person, practice, person_id, practice_id) = selected(r, q);
    let person_c = person;
    let practice_c = practice;
    let empty = || render_insight_card("client", "/", "—", "—", "No featured case in the EXAMPLE set.", "");

    let (op_c, an_c, ta_c, st_c) = if let Some(c) = person_c {
        let op = render_insight_card(
            "client",
            &qs("/operational", &c.id, practice_id, View::Client, ""),
            &c.title,
            &insight_figure_person(c),
            &c.pain.statement,
            "Open operational · client →",
        );
        let an = render_insight_card(
            "client",
            &qs("/analytical", &c.id, practice_id, View::Client, ""),
            &c.title,
            &format!("Dx {}", c.review.diagnosis_right.verdict.as_str()),
            &format!(
                "{} {}",
                first_sentence(&c.diagnosis.statement),
                first_sentence(&c.review.diagnosis_right.evidence)
            ),
            "Open analytical · client →",
        );
        let a = &c.review.protocol_followed;
        let ta = render_insight_card(
            "client",
            &qs("/tactical", &c.id, practice_id, View::Client, ""),
            &c.title,
            &format!(
                "{} · {:.0}%",
                a.verdict.as_str(),
                a.pct * 100.0
            ),
            &format!(
                "Owner: {}. {} of {} steps followed. {}",
                c.plan.owner,
                a.steps_followed,
                a.steps_total,
                a.deviations.first().cloned().unwrap_or_default()
            ),
            "Open tactical · client →",
        );
        let st = render_insight_card(
            "client",
            &qs("/strategic", &c.id, practice_id, View::Client, ""),
            &c.title,
            c.goal.result.as_str(),
            &format!(
                "Expected (set in advance): {} Actual: {}",
                first_sentence(&c.goal.expected),
                first_sentence(&c.goal.actual)
            ),
            "Open strategic · client →",
        );
        (op, an, ta, st)
    } else {
        (empty(), empty(), empty(), empty())
    };

    let (op_b, an_b, ta_b, st_b) = if let Some(c) = practice_c {
        let fig = if c.loss_valued {
            fmt_nzd(c.loss_cents)
        } else {
            "Not valued".into()
        };
        let n = r
            .pathway
            .frictions
            .iter()
            .find(|f| f.case_id == c.id)
            .map(|f| cases_n(f.evidence_n))
            .unwrap_or_default();
        let cases_bit = if n.is_empty() { String::new() } else { format!(" {n}.") };
        let op = render_insight_card(
            "business",
            &qs("/operational", person_id, &c.id, View::Business, ""),
            &c.title,
            &fig,
            &format!(
                "{}{} This is priority #{} — the largest derived leak.",
                first_sentence(&c.pain.statement),
                cases_bit,
                c.friction_rank.unwrap_or(1)
            ),
            "Open operational · business →",
        );
        let an = render_insight_card(
            "business",
            &qs("/analytical", person_id, &c.id, View::Business, ""),
            &c.title,
            &format!("Dx {}", c.review.diagnosis_right.verdict.as_str()),
            &format!(
                "{} {}",
                first_sentence(&c.diagnosis.statement),
                first_sentence(&c.review.diagnosis_right.evidence)
            ),
            "Open analytical · business →",
        );
        let a = &c.review.protocol_followed;
        let ta = render_insight_card(
            "business",
            &qs("/tactical", person_id, &c.id, View::Business, ""),
            &c.title,
            &format!(
                "{} · {:.0}%",
                a.verdict.as_str(),
                a.pct * 100.0
            ),
            &format!(
                "Owner: {}. {} of {} steps followed. {}",
                c.plan.owner,
                a.steps_followed,
                a.steps_total,
                a.deviations.first().cloned().unwrap_or_default()
            ),
            "Open tactical · business →",
        );
        let st = render_insight_card(
            "business",
            &qs("/strategic", person_id, &c.id, View::Business, ""),
            &c.title,
            &format!("{} · {}", c.goal.result.as_str(), fig),
            &format!(
                "Expected (set in advance): {} Actual: {}",
                first_sentence(&c.goal.expected),
                first_sentence(&c.goal.actual)
            ),
            "Open strategic · business →",
        );
        (op, an, ta, st)
    } else {
        (empty(), empty(), empty(), empty())
    };

    let row = |name: &str, qn: &str, client: &str, business: &str| {
        format!(
            r###"<div class="lg-row">
  <div class="lg-type"><h2>{name}</h2><p>{qn}</p></div>
  {client}
  {business}
</div>"###,
            name = esc(name),
            qn = esc(qn),
            client = client,
            business = business,
        )
    };
    let body = format!(
        r###"<p class="lede" style="margin-top:18px">Dashboards exist to decide actions. One key insight from each of the four, in both perspectives. Each line opens its full dashboard.</p>
<div class="lg-legend"><span></span><span>Client · treatment journey</span><span>Business · friction and loss</span></div>
{r1}{r2}{r3}{r4}"###,
        r1 = row("Operational", "Pain — what needs action now", &op_c, &op_b),
        r2 = row("Analytical", "Diagnosis — why it is happening", &an_c, &an_b),
        r3 = row("Tactical", "Plan — is the fix on track?", &ta_c, &ta_b),
        r4 = row("Strategic", "Goal — outcome vs what was set in advance", &st_c, &st_b),
    );
    shell(
        "Decisions Dashboard · Harbour Physio (EXAMPLE)",
        "The same meta practice diagnoses a person’s treatment journey and the friction where loss is happening in the business. Four insights, two perspectives, each opening a full dashboard. As of 13 Nov 2026.",
        Page::Landing,
        person_id,
        practice_id,
        View::Business,
        &body,
    )
}

fn render_flags(r: &Report, q: &Q, person: &str, practice: &str, view: View, ids: &[&str]) -> String {
    let flags: String = r
        .pathway
        .red_flags
        .iter()
        .filter(|f| ids.is_empty() || ids.contains(&f.id.as_str()))
        .map(|f| {
            let href = qs("/operational", person, practice, view, &format!("flag={}", urlenc(&f.id)));
            let on = if q.flag.as_deref() == Some(&f.id) { " on" } else { "" };
            format!(
                r###"<a class="flag{on}" href="{href}"><span class="fn">{name}</span><span class="fc">{count}</span></a>"###,
                on = on,
                href = href,
                name = esc(&f.name),
                count = f.count,
            )
        })
        .collect();
    let drill = if let Some(id) = q.flag.as_deref() {
        r.pathway
            .red_flags
            .iter()
            .find(|f| f.id == id)
            .map(render_flag_drill)
            .unwrap_or_default()
    } else {
        String::new()
    };
    format!(
        r###"<section class="panel" id="red-flags">
  <h2>Red flags</h2>
  <p class="lede">{lede}</p>
  <div class="flags">{flags}</div>
  {drill}
</section>"###,
        lede = if view == View::Client {
            "Journey lists a clinician opens: who did not attend, who has not been seen or discharged, which visits have no condition. Click a flag for the drill-down."
        } else {
            "The lists a department manager opens to analyse a blockage or implement an action. Click a flag for the drill-down."
        },
        flags = flags,
        drill = drill,
    )
}

fn render_flag_drill(f: &RedFlag) -> String {
    let rows: String = f
        .rows
        .iter()
        .map(|r| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                esc(&r.key),
                esc(&r.when),
                esc(&r.who),
                esc(&r.what),
                esc(&r.amount)
            )
        })
        .collect();
    format!(
        r###"<div class="drill" style="margin-top:14px"><h3>{name} · {n}</h3>
        <p class="lede">{note}</p>
        <table class="ev"><thead><tr><th>Ref</th><th>When</th><th>Who</th><th>What</th><th></th></tr></thead><tbody>{rows}</tbody></table></div>"###,
        name = esc(&f.name),
        n = cases_n(f.count),
        note = esc(&f.board_note),
        rows = rows,
    )
}

fn render_flow(r: &Report, view: View) -> String {
    let flow: String = r
        .analysis
        .flow
        .iter()
        .map(|s| {
            format!(
                r###"<div class="flow-step"><span class="fs-n">{n}</span><span class="fs-c">{c}</span><span class="fs-d">{d}</span></div>"###,
                n = esc(&s.name),
                c = s.count,
                d = if s.drop_from_previous > 0 {
                    format!("−{} drop", s.drop_from_previous)
                } else {
                    String::new()
                },
            )
        })
        .collect();
    let (title, lede) = if view == View::Client {
        (
            "Client journey flow",
            "Booked → Attended → Charged → Condition discharged. The path of the treatment journey, as of 13 Nov 2026.",
        )
    } else {
        (
            "Flow now — biggest blockages",
            "Plan the week a week ahead, then analyse the drops. Booked → Attended → Charged → Condition discharged. As of 13 Nov 2026.",
        )
    };
    format!(
        r###"<section class="panel" id="flow">
  <h2>{title}</h2>
  <p class="lede">{lede}</p>
  <div class="flow">{flow}</div>
</section>"###,
        title = title,
        lede = lede,
        flow = flow,
    )
}

fn render_kpis(r: &Report) -> String {
    let kpis: String = r
        .pathway
        .kpi_cards
        .iter()
        .map(|k| {
            format!(
                r###"<article class="kpi {rag}"><p class="fn">{fn}</p><h3>{name}</h3><p class="big">{actual}</p><p class="tgt">Target {target} · {news}</p></article>"###,
                rag = rag_class(k.rag),
                fn = esc(&k.function),
                name = esc(&k.name),
                actual = esc(&k.actual),
                target = esc(&k.target),
                news = k.news,
            )
        })
        .collect();
    format!(
        r###"<section class="panel" id="practice-kpis">
  <h2>Practice KPIs · Business Functions</h2>
  <p class="lede">Targets from the decisions dashboard. Red, amber or green against the target. A snapshot of what is happening now.</p>
  <div class="kpis">{kpis}</div>
</section>"###,
        kpis = kpis,
    )
}

fn render_headlines_block(
    h: &QualityHeadlines,
    person: &str,
    practice: &str,
    view: View,
    q: &Q,
) -> String {
    let head = |label: &str, value: String, detail: String, key: &str| {
        let href = qs("/strategic", person, practice, view, &format!("check={}", key));
        let on = if q.check.as_deref() == Some(key) { " on" } else { "" };
        format!(
            r###"<a class="headline{on}" href="{href}"><span class="hl-l">{label}</span><span class="hl-v">{value}</span><span class="hl-d">{detail}</span></a>"###,
            on = on,
            href = href,
            label = esc(label),
            value = esc(&value),
            detail = esc(&detail),
        )
    };
    format!(
        r###"<section class="headlines" aria-label="Headline quality measures">{h1}{h2}{h3}{h4}</section>"###,
        h1 = head(
            "Diagnosis accuracy",
            pct(h.diagnosis_accuracy),
            format!("{} right · {} not right · {} unknown", h.diagnosis_yes, h.diagnosis_no, h.diagnosis_unknown),
            "diagnosis",
        ),
        h2 = head(
            "Protocol fit",
            pct(h.protocol_fit),
            format!("{} right · {} not right · {} unknown", h.protocol_yes, h.protocol_no, h.protocol_unknown),
            "protocol",
        ),
        h3 = head(
            "Adherence",
            pct(h.adherence),
            "Average share of protocol steps followed".into(),
            "adherence",
        ),
        h4 = head(
            "Outcome alignment",
            pct(h.outcome_alignment),
            format!("{} kept · {} broken · {} in progress", h.outcome_kept, h.outcome_broken, h.outcome_in_progress),
            "outcome",
        ),
    )
}

fn render_check_drill(r: &Report, q: &Q, person_id: &str, practice_id: &str, view: View) -> String {
    let Some(key) = q.check.as_deref() else {
        return String::new();
    };
    let qn = match key {
        "diagnosis" => "Was diagnosis right?",
        "protocol" => "Was the plan/protocol right?",
        "adherence" => "Was protocol followed correctly?",
        "outcome" => "Were outcomes aligned with expectations?",
        _ => "Review",
    };
    let scale = view.scale();
    let rows: String = r
        .pathway
        .cases
        .iter()
        .filter(|c| c.scale == scale)
        .map(|c| {
            let (verdict, ev, cls) = match key {
                "diagnosis" => (
                    c.review.diagnosis_right.verdict.as_str().to_string(),
                    c.review.diagnosis_right.evidence.clone(),
                    verdict_class(c.review.diagnosis_right.verdict).to_string(),
                ),
                "protocol" => (
                    c.review.protocol_right.verdict.as_str().to_string(),
                    c.review.protocol_right.evidence.clone(),
                    verdict_class(c.review.protocol_right.verdict).to_string(),
                ),
                "adherence" => (
                    format!(
                        "{} · {:.0}%",
                        c.review.protocol_followed.verdict.as_str(),
                        c.review.protocol_followed.pct * 100.0
                    ),
                    c.review.protocol_followed.deviations.join("; "),
                    verdict_class(c.review.protocol_followed.verdict).to_string(),
                ),
                _ => (
                    c.review.outcome_aligned.verdict.as_str().to_string(),
                    c.review.outcome_aligned.evidence.clone(),
                    verdict_class(c.review.outcome_aligned.verdict).to_string(),
                ),
            };
            let href = if c.scale == Scale::Person {
                qs("/strategic", &c.id, practice_id, view, &format!("check={}", key))
            } else {
                qs("/strategic", person_id, &c.id, view, &format!("check={}", key))
            };
            format!(
                r###"<tr><td><a href="{href}">{title}</a></td><td><span class="badge {cls}">{verdict}</span></td><td>{ev}</td></tr>"###,
                href = href,
                title = esc(&c.title),
                cls = cls,
                verdict = esc(&verdict),
                ev = esc(&ev),
            )
        })
        .collect();
    format!(
        r###"<section class="panel drill" id="check-drill"><h2>Drill-down · {qn}</h2>
        <p class="lede">Every case in this perspective, on the same checks. Click a row to open its goal.</p>
        <table class="ev"><thead><tr><th>Case</th><th>Verdict</th><th>Evidence</th></tr></thead><tbody>{rows}</tbody></table>
        </section>"###,
        qn = esc(qn),
        rows = rows,
    )
}

fn render_plan_table(
    cases: &[&LoopCase],
    person: &str,
    practice: &str,
    view: View,
    selected_id: &str,
) -> String {
    let rows: String = cases
        .iter()
        .map(|c| {
            let href = if c.scale == Scale::Person {
                qs("/tactical", &c.id, practice, view, "")
            } else {
                qs("/tactical", person, &c.id, view, "")
            };
            let on = if c.id == selected_id { " style=\"background:#eef3f8\"" } else { "" };
            let a = &c.review.protocol_followed;
            let loss = if c.scale == Scale::Practice && c.loss_valued {
                fmt_nzd(c.loss_cents)
            } else {
                String::new()
            };
            let rank = c
                .friction_rank
                .map(|r| r.to_string())
                .unwrap_or_default();
            let lead = if view == View::Business {
                format!("<td>{}</td><td>{}</td>", esc(&rank), esc(&loss))
            } else {
                String::new()
            };
            format!(
                r###"<tr{on}>{lead}<td><a href="{href}">{title}</a></td><td>{protocol}</td><td>{owner}</td><td>{miles}</td><td><span class="badge {cls}">{v} · {pct:.0}%</span></td></tr>"###,
                on = on,
                lead = lead,
                href = href,
                title = esc(&c.title),
                protocol = esc(&c.plan.protocol_name),
                owner = esc(&c.plan.owner),
                miles = esc(&milestone_tally(c)),
                cls = verdict_class(a.verdict),
                v = a.verdict.as_str(),
                pct = a.pct * 100.0,
            )
        })
        .collect();
    let lead_h = if view == View::Business {
        "<th>#</th><th>Derived loss</th>"
    } else {
        ""
    };
    format!(
        r###"<section class="panel" id="plans">
  <h2>{title}</h2>
  <p class="lede">{lede}</p>
  <table class="ev"><thead><tr>{lead_h}<th>Case</th><th>Protocol</th><th>Owner</th><th>Milestones</th><th>Followed?</th></tr></thead><tbody>{rows}</tbody></table>
</section>"###,
        title = if view == View::Business {
            "Plans against friction, ranked by loss"
        } else {
            "Treatment plans and whether they are being followed"
        },
        lede = "Protocol, owner, milestone progress, and the adherence check. Click a row to open the full plan.",
        lead_h = lead_h,
        rows = rows,
    )
}

fn render_goal_table(
    cases: &[&LoopCase],
    person: &str,
    practice: &str,
    view: View,
    selected_id: &str,
) -> String {
    let rows: String = cases
        .iter()
        .map(|c| {
            let href = if c.scale == Scale::Person {
                qs("/strategic", &c.id, practice, view, "")
            } else {
                qs("/strategic", person, &c.id, view, "")
            };
            let on = if c.id == selected_id { " style=\"background:#eef3f8\"" } else { "" };
            format!(
                r###"<tr{on}><td><a href="{href}">{title}</a></td><td>{expected}</td><td>{actual}</td><td><span class="badge {cls}">{result}</span></td></tr>"###,
                on = on,
                href = href,
                title = esc(&c.title),
                expected = esc(&c.goal.expected),
                actual = esc(&c.goal.actual),
                cls = result_class(c.goal.result),
                result = c.goal.result.as_str(),
            )
        })
        .collect();
    format!(
        r###"<section class="panel" id="outcomes">
  <h2>Outcomes vs expectations</h2>
  <p class="lede">Each goal was committed in advance. Kept or broken is against that commitment, not a story written after the fact.</p>
  <table class="ev"><thead><tr><th>Case</th><th>Expected (set in advance)</th><th>Actual</th><th>Result</th></tr></thead><tbody>{rows}</tbody></table>
</section>"###,
        rows = rows,
    )
}

fn cases_in_view<'a>(r: &'a Report, view: View) -> Vec<&'a LoopCase> {
    let mut v: Vec<_> = r
        .pathway
        .cases
        .iter()
        .filter(|c| c.scale == view.scale())
        .collect();
    if view == View::Business {
        v.sort_by_key(|c| c.friction_rank.unwrap_or(999));
    }
    v
}

fn selected_case<'a>(r: &'a Report, q: &Q, view: View) -> Option<&'a LoopCase> {
    let (_v, person, practice, _, _) = selected(r, q);
    match view {
        View::Client => person,
        View::Business => practice,
    }
}

fn render_operational(r: &Report, q: &Q) -> String {
    let (view, _person, _practice, person_id, practice_id) = selected(r, q);
    let case = selected_case(r, q, view);
    let lane = case
        .map(|c| {
            render_lane(
                c,
                person_id,
                practice_id,
                &r.pathway.cases,
                "/operational",
                view,
                Stages { pain: true, diagnosis: false, plan: false, goal: false },
            )
        })
        .unwrap_or_default();
    let others = if view == View::Business {
        let rows: String = r
            .pathway
            .frictions
            .iter()
            .map(|f| {
                let c = r.pathway.cases.iter().find(|c| c.id == f.case_id);
                let href = qs("/operational", person_id, &f.case_id, view, "");
                let on = if f.case_id == practice_id { " on" } else { "" };
                let top = if f.rank == 1 { " top" } else { "" };
                let amt = if f.loss_valued {
                    fmt_nzd(f.loss_cents)
                } else {
                    "Not valued".into()
                };
                let stmt = c.map(|c| c.pain.statement.as_str()).unwrap_or("");
                format!(
                    r###"<a class="pain-row{top}{on}" href="{href}"><span class="fr-rank">{rank}</span><div><strong>{title}</strong><small>{stmt}</small></div><span class="amt">{amt}</span></a>"###,
                    top = top,
                    on = on,
                    href = href,
                    rank = f.rank,
                    title = esc(&f.title),
                    stmt = esc(stmt),
                    amt = esc(&amt),
                )
            })
            .collect();
        format!(
            r###"<section class="panel" id="friction-pains">
  <h2>Every friction, ranked by derived loss</h2>
  <p class="lede">The top row is the priority. Open a row for its pain and the action it asks for.</p>
  <div class="pain-list">{rows}</div>
</section>"###,
            rows = rows,
        )
    } else {
        let rows: String = cases_in_view(r, view)
            .iter()
            .map(|c| {
                let href = qs("/operational", &c.id, practice_id, view, "");
                let on = if person_id == c.id { " on" } else { "" };
                let top = if c.featured { " top" } else { "" };
                format!(
                    r###"<a class="pain-row{top}{on}" href="{href}"><span class="fr-rank"> </span><div><strong>{title}</strong><small>{stmt}</small></div><span class="amt">{who}</span></a>"###,
                    top = top,
                    on = on,
                    href = href,
                    title = esc(&c.title),
                    stmt = esc(&c.pain.statement),
                    who = esc(&c.subject_name),
                )
            })
            .collect();
        format!(
            r###"<section class="panel" id="client-pains">
  <h2>Every client case in pain</h2>
  <p class="lede">The treatment journey, case by case. Open a row for the measures and the action it asks for.</p>
  <div class="pain-list">{rows}</div>
</section>"###,
            rows = rows,
        )
    };
    let flag_ids: &[&str] = if view == View::Client {
        &[
            "appts_not_completed",
            "not_discharged",
            "not_seen",
            "without_conditions",
            "incomplete_exams",
        ]
    } else {
        &[]
    };
    let body = format!(
        "{lane}{others}{flags}{flow}",
        lane = lane,
        others = others,
        flags = render_flags(r, q, person_id, practice_id, view, flag_ids),
        flow = render_flow(r, view),
    );
    let (title, sub) = if view == View::Client {
        (
            "Operational · Client journey · Harbour Physio (EXAMPLE)",
            "Pain — what needs action now on the treatment journey. As of 13 Nov 2026.",
        )
    } else {
        (
            "Operational · Business friction · Harbour Physio (EXAMPLE)",
            "Pain — what needs action now, where margin is leaking. Red flags and the appointment flow. As of 13 Nov 2026.",
        )
    };
    shell(title, sub, Page::Operational, person_id, practice_id, view, &body)
}

fn render_analytical(r: &Report, q: &Q) -> String {
    let (view, _person, _practice, person_id, practice_id) = selected(r, q);
    let case = selected_case(r, q, view);
    let lane = case
        .map(|c| {
            render_lane(
                c,
                person_id,
                practice_id,
                &r.pathway.cases,
                "/analytical",
                view,
                Stages { pain: false, diagnosis: true, plan: false, goal: false },
            )
        })
        .unwrap_or_default();
    let lead = if view == View::Business {
        render_friction_ranking(&r.pathway.frictions, person_id, practice_id, view)
    } else {
        let rows: String = cases_in_view(r, view)
            .iter()
            .map(|c| {
                let href = qs("/analytical", &c.id, practice_id, view, "");
                let on = if c.id == person_id { " on" } else { "" };
                format!(
                    r###"<a class="pain-row{on}" href="{href}"><span class="fr-rank"> </span><div><strong>{title}</strong><small>{stmt}</small></div><span class="badge {cls}">Dx {v}</span></a>"###,
                    on = on,
                    href = href,
                    title = esc(&c.title),
                    stmt = esc(&first_sentence(&c.diagnosis.statement)),
                    cls = verdict_class(c.review.diagnosis_right.verdict),
                    v = c.review.diagnosis_right.verdict.as_str(),
                )
            })
            .collect();
        format!(
            r###"<section class="panel" id="client-dx">
  <h2>Diagnosis of each client case</h2>
  <p class="lede">Was the diagnosis right? Open a row for the evidence.</p>
  <div class="pain-list">{rows}</div>
</section>"###,
            rows = rows,
        )
    };
    let reports = if view == View::Business {
        let customers: String = r
            .analysis
            .top_customers
            .iter()
            .take(10)
            .map(|c| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(&c.name),
                    fmt_nzd(c.service_revenue_cents),
                    fmt_nzd(c.product_revenue_cents),
                    c.appointment_count
                )
            })
            .collect();
        let channels: String = r
            .analysis
            .profit_by_channel
            .iter()
            .map(|c| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(&c.channel),
                    fmt_nzd(c.revenue_cents),
                    fmt_nzd(c.labour_cost_cents),
                    fmt_nzd(c.contribution_cents)
                )
            })
            .collect();
        format!(
            r###"<section class="panel" id="reports">
  <h2>Supporting evidence</h2>
  <div class="two">
    <div>
      <h3>Top customers by service revenue</h3>
      <table class="ev"><thead><tr><th>Client</th><th>Service</th><th>Product</th><th>Appts</th></tr></thead><tbody>{customers}</tbody></table>
    </div>
    <div>
      <h3>Profit by service channel</h3>
      <table class="ev"><thead><tr><th>Channel</th><th>Revenue</th><th>Labour</th><th>Contribution</th></tr></thead><tbody>{channels}</tbody></table>
    </div>
  </div>
</section>"###,
            customers = customers,
            channels = channels,
        )
    } else {
        String::new()
    };
    let body = format!("{lead}{lane}{reports}", lead = lead, lane = lane, reports = reports);
    let (title, sub) = if view == View::Client {
        (
            "Analytical · Client journey · Harbour Physio (EXAMPLE)",
            "Diagnosis — why the pain is happening, case by case, with evidence and the diagnosis-right check. As of 13 Nov 2026.",
        )
    } else {
        (
            "Analytical · Business friction · Harbour Physio (EXAMPLE)",
            "Diagnosis — drill-down of friction causes, ranked by derived loss. As of 13 Nov 2026.",
        )
    };
    shell(title, sub, Page::Analytical, person_id, practice_id, view, &body)
}

fn render_tactical(r: &Report, q: &Q) -> String {
    let (view, _person, _practice, person_id, practice_id) = selected(r, q);
    let case = selected_case(r, q, view);
    let selected_id = case.map(|c| c.id.as_str()).unwrap_or("");
    let cases = cases_in_view(r, view);
    let table = render_plan_table(&cases, person_id, practice_id, view, selected_id);
    let lane = case
        .map(|c| {
            render_lane(
                c,
                person_id,
                practice_id,
                &r.pathway.cases,
                "/tactical",
                view,
                Stages { pain: false, diagnosis: false, plan: true, goal: false },
            )
        })
        .unwrap_or_default();
    let body = format!("{table}{lane}", table = table, lane = lane);
    let (title, sub) = if view == View::Client {
        (
            "Tactical · Client journey · Harbour Physio (EXAMPLE)",
            "Plans, milestones, owners, and whether the protocol is being followed — per client case. As of 13 Nov 2026.",
        )
    } else {
        (
            "Tactical · Business friction · Harbour Physio (EXAMPLE)",
            "Plans against each friction, with owners, milestones, and the followed? check, ranked by derived loss. As of 13 Nov 2026.",
        )
    };
    shell(title, sub, Page::Tactical, person_id, practice_id, view, &body)
}

fn render_strategic(r: &Report, q: &Q) -> String {
    let (view, _person, _practice, person_id, practice_id) = selected(r, q);
    let case = selected_case(r, q, view);
    let selected_id = case.map(|c| c.id.as_str()).unwrap_or("");
    let cases = cases_in_view(r, view);
    let h = headlines_for(&r.pathway.cases, view.scale());
    let headlines = render_headlines_block(&h, person_id, practice_id, view, q);
    let drill = render_check_drill(r, q, person_id, practice_id, view);
    let goals = render_goal_table(&cases, person_id, practice_id, view, selected_id);
    let kpis = if view == View::Business {
        render_kpis(r)
    } else {
        String::new()
    };
    let lane = case
        .map(|c| {
            render_lane(
                c,
                person_id,
                practice_id,
                &r.pathway.cases,
                "/strategic",
                view,
                Stages { pain: false, diagnosis: false, plan: false, goal: true },
            )
        })
        .unwrap_or_default();
    let body = format!(
        "{headlines}{drill}{kpis}{goals}{lane}",
        headlines = headlines,
        drill = drill,
        kpis = kpis,
        goals = goals,
        lane = lane,
    );
    let (title, sub) = if view == View::Client {
        (
            "Strategic · Client journey · Harbour Physio (EXAMPLE)",
            "Outcomes against the goals set in advance, and the four review-check rates at person scale. As of 13 Nov 2026.",
        )
    } else {
        (
            "Strategic · Business friction · Harbour Physio (EXAMPLE)",
            "KPIs against targets, recovered-margin goals against what was committed in advance, and the four review-check rates at practice scale. As of 13 Nov 2026.",
        )
    };
    shell(title, sub, Page::Strategic, person_id, practice_id, view, &body)
}

fn render_about(r: &Report) -> String {
    let dims = format!(
        "<tr><td>dim_client</td><td>{}</td><td>Contacts</td></tr>\
         <tr><td>dim_practitioner</td><td>{}</td><td>Providers</td></tr>\
         <tr><td>dim_service</td><td>{}</td><td>Services and classes</td></tr>\
         <tr><td>dim_condition</td><td>{}</td><td>Conditions and contracts</td></tr>\
         <tr><td>fact_appointment</td><td>{}</td><td>Service and class appointments</td></tr>\
         <tr><td>fact_charge</td><td>{}</td><td>Charges</td></tr>\
         <tr><td>fact_invoice</td><td>{}</td><td>Accounting</td></tr>",
        r.star.dim_client.len(),
        r.star.dim_practitioner.len(),
        r.star.dim_service.len(),
        r.star.dim_condition.len(),
        r.star.fact_appointment.len(),
        r.star.fact_charge.len(),
        r.star.fact_invoice.len(),
    );
    let body = format!(
        r###"<section class="panel">
<p>The front is a decisions dashboard, not a data catalogue. This page is the only place the pipeline is explained.</p>
<p>The landing page shows one key insight from each of four types — operational (pain, what needs action now), analytical (diagnosis, why), tactical (plan, is the fix on track), and strategic (goal, outcome vs what was set in advance). Each insight opens its full dashboard. Each of those four dashboards has two perspectives, switched with <code>?view=client</code> or <code>?view=business</code>: a client treatment-journey view (pain, diagnosis, protocol, adherence, outcome per person, ACL-style) and a business view (the same loop applied to friction where margin leaks, ranked by derived loss).</p>
<p>Extracts land as they are. They are normalised, mapped to a Better Practice star schema (contacts, practitioners, services, conditions, appointments, charges, invoices), and a work-chart ranks the flow from booked to discharged. The same four checks apply at both scales: was diagnosis right, was the protocol right, was it followed, did the outcome match what was set in advance.</p>
<p>The bundled practice is Harbour Physio (EXAMPLE), a fictional allied-health clinic. Every person is labelled EXAMPLE. The dollar figures are upper bounds on synthetic data, not a commercial result, and are not added together (some losses overlap).</p>
<p>SQL models of the same pipeline, written to run on DuckDB locally and to be portable to Snowflake, live in the <code>models/</code> folder of this crate. Run the engine with <code>cargo run --bin web</code> or <code>cargo run --bin mw</code>.</p>
<h2>Star schema on this run</h2>
<table class="ev"><thead><tr><th>Table</th><th>Rows</th><th>Entity</th></tr></thead><tbody>{dims}</tbody></table>
<h2>Load other extracts</h2>
<p>Upload the same set of raw CSV names the example uses. Review-loop files (<code>loop_cases.csv</code> and friends) can travel with them. This is still a local tool.</p>
<form action="/upload" method="post" enctype="multipart/form-data">
  <input type="file" name="files" multiple accept=".csv"/>
  <button type="submit">Analyse upload</button>
</form>
<form action="/reset" method="post"><button type="submit">Reload example data</button></form>
</section>"###,
        dims = dims,
    );
    shell(
        "About · Harbour Physio (EXAMPLE)",
        "How the extracts become decisions. The dashboards themselves do not explain the data source.",
        Page::About,
        "",
        "",
        View::Business,
        &body,
    )
}

// ---- Place × service roll-ups -------------------------------------------------------

use margin_workchart::rollup::{cube, FlagReason, PlaceLevel, ServiceLevel, Slice};

fn rollup_href(place: PlaceLevel, service: ServiceLevel, slice: &Slice) -> String {
    let mut s = format!("/rollups?place={}&service={}", place.as_str(), service.as_str());
    if let Some((l, v)) = &slice.place {
        s.push_str(&format!("&pf={}", urlenc(&format!("{}:{}", l.as_str(), v))));
    }
    if let Some((l, v)) = &slice.service {
        s.push_str(&format!("&sf={}", urlenc(&format!("{}:{}", l.as_str(), v))));
    }
    s
}

fn render_rollups(r: &Report, q: &Q) -> String {
    let place = q.place.as_deref().and_then(PlaceLevel::parse).unwrap_or(PlaceLevel::Country);
    let service = q.service.as_deref().and_then(ServiceLevel::parse).unwrap_or(ServiceLevel::Domain);
    let slice = Slice {
        place: q.pf.as_deref().and_then(|x| {
            let (l, v) = x.split_once(':')?;
            Some((PlaceLevel::parse(l)?, v.to_string()))
        }),
        service: q.sf.as_deref().and_then(|x| {
            let (l, v) = x.split_once(':')?;
            Some((ServiceLevel::parse(l)?, v.to_string()))
        }),
    };
    let c = cube(&r.star, place, service, &slice);

    let level_links = |is_place: bool| -> String {
        if is_place {
            PlaceLevel::ALL
                .iter()
                .map(|l| {
                    let on = if *l == place { " on" } else { "" };
                    format!(r#"<a class="pv{on}" href="{h}">{t}</a>"#, h = esc(&rollup_href(*l, service, &slice)), t = l.as_str())
                })
                .collect()
        } else {
            ServiceLevel::ALL
                .iter()
                .map(|l| {
                    let on = if *l == service { " on" } else { "" };
                    format!(r#"<a class="pv{on}" href="{h}">{t}</a>"#, h = esc(&rollup_href(place, *l, &slice)), t = l.as_str())
                })
                .collect()
        }
    };

    let mut crumbs = Vec::new();
    if let Some((l, v)) = &slice.place {
        crumbs.push(format!("{} = {}", l.as_str(), esc(v)));
    }
    if let Some((l, v)) = &slice.service {
        crumbs.push(format!("{} = {}", l.as_str(), esc(v)));
    }
    let crumb = if crumbs.is_empty() {
        "Whole practice".to_string()
    } else {
        format!(
            r#"Slice: {} · <a href="{}">clear</a>"#,
            crumbs.join(" and "),
            esc(&rollup_href(place, service, &Slice::default()))
        )
    };

    let row_html = |x: &margin_workchart::rollup::CubeRow, total: bool| -> String {
        let place_cell = if total {
            "<strong>Total</strong>".to_string()
        } else if let Some(down) = place.below() {
            let s2 = Slice { place: Some((place, x.place.clone())), service: slice.service.clone() };
            format!(r#"<a href="{}">{}</a>"#, esc(&rollup_href(down, service, &s2)), esc(&x.place))
        } else {
            esc(&x.place)
        };
        let svc_cell = if total {
            String::new()
        } else if let Some(down) = service.below() {
            let sl = if service == ServiceLevel::All { slice.service.clone() } else { Some((service, x.service.clone())) };
            let s2 = Slice { place: slice.place.clone(), service: sl };
            format!(r#"<a href="{}">{}</a>"#, esc(&rollup_href(place, down, &s2)), esc(&x.service))
        } else {
            esc(&x.service)
        };
        let flag = if x.capability_flags > 0 { format!(r#"<span class="bad">{}</span>"#, x.capability_flags) } else { "0".into() };
        format!(
            "<tr><td>{place_cell}</td><td>{svc_cell}</td><td class=num>{rev}</td><td class=num>{lab}</td><td class=num>{con}</td><td class=num>{bk}</td><td class=num>{cp}</td><td class=num>{un} ({unf})</td><td class=num>{dna}</td><td class=num>{flag}</td></tr>",
            rev = fmt_nzd(x.revenue_cents),
            lab = fmt_nzd(x.labour_cost_cents),
            con = fmt_nzd(x.contribution_cents),
            bk = x.booked,
            cp = x.completed,
            un = x.uncharged_completed,
            unf = fmt_nzd(x.uncharged_fee_cents),
            dna = x.dna,
        )
    };
    let rows: String = c.rows.iter().map(|x| row_html(x, false)).collect::<String>() + &row_html(&c.total, true);

    let cap = &r.capability;
    let matrix = if !cap.recorded {
        "<p>No practitioner_skills.csv supplied, so capability is not checked.</p>".to_string()
    } else {
        let head: String = cap.services.iter().map(|s| format!("<th>{}</th>", esc(s))).collect();
        let body: String = cap
            .practitioners
            .iter()
            .zip(&cap.levels)
            .map(|(p, lv)| {
                let cells: String = lv
                    .iter()
                    .map(|l| match l {
                        Some(v) if *v >= cap.capable_level => format!("<td class=num>{v}</td>"),
                        Some(v) => format!(r#"<td class="num bad">{v}</td>"#),
                        None => "<td class=num>·</td>".into(),
                    })
                    .collect();
                format!("<tr><td>{}</td>{cells}</tr>", esc(p))
            })
            .collect();
        let flags: String = cap
            .flags
            .iter()
            .map(|f| {
                let why = match f.reason {
                    FlagReason::BelowLevel => format!("recorded at level {}, below {}", f.level.unwrap_or(0), cap.capable_level),
                    FlagReason::NotRecorded => "no skill recorded for this service".into(),
                };
                format!(
                    "<li>{} · {} delivered {} at {} ({}): {}</li>",
                    esc(&f.appt_id), esc(&f.practitioner_key), esc(&f.service_key), esc(&f.site_key), esc(&f.status), why
                )
            })
            .collect();
        format!(
            r#"<div class="tbl"><table class="ev"><thead><tr><th>Practitioner</th>{head}</tr></thead><tbody>{body}</tbody></table></div>
<p>Levels use the META - SKILLS 0–6 scale; {lvl} or above counts as able to deliver. A dot means not recorded.</p>
<h3>Bookings outside capability ({n})</h3><ul>{flags}</ul>"#,
            lvl = cap.capable_level,
            n = cap.flags.len(),
        )
    };

    let body = format!(
        r###"<section class="panel">
<h2>Revenue by place and service</h2>
<p>Place rolls up practitioner → site → town → region → country. Service rolls up service → modality → domain. Click a row to drill one level down; every view adds back to the practice total.</p>
<div class="pview" aria-label="Place level">Place: {pl}</div>
<div class="pview" aria-label="Service level">Service: {sl}</div>
<p>{crumb}</p>
<div class="tbl"><table class="ev">
<thead><tr><th>{pn}</th><th>{sn}</th><th>Revenue</th><th>Labour</th><th>Contribution</th><th>Booked</th><th>Completed</th><th>Uncharged (fee)</th><th>DNA</th><th>Capability flags</th></tr></thead>
<tbody>{rows}</tbody></table></div>
<p class="note">Example amounts are all NZD, including the Australian site. Real multi-country data needs each charge converted at its date before roll-up.</p>
</section>
<section class="panel">
<h2>Who can deliver what</h2>
{matrix}
</section>"###,
        pl = level_links(true),
        sl = level_links(false),
        pn = place.as_str(),
        sn = service.as_str(),
    );
    shell(
        "Place × service · Better Practice",
        "Revenue, labour and leaks rolled up by place and by service, with provider capability",
        Page::Rollups,
        "",
        "",
        View::Business,
        &body,
    )
}
