//! Work-chart analysis and the single profitability priority.
//! Board: "ANALYSE BIGGEST BLOCKAGES THAT PREVENT FLOW" (482:1766);
//! "DASHBOARDS EXIST TO DECIDE ACTIONS" (491:1180);
//! red flags 482:1835–1841; reports 482:1829–1832;
//! "SECURE REVENUE CRITICAL" (482:1763).
//! Output is an intent → commitment → outcome (drmg-cli / stackmates context graph).

use crate::parse::fmt_nzd;
use crate::star::Star;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct Kpis {
    pub revenue_cents: i64,
    pub labour_cost_cents: i64,
    pub contribution_cents: i64,
    pub debt_cents: i64,
    pub debt_over_30_cents: i64,
    pub debt_pct_of_revenue: f64,
    pub wages_pct_of_revenue: f64,
    pub new_clients: i64,
    pub intra_referrals: i64,
    pub referrals_by_existing_clients: i64,
    pub avg_appointments_per_condition: f64,
    pub discharged_conditions: i64,
    pub open_conditions: i64,
    pub discharged_pct: f64,
    pub completed_appts: i64,
    pub uncharged_completed: i64,
    pub dna: i64,
    pub cancelled: i64,
    pub incomplete_exams: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlowStep {
    pub name: String,
    pub count: i64,
    pub drop_from_previous: i64,
    pub board_node: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Lever {
    pub rank: i64,
    pub id: String,
    pub name: String,
    pub recoverable_cents: i64,
    pub evidence_n: i64,
    pub share_of_contribution: Option<f64>,
    pub outcome_metric: String,
    pub intent_statement: String,
    pub acceptance: String,
    pub commitment: String,
    pub board_node: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomerRow {
    pub client_key: String,
    pub name: String,
    pub service_revenue_cents: i64,
    pub product_revenue_cents: i64,
    pub appointment_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelRow {
    pub channel: String,
    pub revenue_cents: i64,
    pub labour_cost_cents: i64,
    pub contribution_cents: i64,
    pub appointments: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub dataset: String,
    pub as_of: String,
    pub kpis: Kpis,
    pub flow: Vec<FlowStep>,
    pub levers: Vec<Lever>,
    pub priority: Lever,
    pub top_customers: Vec<CustomerRow>,
    pub profit_by_channel: Vec<ChannelRow>,
}

pub fn analyse(star: &Star, as_of: chrono::NaiveDate) -> Analysis {
    let _ = as_of;
    let revenue: i64 = star.fact_charge.iter().map(|c| c.amount_cents).sum();
    let labour: i64 = star.fact_appointment.iter().map(|a| a.labour_cost_cents).sum();
    let contribution = revenue - labour;
    let debt: i64 = star
        .fact_invoice
        .iter()
        .filter(|i| !i.status.eq_ignore_ascii_case("paid"))
        .map(|i| i.amount_cents)
        .sum();
    let debt_over_30: i64 = star
        .fact_invoice
        .iter()
        .filter(|i| i.days_outstanding.unwrap_or(0) > 30)
        .map(|i| i.amount_cents)
        .sum();

    let completed: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "completed")
        .collect();
    let uncharged: Vec<_> = completed.iter().filter(|a| !a.charged).copied().collect();
    let dna: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "dna")
        .collect();
    let cancelled: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "cancelled")
        .collect();
    let incomplete: Vec<_> = star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "incomplete_exam")
        .collect();

    let booked = star.fact_appointment.len() as i64;
    let attended = completed.len() as i64 + incomplete.len() as i64;
    let charged_n = completed.iter().filter(|a| a.charged).count() as i64;
    let discharged_n = star.dim_condition.iter().filter(|c| c.discharged).count() as i64;
    let open_n = star.dim_condition.len() as i64 - discharged_n;

    let first_by_client: HashMap<&str, Option<chrono::NaiveDate>> = {
        let mut m: HashMap<&str, Option<chrono::NaiveDate>> = HashMap::new();
        for a in &star.fact_appointment {
            let e = m.entry(&a.client_key).or_insert(a.date);
            if a.date.is_some() && (e.is_none() || a.date < *e) {
                *e = a.date;
            }
        }
        m
    };
    let new_clients = first_by_client.len() as i64;

    let intra = star
        .dim_client
        .iter()
        .filter(|c| c.referral_source.to_ascii_lowercase().contains("intra"))
        .count() as i64;
    // also booked_how Intra
    let intra_booked = star
        .fact_appointment
        .iter()
        .filter(|a| a.booked_how.eq_ignore_ascii_case("intra") && a.status == "completed")
        .map(|a| a.client_key.clone())
        .collect::<std::collections::HashSet<_>>()
        .len() as i64;
    let intra_referrals = intra.max(intra_booked);

    let existing_ref = star
        .dim_client
        .iter()
        .filter(|c| {
            let s = c.referral_source.to_ascii_lowercase();
            s.contains("existing") || c.why_choose_us.to_ascii_lowercase().contains("word of mouth")
        })
        .count() as i64;

    let cond_n = star.dim_condition.len() as i64;
    let appts_per_cond = if cond_n == 0 {
        0.0
    } else {
        booked as f64 / cond_n as f64
    };

    let kpis = Kpis {
        revenue_cents: revenue,
        labour_cost_cents: labour,
        contribution_cents: contribution,
        debt_cents: debt,
        debt_over_30_cents: debt_over_30,
        debt_pct_of_revenue: pct(debt, revenue),
        wages_pct_of_revenue: pct(labour, revenue),
        new_clients,
        intra_referrals,
        referrals_by_existing_clients: existing_ref,
        avg_appointments_per_condition: appts_per_cond,
        discharged_conditions: discharged_n,
        open_conditions: open_n,
        discharged_pct: pct(discharged_n * 100, cond_n * 100), // will use discharged/cond
        completed_appts: completed.len() as i64,
        uncharged_completed: uncharged.len() as i64,
        dna: dna.len() as i64,
        cancelled: cancelled.len() as i64,
        incomplete_exams: incomplete.len() as i64,
    };
    // fix discharged_pct properly
    let mut kpis = kpis;
    kpis.discharged_pct = if cond_n == 0 {
        0.0
    } else {
        discharged_n as f64 / cond_n as f64
    };

    let flow = vec![
        FlowStep {
            name: "Booked".into(),
            count: booked,
            drop_from_previous: 0,
            board_node: "2807:857 Service & Class Appts".into(),
        },
        FlowStep {
            name: "Attended".into(),
            count: attended,
            drop_from_previous: booked - attended,
            board_node: "482:1836 Appts not completed (DNA / cancelled)".into(),
        },
        FlowStep {
            name: "Charged".into(),
            count: charged_n,
            drop_from_previous: attended - charged_n,
            board_node: "482:1835 Appts without service charges".into(),
        },
        FlowStep {
            name: "Condition discharged".into(),
            count: discharged_n,
            drop_from_previous: (star.dim_condition.len() as i64 - discharged_n).max(0),
            board_node: "482:1838 Clients not seen or discharged".into(),
        },
    ];

    let uncharged_rev: i64 = uncharged.iter().map(|a| a.expected_fee_cents).sum();
    let dna_rev: i64 = dna
        .iter()
        .chain(cancelled.iter())
        .map(|a| a.expected_fee_cents / 2) // 50% recoverable — slot may be refillable
        .sum();
    let incomplete_rev: i64 = incomplete.iter().map(|a| a.expected_fee_cents / 2).sum();

    let mut levers = vec![
        Lever {
            rank: 0,
            id: "uncharged_completed_appts".into(),
            name: "Raise a service charge on every completed appointment".into(),
            recoverable_cents: uncharged_rev,
            evidence_n: uncharged.len() as i64,
            share_of_contribution: share(uncharged_rev, contribution),
            outcome_metric: "uncharged_completed_revenue_nzd".into(),
            intent_statement: "Require a service charge on every completed appointment before the day is closed.".into(),
            acceptance: "Uncharged completed appointments fall to zero in the next equivalent period, with no drop in completed-appointment volume.".into(),
            commitment: "End-of-day pre-flight: the practice manager runs the Appointments Without Service Charges list and does not close the day until it is empty.".into(),
            board_node: "482:1835 APPTS WITHOUT SERVICE CHARGES; 482:1763 SECURE REVENUE CRITICAL".into(),
            limitations: vec![
                "Example data, not a real clinic.".into(),
                "Recoverable amount is the standard fee for each uncharged completed appointment — an upper bound, not a forecast.".into(),
                "Labour on those appointments is already in the period's cost; charging them would raise revenue, not erase that labour.".into(),
            ],
        },
        Lever {
            rank: 0,
            id: "dna_and_late_cancels".into(),
            name: "Cut DNA and late cancellations".into(),
            recoverable_cents: dna_rev,
            evidence_n: (dna.len() + cancelled.len()) as i64,
            share_of_contribution: share(dna_rev, contribution),
            outcome_metric: "dna_cancel_recoverable_nzd".into(),
            intent_statement: "Fill or protect slots that are currently lost to DNA and late cancels.".into(),
            acceptance: "DNA and late-cancel hours fall by at least 50% in the next period, holding completed volume.".into(),
            commitment: "A 24-hour reminder and a named owner for same-day fill of empty slots.".into(),
            board_node: "482:1836 APPTS NOT COMPLETED; 482:1982 DNA/Cancellations".into(),
            limitations: vec![
                "Valued at 50% of the standard fee: a vacated slot can sometimes be refilled. This is a stated assumption.".into(),
            ],
        },
        Lever {
            rank: 0,
            id: "debt_over_30_days".into(),
            name: "Collect invoices more than 30 days outstanding".into(),
            recoverable_cents: debt_over_30,
            evidence_n: star
                .fact_invoice
                .iter()
                .filter(|i| i.days_outstanding.unwrap_or(0) > 30)
                .count() as i64,
            share_of_contribution: share(debt_over_30, contribution),
            outcome_metric: "debt_over_30_nzd".into(),
            intent_statement: "Bring invoices older than 30 days back inside industry guidelines.".into(),
            acceptance: "Debt over 30 days falls by at least 50% by the next month-end, with daily receivables review.".into(),
            commitment: "Daily accounts-receivable review (board: got to be done daily for healthy accounts).".into(),
            board_node: "482:1704 Debt over 30+ days; 482:1754 daily for healthy accounts; 482:1973 Xero accounts receivable".into(),
            limitations: vec![
                "This is cash collection of already-recognised charges, not new revenue. It is ranked for comparison, and is not the same kind of profit lever as uncharged work.".into(),
            ],
        },
        Lever {
            rank: 0,
            id: "incomplete_exams".into(),
            name: "Close incomplete exams so the visit can be charged and the record is complete".into(),
            recoverable_cents: incomplete_rev,
            evidence_n: incomplete.len() as i64,
            share_of_contribution: share(incomplete_rev, contribution),
            outcome_metric: "incomplete_exam_recoverable_nzd".into(),
            intent_statement: "Finish incomplete exams the same day, so quality records and charges are complete.".into(),
            acceptance: "Incomplete exams fall to zero at close of each day.".into(),
            commitment: "Action-list review of incomplete exams before close (board 482:1841).".into(),
            board_node: "482:1841 INCOMPLETE EXAMS; 482:1757 record outcomes of client service interactions".into(),
            limitations: vec![
                "Valued at 50% of the standard fee: not every incomplete visit is billable as a full appointment.".into(),
            ],
        },
    ];
    levers.sort_by(|a, b| {
        b.recoverable_cents
            .cmp(&a.recoverable_cents)
            .then(a.id.cmp(&b.id))
    });
    for (i, l) in levers.iter_mut().enumerate() {
        l.rank = (i + 1) as i64;
    }
    let priority = levers[0].clone();

    // Top customers by service vs product revenue (482:1829–1830, 482:1831)
    let service_of: HashMap<&str, &str> = star
        .dim_service
        .iter()
        .map(|s| (s.service_key.as_str(), s.channel.as_str()))
        .collect();
    let name_of: HashMap<&str, &str> = star
        .dim_client
        .iter()
        .map(|c| (c.client_key.as_str(), c.name.as_str()))
        .collect();
    let mut cust: HashMap<String, CustomerRow> = HashMap::new();
    for ch in &star.fact_charge {
        let e = cust.entry(ch.client_key.clone()).or_insert(CustomerRow {
            client_key: ch.client_key.clone(),
            name: name_of
                .get(ch.client_key.as_str())
                .unwrap_or(&ch.client_key.as_str())
                .to_string(),
            service_revenue_cents: 0,
            product_revenue_cents: 0,
            appointment_count: 0,
        });
        if service_of.get(ch.service_key.as_str()) == Some(&"Product") {
            e.product_revenue_cents += ch.amount_cents;
        } else {
            e.service_revenue_cents += ch.amount_cents;
        }
    }
    for a in &star.fact_appointment {
        if let Some(e) = cust.get_mut(&a.client_key) {
            e.appointment_count += 1;
        }
    }
    let mut top_customers: Vec<_> = cust.into_values().collect();
    top_customers.sort_by(|a, b| b.service_revenue_cents.cmp(&a.service_revenue_cents));
    top_customers.truncate(10);

    // Profit by service channel (482:1832)
    let mut ch_rev: HashMap<String, (i64, i64, i64)> = HashMap::new();
    for c in &star.fact_charge {
        let ch = service_of
            .get(c.service_key.as_str())
            .copied()
            .unwrap_or("Service");
        let e = ch_rev.entry(ch.to_string()).or_insert((0, 0, 0));
        e.0 += c.amount_cents;
    }
    for a in &star.fact_appointment {
        let ch = service_of
            .get(a.service_key.as_str())
            .copied()
            .unwrap_or("Service");
        let e = ch_rev.entry(ch.to_string()).or_insert((0, 0, 0));
        e.1 += a.labour_cost_cents;
        e.2 += 1;
    }
    let mut profit_by_channel: Vec<ChannelRow> = ch_rev
        .into_iter()
        .map(|(channel, (rev, lab, n))| ChannelRow {
            contribution_cents: rev - lab,
            channel,
            revenue_cents: rev,
            labour_cost_cents: lab,
            appointments: n,
        })
        .collect();
    profit_by_channel.sort_by(|a, b| b.contribution_cents.cmp(&a.contribution_cents));

    Analysis {
        dataset: "Harbour Physio (EXAMPLE) — synthetic data, not a real clinic".into(),
        as_of: as_of.to_string(),
        kpis,
        flow,
        levers,
        priority,
        top_customers,
        profit_by_channel,
    }
}

