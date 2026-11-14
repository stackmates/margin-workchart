//! One generic Pain → Diagnosis → Plan/protocol → Goal loop.
//! The same schema and the same four review checks apply to a person
//! (a synthetic ACL rehab) and to a practice (a revenue leak).
//!
//! Checks, in Wik's words:
//!   Was diagnosis right?
//!   What treatment plan/protocol right?
//!   Was protocol followed correctly?
//!   Were outcomes aligned with expectations?

use crate::analyze::Analysis;
use crate::ingest::read_csv_as_text;
use crate::parse::{fmt_nzd, messy_date};
use crate::star::Star;
use chrono::NaiveDate;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scale {
    Person,
    Practice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Yes,
    No,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeResult {
    Kept,
    Broken,
    InProgress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Rag {
    Red,
    Amber,
    Green,
}

#[derive(Debug, Clone, Serialize)]
pub struct Measure {
    pub name: String,
    pub value: String,
    pub unit: String,
    pub target: String,
    pub rag: Rag,
}

#[derive(Debug, Clone, Serialize)]
pub struct Milestone {
    pub step: String,
    pub due: Option<NaiveDate>,
    pub due_text: String,
    pub status: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvidenceRow {
    pub key: String,
    pub when: String,
    pub who: String,
    pub what: String,
    pub amount: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pain {
    pub statement: String,
    pub measures: Vec<Measure>,
    pub rag: Rag,
}

#[derive(Debug, Clone, Serialize)]
pub struct Diagnosis {
    pub statement: String,
    pub evidence_text: String,
    pub evidence_rows: Vec<EvidenceRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub protocol_name: String,
    pub owner: String,
    pub milestones: Vec<Milestone>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Goal {
    pub statement: String,
    pub metric: String,
    pub expected: String,
    pub actual: String,
    pub success_criteria: String,
    pub result: OutcomeResult,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub question: String,
    pub verdict: Verdict,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Adherence {
    pub question: String,
    pub verdict: Verdict,
    pub steps_followed: i64,
    pub steps_total: i64,
    pub pct: f64,
    pub deviations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Review {
    pub diagnosis_right: Check,
    pub protocol_right: Check,
    pub protocol_followed: Adherence,
    pub outcome_aligned: Check,
}

/// One case of the loop — a person or a practice, same shape.
#[derive(Debug, Clone, Serialize)]
pub struct LoopCase {
    pub id: String,
    pub scale: Scale,
    pub featured: bool,
    pub subject_key: String,
    pub subject_name: String,
    pub title: String,
    pub pain: Pain,
    pub diagnosis: Diagnosis,
    pub plan: Plan,
    pub goal: Goal,
    pub review: Review,
    /// Practice only: rank among friction points, 1 = largest derived loss.
    pub friction_rank: Option<i64>,
    /// Derived loss in cents. Zero when the friction is not valued in dollars.
    pub loss_cents: i64,
    pub loss_valued: bool,
    pub loss_kind: String,
    pub loss_note: String,
}

/// A practice friction point: where margin leaks, ranked by derived loss.
#[derive(Debug, Clone, Serialize)]
pub struct Friction {
    pub rank: i64,
    pub case_id: String,
    pub title: String,
    pub loss_cents: i64,
    pub loss_valued: bool,
    pub loss_kind: String,
    pub loss_note: String,
    pub evidence_n: i64,
    pub diagnosis_right: Verdict,
    pub protocol_right: Verdict,
    pub followed: Verdict,
    pub outcome_aligned: Verdict,
    pub outcome_result: OutcomeResult,
}

#[derive(Debug, Clone, Serialize)]
pub struct QualityHeadlines {
    pub diagnosis_accuracy: Option<f64>,
    pub diagnosis_yes: i64,
    pub diagnosis_no: i64,
    pub diagnosis_unknown: i64,
    pub protocol_fit: Option<f64>,
    pub protocol_yes: i64,
    pub protocol_no: i64,
    pub protocol_unknown: i64,
    pub adherence: Option<f64>,
    pub outcome_alignment: Option<f64>,
    pub outcome_kept: i64,
    pub outcome_broken: i64,
    pub outcome_in_progress: i64,
    pub cases_n: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KpiCard {
    pub id: String,
    pub function: String,
    pub name: String,
    pub actual: String,
    pub actual_number: f64,
    pub target: String,
    pub target_number: f64,
    pub unit: String,
    pub higher_is_better: bool,
    pub rag: Rag,
    pub news: &'static str,
    pub board_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RedFlag {
    pub id: String,
    pub name: String,
    pub count: i64,
    pub rows: Vec<EvidenceRow>,
    pub board_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Pathway {
    pub cases: Vec<LoopCase>,
    pub frictions: Vec<Friction>,
    pub headlines: QualityHeadlines,
    pub kpi_cards: Vec<KpiCard>,
    pub red_flags: Vec<RedFlag>,
}

impl Verdict {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "yes" | "y" | "true" => Verdict::Yes,
            "no" | "n" | "false" => Verdict::No,
            _ => Verdict::Unknown,
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Verdict::Yes => "Yes",
            Verdict::No => "No",
            Verdict::Unknown => "Unknown",
        }
    }
}

impl OutcomeResult {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "kept" | "met" => OutcomeResult::Kept,
            "in_progress" | "in progress" | "open" => OutcomeResult::InProgress,
            _ => OutcomeResult::Broken,
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            OutcomeResult::Kept => "Kept",
            OutcomeResult::Broken => "Broken",
            OutcomeResult::InProgress => "In progress",
        }
    }
}

impl Scale {
    pub fn parse(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("practice") {
            Scale::Practice
        } else {
            Scale::Person
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Scale::Person => "person",
            Scale::Practice => "practice",
        }
    }
    pub fn lane_title(&self) -> &'static str {
        match self {
            Scale::Person => "A person",
            Scale::Practice => "A practice · friction and loss",
        }
    }
}

fn rag_for(actual: f64, target: f64, higher_is_better: bool) -> Rag {
    if higher_is_better {
        if actual >= target {
            Rag::Green
        } else if actual >= target * 0.75 {
            Rag::Amber
        } else {
            Rag::Red
        }
    } else if actual <= target {
        Rag::Green
    } else if actual <= target * 1.25 {
        Rag::Amber
    } else {
        Rag::Red
    }
}

fn worst_rag(measures: &[Measure]) -> Rag {
    if measures.iter().any(|m| m.rag == Rag::Red) {
        Rag::Red
    } else if measures.iter().any(|m| m.rag == Rag::Amber) {
        Rag::Amber
    } else {
        Rag::Green
    }
}

fn parse_f(s: &str) -> Option<f64> {
    s.trim().replace(',', "").replace('%', "").parse().ok()
}

/// Load the generic loop from the EXAMPLE review extracts and attach live
/// practice evidence from the star / work-chart.
pub fn build(raw_dir: &Path, star: &Star, analysis: &Analysis, as_of: NaiveDate) -> Pathway {
    let cases_path = raw_dir.join("loop_cases.csv");
    let miles_path = raw_dir.join("loop_milestones.csv");
    let meas_path = raw_dir.join("loop_measures.csv");
    let mut cases = if cases_path.exists() {
        load_cases(&cases_path, &miles_path, &meas_path)
    } else {
        Vec::new()
    };
    attach_live_practice(&mut cases, star, analysis, as_of);
    let frictions = rank_frictions(&mut cases, star, analysis);
    let kpi_cards = kpi_cards(analysis);
    let red_flags = red_flags(star, analysis, as_of);
    let headlines = headlines(&cases);
    Pathway {
        cases,
        frictions,
        headlines,
        kpi_cards,
        red_flags,
    }
}

fn load_cases(cases_path: &Path, miles_path: &Path, meas_path: &Path) -> Vec<LoopCase> {
    let cases_t = match read_csv_as_text(cases_path, "loop_cases") {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let miles_t = read_csv_as_text(miles_path, "loop_milestones").ok();
    let meas_t = read_csv_as_text(meas_path, "loop_measures").ok();

    let mut milestones: std::collections::HashMap<String, Vec<Milestone>> =
        std::collections::HashMap::new();
    if let Some(t) = &miles_t {
        for r in 0..t.rows.len() {
            let id = t.get(r, "case_id");
            milestones.entry(id).or_default().push(Milestone {
                step: t.get(r, "step"),
                due: messy_date(&t.get(r, "due")),
                due_text: t.get(r, "due"),
                status: t.get(r, "status").to_ascii_lowercase(),
                notes: t.get(r, "notes"),
            });
        }
    }
    let mut measures: std::collections::HashMap<String, Vec<Measure>> =
        std::collections::HashMap::new();
    if let Some(t) = &meas_t {
        for r in 0..t.rows.len() {
            let id = t.get(r, "case_id");
            let higher = t.get(r, "better").to_ascii_lowercase() != "lower";
            let v = parse_f(&t.get(r, "value")).unwrap_or(0.0);
            let tgt = parse_f(&t.get(r, "target")).unwrap_or(0.0);
            measures.entry(id).or_default().push(Measure {
                name: t.get(r, "measure"),
                value: t.get(r, "value"),
                unit: t.get(r, "unit"),
                target: t.get(r, "target"),
                rag: rag_for(v, tgt, higher),
            });
        }
    }

    let mut out = Vec::new();
    for r in 0..cases_t.rows.len() {
        let id = cases_t.get(r, "case_id");
        if id.trim().is_empty() {
            continue;
        }
        let ms = measures.get(&id).cloned().unwrap_or_default();
        let pain_rag = worst_rag(&ms);
        let followed = cases_t
            .get(r, "steps_followed")
            .parse::<i64>()
            .unwrap_or(0);
        let total = cases_t
            .get(r, "steps_total")
            .parse::<i64>()
            .unwrap_or(0);
        let pct = if total > 0 {
            followed as f64 / total as f64
        } else {
            0.0
        };
        let deviations: Vec<String> = cases_t
            .get(r, "deviations")
            .split(';')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let follow_verdict = if total == 0 {
            Verdict::Unknown
        } else if pct >= 0.8 {
            Verdict::Yes
        } else {
            Verdict::No
        };
        let result = OutcomeResult::parse(&cases_t.get(r, "outcome_result"));
        let aligned = Verdict::parse(&cases_t.get(r, "outcome_aligned"));
        out.push(LoopCase {
            id: id.clone(),
            scale: Scale::parse(&cases_t.get(r, "scale")),
            featured: cases_t.get(r, "featured").eq_ignore_ascii_case("yes"),
            subject_key: cases_t.get(r, "subject_key"),
            subject_name: cases_t.get(r, "subject_name"),
            title: cases_t.get(r, "title"),
            pain: Pain {
                statement: cases_t.get(r, "pain_statement"),
                measures: ms,
                rag: pain_rag,
            },
            diagnosis: Diagnosis {
                statement: cases_t.get(r, "diagnosis_statement"),
                evidence_text: cases_t.get(r, "diagnosis_evidence"),
                evidence_rows: Vec::new(),
            },
            plan: Plan {
                protocol_name: cases_t.get(r, "protocol_name"),
                owner: cases_t.get(r, "owner"),
                milestones: milestones.get(&id).cloned().unwrap_or_default(),
            },
            goal: Goal {
                statement: cases_t.get(r, "goal_statement"),
                metric: cases_t.get(r, "goal_metric"),
                expected: cases_t.get(r, "expected"),
                actual: cases_t.get(r, "outcome_actual"),
                success_criteria: cases_t.get(r, "success_criteria"),
                result,
            },
            review: Review {
                diagnosis_right: Check {
                    question: "Was diagnosis right?".into(),
                    verdict: Verdict::parse(&cases_t.get(r, "diagnosis_right")),
                    evidence: cases_t.get(r, "diagnosis_right_evidence"),
                },
                protocol_right: Check {
                    question: "Was the plan/protocol right?".into(),
                    verdict: Verdict::parse(&cases_t.get(r, "protocol_right")),
                    evidence: cases_t.get(r, "protocol_right_evidence"),
                },
                protocol_followed: Adherence {
                    question: "Was protocol followed correctly?".into(),
                    verdict: follow_verdict,
                    steps_followed: followed,
                    steps_total: total,
                    pct,
                    deviations,
                },
                outcome_aligned: Check {
                    question: "Were outcomes aligned with expectations?".into(),
                    verdict: aligned,
                    evidence: cases_t.get(r, "outcome_evidence"),
                },
            },
            friction_rank: None,
            loss_cents: 0,
            loss_valued: false,
            loss_kind: String::new(),
            loss_note: String::new(),
        });
    }
    out
}

fn attach_live_practice(cases: &mut [LoopCase], star: &Star, a: &Analysis, as_of: NaiveDate) {
    for c in cases.iter_mut() {
        if c.scale != Scale::Practice {
            if c.id == "person-acl-owen" {
                // attach Owen's appointments as clinical evidence
                c.diagnosis.evidence_rows = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.client_key == c.subject_key)
                    .map(|ap| EvidenceRow {
                        key: ap.appt_id.clone(),
                        when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
                        who: ap.practitioner_key.clone(),
                        what: format!("{} · {} · {}", ap.service_key, ap.status, ap.notes),
                        amount: fmt_nzd(ap.expected_fee_cents),
                    })
                    .collect();
            }
            continue;
        }
        match c.id.as_str() {
            "practice-uncharged" => {
                let rows: Vec<_> = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.status == "completed" && !ap.charged)
                    .map(|ap| {
                        let name = star
                            .dim_client
                            .iter()
                            .find(|cl| cl.client_key == ap.client_key)
                            .map(|cl| cl.name.clone())
                            .unwrap_or_else(|| ap.client_key.clone());
                        EvidenceRow {
                            key: ap.appt_id.clone(),
                            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
                            who: name,
                            what: format!("{} · {}", ap.service_key, ap.practitioner_key),
                            amount: fmt_nzd(ap.expected_fee_cents),
                        }
                    })
                    .collect();
                let n = rows.len() as i64;
                let cents: i64 = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.status == "completed" && !ap.charged)
                    .map(|ap| ap.expected_fee_cents)
                    .sum();
                c.pain.measures = vec![
                    Measure {
                        name: "Uncharged completed".into(),
                        value: n.to_string(),
                        unit: "appts".into(),
                        target: "0".into(),
                        rag: if n == 0 { Rag::Green } else { Rag::Red },
                    },
                    Measure {
                        name: "Recoverable revenue".into(),
                        value: format!("{:.2}", cents as f64 / 100.0),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: if cents == 0 { Rag::Green } else { Rag::Red },
                    },
                ];
                c.pain.rag = Rag::Red;
                c.diagnosis.evidence_rows = rows;
                c.goal.actual = format!(
                    "{} uncharged completed appointments, recoverable {}.",
                    n,
                    fmt_nzd(cents)
                );
            }
            "practice-debt" => {
                let rows: Vec<_> = star
                    .fact_invoice
                    .iter()
                    .filter(|i| i.days_outstanding.unwrap_or(0) > 30)
                    .map(|i| {
                        let name = star
                            .dim_client
                            .iter()
                            .find(|cl| cl.client_key == i.client_key)
                            .map(|cl| cl.name.clone())
                            .unwrap_or_else(|| i.client_key.clone());
                        EvidenceRow {
                            key: i.invoice_id.clone(),
                            when: i.raised_on.map(|d| d.to_string()).unwrap_or_default(),
                            who: name,
                            what: format!("{} days outstanding as of {}", i.days_outstanding.unwrap_or(0), as_of),
                            amount: fmt_nzd(i.amount_cents),
                        }
                    })
                    .collect();
                c.diagnosis.evidence_rows = rows;
                c.pain.measures = vec![
                    Measure {
                        name: "Debt % of revenue".into(),
                        value: format!("{:.1}", a.kpis.debt_pct_of_revenue * 100.0),
                        unit: "%".into(),
                        target: "15".into(),
                        rag: rag_for(a.kpis.debt_pct_of_revenue * 100.0, 15.0, false),
                    },
                    Measure {
                        name: "Debt over 30 days".into(),
                        value: format!("{:.2}", a.kpis.debt_over_30_cents as f64 / 100.0),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: if a.kpis.debt_over_30_cents == 0 {
                            Rag::Green
                        } else {
                            Rag::Red
                        },
                    },
                ];
                c.pain.rag = worst_rag(&c.pain.measures);
            }
            "practice-why-new-clients" => {
                c.pain.measures = vec![Measure {
                    name: "New clients".into(),
                    value: a.kpis.new_clients.to_string(),
                    unit: "people".into(),
                    target: "45".into(),
                    rag: rag_for(a.kpis.new_clients as f64, 45.0, true),
                }];
                c.pain.rag = worst_rag(&c.pain.measures);
            }
            "practice-classes" => {
                if let Some(ch) = a
                    .profit_by_channel
                    .iter()
                    .find(|c| c.channel.eq_ignore_ascii_case("class"))
                {
                    let v = ch.contribution_cents as f64 / 100.0;
                    c.pain.measures = vec![Measure {
                        name: "Class contribution".into(),
                        value: format!("{:.2}", v),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: rag_for(v, 0.0, true),
                    }];
                    c.pain.rag = worst_rag(&c.pain.measures);
                    c.goal.actual = format!(
                        "Class contribution {} (revenue {}, labour {}).",
                        fmt_nzd(ch.contribution_cents),
                        fmt_nzd(ch.revenue_cents),
                        fmt_nzd(ch.labour_cost_cents)
                    );
                }
            }
            "practice-dna" => {
                let rows: Vec<_> = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.status == "dna" || ap.status == "cancelled")
                    .map(|ap| {
                        EvidenceRow {
                            key: ap.appt_id.clone(),
                            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
                            who: name_of(star, &ap.client_key),
                            what: format!("{} · {}", ap.raw_status, ap.service_key),
                            amount: fmt_nzd(ap.expected_fee_cents / 2),
                        }
                    })
                    .collect();
                let n = rows.len() as i64;
                let cents = dna_cancel_loss_cents(star);
                c.pain.measures = vec![
                    Measure {
                        name: "DNA and late cancels".into(),
                        value: n.to_string(),
                        unit: "appts".into(),
                        target: "0".into(),
                        rag: if n == 0 { Rag::Green } else { Rag::Red },
                    },
                    Measure {
                        name: "Upper-bound recoverable (half fee)".into(),
                        value: format!("{:.2}", cents as f64 / 100.0),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: if cents == 0 { Rag::Green } else { Rag::Red },
                    },
                ];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.diagnosis.evidence_rows = rows;
                c.goal.expected = format!(
                    "Recover {} — half the standard fee on DNA and late-cancel appointments, an upper bound (the slot may be refillable), not a forecast.",
                    fmt_nzd(cents)
                );
                c.goal.actual = format!("{} DNA and late-cancel appointments, upper-bound recoverable {}.", n, fmt_nzd(cents));
            }
            "practice-wages" => {
                let cents = wage_excess_cents(a.kpis.labour_cost_cents, a.kpis.revenue_cents);
                c.pain.measures = vec![
                    Measure {
                        name: "Wages % of revenue".into(),
                        value: format!("{:.1}", a.kpis.wages_pct_of_revenue * 100.0),
                        unit: "%".into(),
                        target: "45".into(),
                        rag: rag_for(a.kpis.wages_pct_of_revenue * 100.0, 45.0, false),
                    },
                    Measure {
                        name: "Labour above 45% of charged revenue".into(),
                        value: format!("{:.2}", cents as f64 / 100.0),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: if cents == 0 { Rag::Green } else { Rag::Red },
                    },
                ];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.goal.expected = format!(
                    "Bring wages % of charged revenue to at most 45%. The amount currently above that share is {}. That excess overlaps uncharged work: charging those visits would itself move the ratio. Upper bound, not a forecast.",
                    fmt_nzd(cents)
                );
                c.goal.actual = format!(
                    "Wages {:.1}% of charged revenue, {} above the 45% share.",
                    a.kpis.wages_pct_of_revenue * 100.0,
                    fmt_nzd(cents)
                );
            }
            "practice-incomplete" => {
                let rows: Vec<_> = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.status == "incomplete_exam")
                    .map(|ap| EvidenceRow {
                        key: ap.appt_id.clone(),
                        when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
                        who: name_of(star, &ap.client_key),
                        what: format!("{} · {}", ap.service_key, ap.notes),
                        amount: fmt_nzd(ap.expected_fee_cents / 2),
                    })
                    .collect();
                let n = rows.len() as i64;
                let cents = incomplete_exam_loss_cents(star);
                c.pain.measures = vec![
                    Measure {
                        name: "Incomplete exams".into(),
                        value: n.to_string(),
                        unit: "exams".into(),
                        target: "0".into(),
                        rag: if n == 0 { Rag::Green } else { Rag::Red },
                    },
                    Measure {
                        name: "Upper-bound recoverable (half fee)".into(),
                        value: format!("{:.2}", cents as f64 / 100.0),
                        unit: "NZD".into(),
                        target: "0".into(),
                        rag: if cents == 0 { Rag::Green } else { Rag::Red },
                    },
                ];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.diagnosis.evidence_rows = rows;
                c.goal.expected = format!(
                    "Recover {} — half the standard fee on incomplete exams, an upper bound (not every incomplete visit is billable as a full appointment), not a forecast.",
                    fmt_nzd(cents)
                );
                c.goal.actual = format!("{} incomplete exams, upper-bound recoverable {}.", n, fmt_nzd(cents));
            }
            "practice-not-discharged" => {
                let rows: Vec<_> = star
                    .dim_condition
                    .iter()
                    .filter(|cnd| !cnd.discharged)
                    .map(|cnd| EvidenceRow {
                        key: cnd.condition_key.clone(),
                        when: cnd.started_on.map(|d| d.to_string()).unwrap_or_default(),
                        who: name_of(star, &cnd.client_key),
                        what: format!("{} · goal: {}", cnd.name, cnd.goal),
                        amount: String::new(),
                    })
                    .collect();
                c.pain.measures = vec![Measure {
                    name: "Open conditions".into(),
                    value: rows.len().to_string(),
                    unit: "conditions".into(),
                    target: "0".into(),
                    rag: if rows.is_empty() { Rag::Green } else { Rag::Red },
                }];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.diagnosis.evidence_rows = rows;
            }
            "practice-not-seen" => {
                let attended: std::collections::HashSet<_> = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.status == "completed" || ap.status == "incomplete_exam")
                    .map(|ap| ap.client_key.as_str())
                    .collect();
                let rows: Vec<_> = star
                    .dim_client
                    .iter()
                    .filter(|cl| !attended.contains(cl.client_key.as_str()))
                    .map(|cl| EvidenceRow {
                        key: cl.client_key.clone(),
                        when: String::new(),
                        who: cl.name.clone(),
                        what: format!("Referral: {}", cl.referral_source),
                        amount: String::new(),
                    })
                    .collect();
                c.pain.measures = vec![Measure {
                    name: "Clients not seen".into(),
                    value: rows.len().to_string(),
                    unit: "clients".into(),
                    target: "0".into(),
                    rag: if rows.is_empty() { Rag::Green } else { Rag::Red },
                }];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.diagnosis.evidence_rows = rows;
            }
            "practice-without-conditions" => {
                let rows: Vec<_> = star
                    .fact_appointment
                    .iter()
                    .filter(|ap| ap.condition_key.trim().is_empty())
                    .map(|ap| EvidenceRow {
                        key: ap.appt_id.clone(),
                        when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
                        who: name_of(star, &ap.client_key),
                        what: format!("{} · {}", ap.service_key, ap.status),
                        amount: String::new(),
                    })
                    .collect();
                c.pain.measures = vec![Measure {
                    name: "Appointments without a condition".into(),
                    value: rows.len().to_string(),
                    unit: "appts".into(),
                    target: "0".into(),
                    rag: if rows.is_empty() { Rag::Green } else { Rag::Red },
                }];
                c.pain.rag = worst_rag(&c.pain.measures);
                c.diagnosis.evidence_rows = rows;
            }
            "practice-intra" => {
                c.pain.measures = vec![Measure {
                    name: "Intra referrals".into(),
                    value: a.kpis.intra_referrals.to_string(),
                    unit: "referrals".into(),
                    target: "15".into(),
                    rag: rag_for(a.kpis.intra_referrals as f64, 15.0, true),
                }];
                c.pain.rag = worst_rag(&c.pain.measures);
            }
            _ => {}
        }
    }
}

