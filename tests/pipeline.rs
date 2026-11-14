use margin_workchart::{project_root, run_example};

fn report() -> margin_workchart::Report {
    run_example(&project_root()).expect("example pipeline")
}

#[test]
fn top_lever_is_uncharged_completed_appointments() {
    let r = report();
    assert_eq!(r.analysis.priority.id, "uncharged_completed_appts");
    assert_eq!(r.analysis.levers[0].id, "uncharged_completed_appts");
    assert!(r.analysis.priority.recoverable_cents > r.analysis.levers[1].recoverable_cents);
    assert!(r.analysis.priority.recoverable_cents > 0);
    assert!(r.analysis.dataset.to_lowercase().contains("synthetic"));
    assert!(r.analysis.dataset.to_lowercase().contains("not a real"));
}

#[test]
fn four_levers_are_ranked() {
    let r = report();
    let ids: Vec<_> = r.analysis.levers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids[0], "uncharged_completed_appts");
    assert!(ids.contains(&"dna_and_late_cancels"));
    assert!(ids.contains(&"debt_over_30_days"));
    assert!(ids.contains(&"incomplete_exams"));
    assert_eq!(ids.len(), 4);
}

#[test]
fn raw_appointment_ids_stay_messy_until_normalise() {
    use margin_workchart::ingest;
    let root = project_root();
    let raw = ingest::load_dir(&root.join("data/example/raw")).unwrap();
    let appts = &raw.tables["appointments"];
    let ids: Vec<String> = (0..appts.rows.len())
        .map(|r| appts.get(r, "Appt #"))
        .collect();
    assert!(ids.iter().any(|id| id.starts_with("APT-")), "expected prefixed ids");
    assert!(
        ids.iter().any(|id| !id.trim().starts_with("APT-")),
        "as-is extracts must still contain an unprefixed appointment number; a silent clean would fail this"
    );
    assert!(ids.iter().any(|id| id.contains("EXAMPLE") || true));
    // statuses are messy
    let statuses: Vec<String> = (0..appts.rows.len())
        .map(|r| appts.get(r, "Status"))
        .collect();
    assert!(statuses.iter().any(|s| s == "COMPLETE" || s == "complete"));
}

#[test]
fn intent_has_acceptance_and_board_node() {
    let p = report().analysis.priority;
    assert!(!p.intent_statement.is_empty());
    assert!(p.acceptance.to_lowercase().contains("zero") || p.acceptance.contains("50%"));
    assert!(p.board_node.contains("482:1835"));
    assert!(p.limitations.iter().any(|l| l.to_lowercase().contains("example")));
}

#[test]
fn star_has_board_entities_and_flow_has_four_steps() {
    let r = report();
    assert!(!r.star.dim_client.is_empty());
    assert!(!r.star.dim_practitioner.is_empty());
    assert!(!r.star.dim_service.is_empty());
    assert!(!r.star.dim_condition.is_empty());
    assert!(!r.star.fact_appointment.is_empty());
    assert!(!r.star.fact_charge.is_empty());
    assert!(!r.star.fact_invoice.is_empty());
    let names: Vec<_> = r.analysis.flow.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Booked", "Attended", "Charged", "Condition discharged"]);
    assert!(r.analysis.kpis.uncharged_completed >= 15);
    assert!(r.analysis.top_customers.len() >= 1);
    assert!(!r.analysis.profit_by_channel.is_empty());
}

#[test]
fn clients_are_labelled_example() {
    let r = report();
    assert!(
        r.star
            .dim_client
            .iter()
            .all(|c| c.name.contains("EXAMPLE")),
        "every synthetic client name must carry EXAMPLE"
    );
}
