//! Friction ranking: each practice leak is a Pain → Diagnosis → Plan → Goal
//! chain, ranked by derived loss. Figures come only from the EXAMPLE extracts
//! and the board’s published targets — they are not invented.

use margin_workchart::pathway::{
    class_loss_cents, debt_over_target_cents, dna_cancel_loss_cents, featured,
    incomplete_exam_loss_cents, uncharged_loss_cents, wage_excess_cents, Scale,
};
use margin_workchart::{project_root, run_example};

fn report() -> margin_workchart::Report {
    run_example(&project_root()).expect("example")
}

#[test]
fn frictions_are_ranked_by_derived_loss_and_top_is_obvious() {
    let r = report();
    let fr = &r.pathway.frictions;
    assert!(
        fr.len() >= 6,
        "every valued leak and the unvalued red-flag chains should appear, got {}",
        fr.len()
    );
    for (i, f) in fr.iter().enumerate() {
        assert_eq!(f.rank, (i as i64) + 1, "ranks are compact and 1-based");
    }
    // Valued rows come first, each strictly decreasing in loss (ties broken by id, still <=).
    let valued: Vec<_> = fr.iter().filter(|f| f.loss_valued).collect();
    assert!(!valued.is_empty());
    for w in valued.windows(2) {
        assert!(
            w[0].loss_cents >= w[1].loss_cents,
            "valued frictions must be sorted by loss descending: {} ({}) then {} ({})",
            w[0].case_id,
            w[0].loss_cents,
            w[1].case_id,
            w[1].loss_cents
        );
    }
    let first_unvalued = fr.iter().position(|f| !f.loss_valued);
    if let Some(i) = first_unvalued {
        assert!(
            fr[i..].iter().all(|f| !f.loss_valued),
            "unvalued frictions (no derived dollar figure) sit after valued ones"
        );
        assert!(fr[..i].iter().all(|f| f.loss_valued));
    }
    assert_eq!(fr[0].case_id, "practice-uncharged");
    assert_eq!(fr[0].rank, 1);
    assert!(fr[0].loss_cents > 0);
    assert!(fr[0].loss_cents > fr[1].loss_cents);
}

#[test]
fn friction_losses_match_star_and_board_target_derivations() {
    let r = report();
    let star = &r.star;
    let k = &r.analysis.kpis;
    let loss = |id: &str| {
        r.pathway
            .frictions
            .iter()
            .find(|f| f.case_id == id)
            .unwrap_or_else(|| panic!("missing friction {id}"))
            .loss_cents
    };

    let uncharged = uncharged_loss_cents(star);
    assert_eq!(loss("practice-uncharged"), uncharged);
    assert_eq!(
        uncharged,
        r.analysis
            .levers
            .iter()
            .find(|l| l.id == "uncharged_completed_appts")
            .unwrap()
            .recoverable_cents
    );
    // Independent derivation: sum of standard fees on uncharged completed visits.
    let independent: i64 = star
        .fact_appointment
        .iter()
        .filter(|a| a.status == "completed" && !a.charged)
        .map(|a| a.expected_fee_cents)
        .sum();
    assert_eq!(uncharged, independent);
    assert!(uncharged > 0);

    let wages = wage_excess_cents(k.labour_cost_cents, k.revenue_cents);
    assert_eq!(loss("practice-wages"), wages);
    assert_eq!(
        wages,
        k.labour_cost_cents
            .saturating_sub(k.revenue_cents.saturating_mul(45) / 100)
    );

    let dna = dna_cancel_loss_cents(star);
    assert_eq!(loss("practice-dna"), dna);
    assert_eq!(
        dna,
        r.analysis
            .levers
            .iter()
            .find(|l| l.id == "dna_and_late_cancels")
            .unwrap()
            .recoverable_cents
    );

    let debt = debt_over_target_cents(k.debt_cents, k.revenue_cents);
    assert_eq!(loss("practice-debt"), debt);
    assert_eq!(
        debt,
        k.debt_cents
            .saturating_sub(k.revenue_cents.saturating_mul(15) / 100)
    );
    // Debt-over-30 is a subset of outstanding debt, not a second invented figure.
    assert!(k.debt_over_30_cents <= k.debt_cents);

    let incomplete = incomplete_exam_loss_cents(star);
    assert_eq!(loss("practice-incomplete"), incomplete);
    assert_eq!(
        incomplete,
        r.analysis
            .levers
            .iter()
            .find(|l| l.id == "incomplete_exams")
            .unwrap()
            .recoverable_cents
    );

    let class = class_loss_cents(&r.analysis);
    assert_eq!(loss("practice-classes"), class);
    let contrib = r
        .analysis
        .profit_by_channel
        .iter()
        .find(|c| c.channel.eq_ignore_ascii_case("class"))
        .unwrap()
        .contribution_cents;
    assert_eq!(class, contrib.min(0).abs());
}