fn name_of(star: &Star, key: &str) -> String {
    star.dim_client
        .iter()
        .find(|c| c.client_key == key)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| key.to_string())
}

/// Labour cost above the 45% wages-of-revenue finance target. Integer cents.
pub fn wage_excess_cents(labour: i64, revenue: i64) -> i64 {
    labour.saturating_sub(revenue.saturating_mul(45) / 100)
}

/// Outstanding debt above the 15% of-revenue finance target. Integer cents.
pub fn debt_over_target_cents(debt: i64, revenue: i64) -> i64 {
    debt.saturating_sub(revenue.saturating_mul(15) / 100)
}

/// Half the standard fee on DNA and cancelled appointments (existing lever valuation).
pub fn dna_cancel_loss_cents(star: &Star) -> i64 {
    star.fact_appointment
        .iter()
        .filter(|ap| ap.status == "dna" || ap.status == "cancelled")
        .map(|ap| ap.expected_fee_cents / 2)
        .sum()
}

/// Half the standard fee on incomplete exams (existing lever valuation).
pub fn incomplete_exam_loss_cents(star: &Star) -> i64 {
    star.fact_appointment
        .iter()
        .filter(|ap| ap.status == "incomplete_exam")
        .map(|ap| ap.expected_fee_cents / 2)
        .sum()
}