fn pct(num: i64, den: i64) -> f64 {
    if den == 0 {
        0.0
    } else {
        num as f64 / den as f64
    }
}

fn share(part: i64, whole: i64) -> Option<f64> {
    if whole == 0 {
        None
    } else {
        Some(part as f64 / whole as f64)
    }
}

pub fn priority_markdown(a: &Analysis) -> String {
    let p = &a.priority;
    let mut s = String::new();
    s.push_str(&format!("# Priority: {}\n\n", p.intent_statement));
    s.push_str(&format!("**Dataset:** {}\n\n", a.dataset));
    s.push_str(&format!(
        "The single highest-leverage profitability improvement in this run is **{}**.\n",
        p.name
    ));
    s.push_str(&format!(
        "Upper-bound recoverable: **{}** across {} cases (board {}).\n\n",
        fmt_nzd(p.recoverable_cents),
        p.evidence_n,
        p.board_node
    ));
    s.push_str("## Intent → commitment → outcome\n");
    s.push_str(&format!("- Intent: {}\n", p.intent_statement));
    s.push_str(&format!("- Acceptance: {}\n", p.acceptance));
    s.push_str(&format!("- Suggested commitment: {}\n", p.commitment));
    s.push_str(&format!("- Outcome metric: `{}`\n\n", p.outcome_metric));
    s.push_str("## All levers\n\n");
    s.push_str("| Rank | Lever | Recoverable | Cases | Board |\n|---|---|---:|---:|---|\n");
    for l in &a.levers {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            l.rank,
            l.name,
            fmt_nzd(l.recoverable_cents),
            l.evidence_n,
            l.board_node
        ));
    }
    s.push_str("\n## Limits\n\n");
    for lim in &p.limitations {
        s.push_str(&format!("- {lim}\n"));
    }
    s
}

#[allow(dead_code)]
pub fn fmt_money(cents: i64) -> String {
    fmt_nzd(cents)
}