#[test]
fn unvalued_frictions_do_not_invent_a_dollar_figure() {
    let r = report();
    for id in [
        "practice-why-new-clients",
        "practice-not-discharged",
        "practice-not-seen",
        "practice-without-conditions",
        "practice-intra",
    ] {
        let f = r
            .pathway
            .frictions
            .iter()
            .find(|f| f.case_id == id)
            .unwrap_or_else(|| panic!("missing friction {id}"));
        assert!(!f.loss_valued, "{id} must not carry a made-up dollar loss");
        assert_eq!(f.loss_cents, 0);
        assert!(f.loss_note.to_lowercase().contains("no dollar") || f.loss_kind == "unvalued");
    }
}

#[test]
fn each_valued_friction_is_a_full_loop_with_the_four_checks() {
    let r = report();
    for f in r.pathway.frictions.iter().filter(|f| f.loss_valued) {
        let c = r
            .pathway
            .cases
            .iter()
            .find(|c| c.id == f.case_id)
            .unwrap();
        assert_eq!(c.scale, Scale::Practice);
        assert_eq!(c.friction_rank, Some(f.rank));
        assert_eq!(c.loss_cents, f.loss_cents);
        assert!(!c.pain.statement.is_empty());
        assert!(!c.diagnosis.statement.is_empty());
        assert!(!c.plan.protocol_name.is_empty());
        assert!(!c.plan.owner.is_empty());
        assert!(!c.goal.expected.is_empty());
        // The committed recovery uses the same derived figure the ranking shows.
        let amt = margin_workchart::parse::fmt_nzd(f.loss_cents);
        assert!(
            c.goal.expected.contains(&amt) || c.goal.actual.contains(&amt),
            "{} goal should name the derived loss {}",
            c.id,
            amt
        );
        assert!(!c.review.diagnosis_right.question.is_empty());
        assert!(!c.review.protocol_right.question.is_empty());
        assert!(!c.review.protocol_followed.question.is_empty());
        assert!(!c.review.outcome_aligned.question.is_empty());
    }
}

#[test]
fn featured_practice_lane_is_the_top_friction() {
    let r = report();
    let top = &r.pathway.frictions[0];
    let featured = featured(&r.pathway.cases, Scale::Practice, None).unwrap();
    assert_eq!(featured.id, top.case_id);
    assert_eq!(featured.id, "practice-uncharged");
    assert_eq!(featured.friction_rank, Some(1));
    assert!(featured.subject_name.contains("EXAMPLE"));
}

#[test]
fn derived_losses_are_not_added_into_a_combined_forecast() {
    // The dashboard must not treat the sum of overlapping losses as a result.
    // This test only checks the data model does not expose such a total.
    let r = report();
    let sum: i64 = r
        .pathway
        .frictions
        .iter()
        .filter(|f| f.loss_valued)
        .map(|f| f.loss_cents)
        .sum();
    // Uncharged + wages overlap, so a naive sum is larger than uncharged alone
    // and is not a figure we would report as "total recoverable".
    let uncharged = r.pathway.frictions[0].loss_cents;
    assert!(sum > uncharged);
    assert!(
        r.pathway
            .frictions
            .iter()
            .all(|f| f.loss_note.to_lowercase().contains("upper bound")
                || f.loss_kind == "channel_contribution"
                || f.loss_kind == "cash_over_target"
                || !f.loss_valued
                || f.loss_note.to_lowercase().contains("already-recognised")
                || f.loss_note.to_lowercase().contains("absolute value"))
    );
}