pub fn uncharged_loss_cents(star: &Star) -> i64 {
    star.fact_appointment
        .iter()
        .filter(|ap| ap.status == "completed" && !ap.charged)
        .map(|ap| ap.expected_fee_cents)
        .sum()
}

pub fn class_loss_cents(a: &Analysis) -> i64 {
    a.profit_by_channel
        .iter()
        .find(|c| c.channel.eq_ignore_ascii_case("class"))
        .map(|c| c.contribution_cents.min(0).abs())
        .unwrap_or(0)
}

fn rank_frictions(cases: &mut [LoopCase], star: &Star, a: &Analysis) -> Vec<Friction> {
    let uncharged = uncharged_loss_cents(star);
    let wages = wage_excess_cents(a.kpis.labour_cost_cents, a.kpis.revenue_cents);
    let dna = dna_cancel_loss_cents(star);
    let debt = debt_over_target_cents(a.kpis.debt_cents, a.kpis.revenue_cents);
    let incomplete = incomplete_exam_loss_cents(star);
    let class = class_loss_cents(a);
    // Map practice case ids to a derived loss. Unlisted practice cases are unvalued
    // (we will not invent a dollar figure).
    let derived: &[(&str, i64, bool, &str, &str)] = &[
        (
            "practice-uncharged",
            uncharged,
            true,
            "revenue_upper_bound",
            "Standard fee on each uncharged completed appointment — an upper bound, not a forecast. Labour on those visits is already in the period.",
        ),
        (
            "practice-wages",
            wages,
            true,
            "cost_share_excess",
            "Labour minus 45% of charged revenue, the finance target on the decisions dashboard. Overlaps uncharged work: charging those visits would itself move this ratio. Upper bound, not a forecast.",
        ),
        (
            "practice-dna",
            dna,
            true,
            "revenue_upper_bound",
            "Half the standard fee on DNA and late-cancel appointments — the existing lever valuation (the slot may be refillable). Upper bound, not a forecast.",
        ),
        (
            "practice-debt",
            debt,
            true,
            "cash_over_target",
            "Outstanding debt minus 15% of charged revenue, the finance target on the decisions dashboard. This is cash collection of already-recognised charges, not new revenue.",
        ),
        (
            "practice-incomplete",
            incomplete,
            true,
            "revenue_upper_bound",
            "Half the standard fee on incomplete exams — the existing lever valuation (not every incomplete visit is billable as a full appointment). Upper bound, not a forecast.",
        ),
        (
            "practice-classes",
            class,
            true,
            "channel_contribution",
            "The absolute value of negative class-channel contribution (class labour minus class revenue) in the period.",
        ),
    ];
    let by_id: std::collections::HashMap<&str, (i64, bool, &str, &str)> =
        derived.iter().map(|d| (d.0, (d.1, d.2, d.3, d.4))).collect();

    for c in cases.iter_mut() {
        if c.scale != Scale::Practice {
            continue;
        }
        if let Some((loss, valued, kind, note)) = by_id.get(c.id.as_str()) {
            c.loss_cents = *loss;
            c.loss_valued = *valued && *loss > 0 || *valued;
            c.loss_kind = (*kind).to_string();
            c.loss_note = (*note).to_string();
            // Commit the derived amount on the goal so "recovered margin committed in advance"
            // is the same figure the ranking uses, not a hand-written one.
            if c.id == "practice-debt" {
                c.goal.expected = format!(
                    "Bring debt to at most 15% of charged revenue. The amount currently above that target is {}. This is cash collection of already-recognised charges, not new revenue.",
                    fmt_nzd(*loss)
                );
                c.goal.actual = format!(
                    "Debt {:.1}% of charged revenue, {} above the 15% target (of which {} is over 30 days).",
                    a.kpis.debt_pct_of_revenue * 100.0,
                    fmt_nzd(*loss),
                    fmt_nzd(a.kpis.debt_over_30_cents)
                );
            } else if c.id == "practice-uncharged" {
                c.goal.expected = format!(
                    "Recover {} — the standard fee on every uncharged completed appointment, an upper bound committed in advance, not a forecast. Uncharged completed appointments fall to zero, with no drop in completed volume.",
                    fmt_nzd(*loss)
                );
            } else if c.id == "practice-classes" {
                c.goal.expected = format!(
                    "Bring class contribution to at least zero. The current class loss is {} (class labour minus class revenue).",
                    fmt_nzd(*loss)
                );
            }
        } else {
            c.loss_cents = 0;
            c.loss_valued = false;
            c.loss_kind = "unvalued".into();
            c.loss_note = "No dollar recovery is derived from this friction. Inventing one would go beyond the extracts.".into();
        }
    }

    // Rank: valued losses first, largest first; unvalued after, by evidence-row count then id.
    let mut practice: Vec<usize> = cases
        .iter()
        .enumerate()
        .filter(|(_, c)| c.scale == Scale::Practice)
        .map(|(i, _)| i)
        .collect();
    practice.sort_by(|&i, &j| {
        let a = &cases[i];
        let b = &cases[j];
        match (a.loss_valued, b.loss_valued) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (true, true) => b
                .loss_cents
                .cmp(&a.loss_cents)
                .then_with(|| a.id.cmp(&b.id)),
            (false, false) => b
                .diagnosis
                .evidence_rows
                .len()
                .cmp(&a.diagnosis.evidence_rows.len())
                .then_with(|| a.id.cmp(&b.id)),
        }
    });
    let mut frictions = Vec::new();
    for (rank, &i) in practice.iter().enumerate() {
        let rnk = (rank as i64) + 1;
        cases[i].friction_rank = Some(rnk);
        cases[i].featured = rnk == 1;
        let c = &cases[i];
        let ev_n = if !c.diagnosis.evidence_rows.is_empty() {
            c.diagnosis.evidence_rows.len() as i64
        } else if !c.pain.measures.is_empty() {
            c.pain.measures[0].value.parse().unwrap_or(0)
        } else {
            0
        };
        frictions.push(Friction {
            rank: rnk,
            case_id: c.id.clone(),
            title: c.title.clone(),
            loss_cents: c.loss_cents,
            loss_valued: c.loss_valued,
            loss_kind: c.loss_kind.clone(),
            loss_note: c.loss_note.clone(),
            evidence_n: ev_n,
            diagnosis_right: c.review.diagnosis_right.verdict,
            protocol_right: c.review.protocol_right.verdict,
            followed: c.review.protocol_followed.verdict,
            outcome_aligned: c.review.outcome_aligned.verdict,
            outcome_result: c.goal.result,
        });
    }
    frictions
}

