//! margin-workchart: as-is ingest → Better Practice OLAP star → decisions dashboard.
//! The dashboard is one generic Pain → Diagnosis → Plan/protocol → Goal loop,
//! applied at two scales: a person and a practice.

pub mod analyze;
pub mod error;
pub mod ingest;
pub mod parse;
pub mod pathway;
pub mod rollup;
pub mod star;

use crate::analyze::Analysis;
use crate::error::Result;
use crate::pathway::Pathway;
use crate::rollup::Capability;
use crate::star::Star;
use chrono::NaiveDate;
use serde::Serialize;
use std::path::Path;

/// Default "today" for outstanding-debt calculation, matching the 13 Nov 2026 run.
pub const DEFAULT_AS_OF: &str = "2026-11-13";

#[derive(Debug, Serialize)]
pub struct Report {
    pub analysis: Analysis,
    pub star: Star,
    pub pathway: Pathway,
    /// Who delivered what against what they are able to deliver.
    pub capability: Capability,
}

pub fn as_of_default() -> NaiveDate {
    NaiveDate::parse_from_str(DEFAULT_AS_OF, "%Y-%m-%d").expect("valid DEFAULT_AS_OF")
}

pub fn run_example(root: &Path) -> Result<Report> {
    run_dirs(
        &root.join("data/example/raw"),
        &root.join("data/example/ref/service_fees.csv"),
        as_of_default(),
    )
}

pub fn run_dirs(raw_dir: &Path, fees_path: &Path, as_of: NaiveDate) -> Result<Report> {
    let raw = ingest::load_dir(raw_dir)?;
    let fees = ingest::load_fees(fees_path)?;
    let mut star = star::build(&raw, &fees, as_of);
    let ref_dir = fees_path.parent().unwrap_or(raw_dir);
    star::apply_taxonomies(
        &mut star,
        ingest::load_optional(&ref_dir.join("sites.csv"), "sites")?.as_ref(),
        ingest::load_optional(&ref_dir.join("service_taxonomy.csv"), "service_taxonomy")?.as_ref(),
        ingest::load_optional(&raw_dir.join("practitioner_skills.csv"), "practitioner_skills")?.as_ref(),
    );
    let capability = rollup::capability(&star);
    let analysis = analyze::analyse(&star, as_of);
    let loop_dir = if raw_dir.join("loop_cases.csv").exists() {
        raw_dir.to_path_buf()
    } else {
        // Uploaded clinic extracts: keep the EXAMPLE review loop, attach live evidence
        // only where the star still matches. Fall back to the bundled example dir.
        fees_path
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.join("raw"))
            .unwrap_or_else(|| raw_dir.to_path_buf())
    };
    let pathway = pathway::build(&loop_dir, &star, &analysis, as_of);
    Ok(Report {
        analysis,
        star,
        pathway,
        capability,
    })
}

pub fn project_root() -> std::path::PathBuf {
    if Path::new("data/example/raw/appointments_export.csv").exists() {
        Path::new(".").to_path_buf()
    } else if let Ok(dir) = std::env::var("CARGO_MANIFEST_DIR") {
        Path::new(&dir).to_path_buf()
    } else {
        Path::new(".").to_path_buf()
    }
}
