use margin_workchart::{analyze, project_root, run_example};
use std::fs;

fn main() {
    let root = project_root();
    let report = run_example(&root).expect("pipeline");
    let md = analyze::priority_markdown(&report.analysis);
    print!("{md}");
    let out = root.join("outputs");
    fs::create_dir_all(&out).ok();
    fs::write(out.join("priority.md"), &md).ok();
    let json = serde_json::to_string_pretty(&report.analysis).unwrap();
    fs::write(out.join("priority.json"), json + "\n").ok();
    eprintln!(
        "Top lever: {} ({})",
        report.analysis.priority.id,
        margin_workchart::parse::fmt_nzd(report.analysis.priority.recoverable_cents)
    );
}