pub fn headlines(cases: &[LoopCase]) -> QualityHeadlines {
    let mut dy = 0;
    let mut dn = 0;
    let mut du = 0;
    let mut py = 0;
    let mut pn = 0;
    let mut pu = 0;
    let mut adh_sum = 0.0;
    let mut adh_n = 0;
    let mut ok = 0;
    let mut ob = 0;
    let mut oi = 0;
    for c in cases {
        match c.review.diagnosis_right.verdict {
            Verdict::Yes => dy += 1,
            Verdict::No => dn += 1,
            Verdict::Unknown => du += 1,
        }
        match c.review.protocol_right.verdict {
            Verdict::Yes => py += 1,
            Verdict::No => pn += 1,
            Verdict::Unknown => pu += 1,
        }
        if c.review.protocol_followed.steps_total > 0 {
            adh_sum += c.review.protocol_followed.pct;
            adh_n += 1;
        }
        match c.goal.result {
            OutcomeResult::Kept => ok += 1,
            OutcomeResult::Broken => ob += 1,
            OutcomeResult::InProgress => oi += 1,
        }
    }
    let rate = |y: i64, n: i64| {
        if y + n == 0 {
            None
        } else {
            Some(y as f64 / (y + n) as f64)
        }
    };
    QualityHeadlines {
        diagnosis_accuracy: rate(dy, dn),
        diagnosis_yes: dy,
        diagnosis_no: dn,
        diagnosis_unknown: du,
        protocol_fit: rate(py, pn),
        protocol_yes: py,
        protocol_no: pn,
        protocol_unknown: pu,
        adherence: if adh_n == 0 {
            None
        } else {
            Some(adh_sum / adh_n as f64)
        },
        outcome_alignment: rate(ok, ob),
        outcome_kept: ok,
        outcome_broken: ob,
        outcome_in_progress: oi,
        cases_n: cases.len() as i64,
    }
}

