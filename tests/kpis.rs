use margin_workchart::{project_root, run_example};

fn kpis() -> margin_workchart::analyze::Kpis {
    run_example(&project_root()).expect("example").analysis.kpis
}

#[test]
fn revenue_labour_and_contribution_are_consistent() {
    let k = kpis();
    assert_eq!(k.contribution_cents, k.revenue_cents - k.labour_cost_cents);
    assert!(k.revenue_cents > 0);
    assert!(k.labour_cost_cents > 0);
}

#[test]
fn debt_pct_is_outstanding_over_charged_revenue() {
    let k = kpis();
    let expected = k.debt_cents as f64 / k.revenue_cents as f64;
    assert!((k.debt_pct_of_revenue - expected).abs() < 1e-12);
    assert!(k.debt_over_30_cents > 0);
    assert!(k.debt_over_30_cents <= k.debt_cents);
    // Off the 15% decisions-dashboard target on the example.
    assert!(k.debt_pct_of_revenue * 100.0 > 15.0);
}

#[test]
fn wages_pct_is_labour_over_charged_revenue() {
    let k = kpis();
    let expected = k.labour_cost_cents as f64 / k.revenue_cents as f64;
    assert!((k.wages_pct_of_revenue - expected).abs() < 1e-12);
}

#[test]
fn discharged_pct_and_open_conditions_add_up() {
    let r = run_example(&project_root()).expect("example");
    let k = &r.analysis.kpis;
    assert_eq!(k.discharged_conditions + k.open_conditions, r.star.dim_condition.len() as i64);
    let expected = k.discharged_conditions as f64 / r.star.dim_condition.len() as f64;
    assert!((k.discharged_pct - expected).abs() < 1e-12);
}

#[test]
fn uncharged_completed_matches_star_rows() {
    let r = run_example(&project_root()).expect("example");
    let n = r
        .star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "completed" && !a.charged)
        .count() as i64;
    assert_eq!(r.analysis.kpis.uncharged_completed, n);
    assert!(n >= 15);
}

#[test]
fn kpi_cards_use_board_targets_and_rag() {
    let r = run_example(&project_root()).expect("example");
    let cards = &r.pathway.kpi_cards;
    let debt = cards.iter().find(|c| c.id == "debt_pct").unwrap();
    assert_eq!(debt.target_number, 15.0);
    assert_eq!(debt.function, "Finance");
    assert!(!debt.higher_is_better);
    assert_eq!(debt.rag, margin_workchart::pathway::Rag::Red);
    let wages = cards.iter().find(|c| c.id == "wages_pct").unwrap();
    assert_eq!(wages.target_number, 45.0);
    assert_eq!(wages.rag, margin_workchart::pathway::Rag::Red);
    let discharged = cards.iter().find(|c| c.id == "discharged").unwrap();
    assert_eq!(discharged.target_number, 12.0);
    assert!(discharged.higher_is_better);
    assert_eq!(discharged.rag, margin_workchart::pathway::Rag::Green);
    let apc = cards.iter().find(|c| c.id == "appts_per_condition").unwrap();
    assert!((apc.actual_number - r.analysis.kpis.avg_appointments_per_condition).abs() < 1e-12);
    assert_eq!(apc.target_number, 5.4);
}