fn kpi_cards(a: &Analysis) -> Vec<KpiCard> {
    let k = &a.kpis;
    let card = |id: &str,
                function: &str,
                name: &str,
                actual: f64,
                actual_s: String,
                target: f64,
                target_s: String,
                unit: &str,
                higher: bool,
                board: &str|
     -> KpiCard {
        let rag = rag_for(actual, target, higher);
        let news = match rag {
            Rag::Red | Rag::Amber => "Bad News",
            Rag::Green => "Good News",
        };
        KpiCard {
            id: id.into(),
            function: function.into(),
            name: name.into(),
            actual: actual_s,
            actual_number: actual,
            target: target_s,
            target_number: target,
            unit: unit.into(),
            higher_is_better: higher,
            rag,
            news,
            board_note: board.into(),
        }
    };
    vec![
        card(
            "debt_pct",
            "Finance",
            "Debt % of Revenue",
            k.debt_pct_of_revenue * 100.0,
            format!("{:.1}%", k.debt_pct_of_revenue * 100.0),
            15.0,
            "15%".into(),
            "%",
            false,
            "Numbers should be low. Compare against industry guidelines of total sales.",
        ),
        card(
            "new_clients",
            "Marketing",
            "New Clients",
            k.new_clients as f64,
            k.new_clients.to_string(),
            45.0,
            "45".into(),
            "",
            true,
            "Are new clients coming from sources aligned with marketing strategy?",
        ),
        card(
            "saturation",
            "Productivity",
            "Avg Saturation",
            k.wages_pct_of_revenue * 100.0,
            format!("{:.0}%", k.wages_pct_of_revenue * 100.0),
            75.0,
            "75%".into(),
            "%",
            true,
            "Faster proxy for Saturation (labour as a share of revenue). Rostered-hours extract is not in the example.",
        ),
        card(
            "appts_per_condition",
            "Quality",
            "Avg Appointments Per Condition",
            k.avg_appointments_per_condition,
            format!("{:.1}", k.avg_appointments_per_condition),
            5.4,
            "5.4".into(),
            "",
            true,
            "Business Functions quality measure from the decisions dashboard.",
        ),
        card(
            "wages_pct",
            "Finance",
            "Wages % of Total Revenue",
            k.wages_pct_of_revenue * 100.0,
            format!("{:.1}%", k.wages_pct_of_revenue * 100.0),
            45.0,
            "45%".into(),
            "%",
            false,
            "Finance function, decisions dashboard.",
        ),
        card(
            "existing_ref",
            "Marketing",
            "Referrals by Existing Clients",
            k.referrals_by_existing_clients as f64,
            k.referrals_by_existing_clients.to_string(),
            10.0,
            "10".into(),
            "",
            true,
            "Marketing function, decisions dashboard.",
        ),
        card(
            "intra",
            "Productivity",
            "Intra Referrals",
            k.intra_referrals as f64,
            k.intra_referrals.to_string(),
            15.0,
            "15".into(),
            "",
            true,
            "Universal indicator of a winning business strategy when aligned with increased revenue.",
        ),
        card(
            "discharged",
            "Quality",
            "Discharged Conditions",
            k.discharged_pct * 100.0,
            format!("{:.0}%", k.discharged_pct * 100.0),
            12.0,
            "12%".into(),
            "%",
            true,
            "Quality function. Record outcomes of client service interactions.",
        ),
    ]
}

fn red_flags(star: &Star, a: &Analysis, as_of: NaiveDate) -> Vec<RedFlag> {
    let name_of = |key: &str| {
        star.dim_client
            .iter()
            .find(|c| c.client_key == key)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| key.to_string())
    };
    let uncharged: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.status == "completed" && !ap.charged)
        .map(|ap| EvidenceRow {
            key: ap.appt_id.clone(),
            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&ap.client_key),
            what: format!("{} · {}", ap.service_key, ap.practitioner_key),
            amount: fmt_nzd(ap.expected_fee_cents),
        })
        .collect();
    let not_completed: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.status == "dna" || ap.status == "cancelled")
        .map(|ap| EvidenceRow {
            key: ap.appt_id.clone(),
            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&ap.client_key),
            what: format!("{} · {}", ap.raw_status, ap.service_key),
            amount: fmt_nzd(ap.expected_fee_cents),
        })
        .collect();
    let intra: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.booked_how.eq_ignore_ascii_case("intra"))
        .map(|ap| EvidenceRow {
            key: ap.appt_id.clone(),
            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&ap.client_key),
            what: format!("Booked how: Intra · {}", ap.service_key),
            amount: String::new(),
        })
        .collect();
    let not_discharged: Vec<_> = star
        .dim_condition
        .iter()
        .filter(|c| !c.discharged)
        .map(|c| EvidenceRow {
            key: c.condition_key.clone(),
            when: c.started_on.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&c.client_key),
            what: format!("{} · goal: {}", c.name, c.goal),
            amount: String::new(),
        })
        .collect();
    let attended_clients: std::collections::HashSet<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.status == "completed" || ap.status == "incomplete_exam")
        .map(|ap| ap.client_key.as_str())
        .collect();
    let not_seen: Vec<_> = star
        .dim_client
        .iter()
        .filter(|c| !attended_clients.contains(c.client_key.as_str()))
        .map(|c| EvidenceRow {
            key: c.client_key.clone(),
            when: String::new(),
            who: c.name.clone(),
            what: format!("Referral: {} · no attended appointment in the period", c.referral_source),
            amount: String::new(),
        })
        .collect();
    let without_cond: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.condition_key.trim().is_empty())
        .map(|ap| EvidenceRow {
            key: ap.appt_id.clone(),
            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&ap.client_key),
            what: format!("{} · {}", ap.service_key, ap.status),
            amount: String::new(),
        })
        .collect();
    let incomplete: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|ap| ap.status == "incomplete_exam")
        .map(|ap| EvidenceRow {
            key: ap.appt_id.clone(),
            when: ap.date.map(|d| d.to_string()).unwrap_or_default(),
            who: name_of(&ap.client_key),
            what: format!("{} · {}", ap.service_key, ap.notes),
            amount: String::new(),
        })
        .collect();
    let _ = (a, as_of);
    vec![
        RedFlag {
            id: "appts_without_charges".into(),
            name: "APPTS WITHOUT SERVICE CHARGES".into(),
            count: uncharged.len() as i64,
            rows: uncharged,
            board_note: "Secure revenue is a critical indicator.".into(),
        },
        RedFlag {
            id: "appts_not_completed".into(),
            name: "APPTS NOT COMPLETED".into(),
            count: not_completed.len() as i64,
            rows: not_completed,
            board_note: "DNA and late cancellations — a drop in the Booked to Attended flow.".into(),
        },
        RedFlag {
            id: "intra_referrals".into(),
            name: "INTRA REFERRALS".into(),
            count: intra.len() as i64,
            rows: intra,
            board_note: "The intra-referral report. Low volume is a productivity and strategy signal.".into(),
        },
        RedFlag {
            id: "not_discharged".into(),
            name: "CLIENTS NOT SEEN OR DISCHARGED".into(),
            count: not_discharged.len() as i64,
            rows: not_discharged,
            board_note: "Providers not completing the discharge form.".into(),
        },
        RedFlag {
            id: "not_seen".into(),
            name: "CLIENTS NOT SEEN".into(),
            count: not_seen.len() as i64,
            rows: not_seen,
            board_note: "Clients on the book with no attended appointment in the period.".into(),
        },
        RedFlag {
            id: "without_conditions".into(),
            name: "APPTS WITHOUT CONDITIONS".into(),
            count: without_cond.len() as i64,
            rows: without_cond,
            board_note: "Appointments that were never attached to a condition.".into(),
        },
        RedFlag {
            id: "incomplete_exams".into(),
            name: "INCOMPLETE EXAMS".into(),
            count: incomplete.len() as i64,
            rows: incomplete,
            board_note: "Absolutely critical that any business records outcomes of client service interactions.".into(),
        },
    ]
}

pub fn featured<'a>(cases: &'a [LoopCase], scale: Scale, prefer: Option<&str>) -> Option<&'a LoopCase> {
    if let Some(id) = prefer {
        if let Some(c) = cases.iter().find(|c| c.id == id && c.scale == scale) {
            return Some(c);
        }
    }
    cases
        .iter()
        .find(|c| c.scale == scale && c.featured)
        .or_else(|| cases.iter().find(|c| c.scale == scale))
}

pub fn failures_at<'a>(cases: &'a [LoopCase], which: &str) -> Vec<&'a LoopCase> {
    cases
        .iter()
        .filter(|c| match which {
            "diagnosis" => c.review.diagnosis_right.verdict == Verdict::No,
            "protocol" => c.review.protocol_right.verdict == Verdict::No,
            "adherence" => c.review.protocol_followed.verdict == Verdict::No,
            "outcome" => c.review.outcome_aligned.verdict == Verdict::No,
            _ => false,
        })
        .collect()
}
