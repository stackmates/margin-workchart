use margin_workchart::pathway::{featured, OutcomeResult, Scale, Verdict};
use margin_workchart::{project_root, run_example};

fn report() -> margin_workchart::Report {
    run_example(&project_root()).expect("example")
}

#[test]
fn same_schema_at_both_scales() {
    let r = report();
    let person = featured(&r.pathway.cases, Scale::Person, Some("person-acl-owen")).unwrap();
    let practice = featured(&r.pathway.cases, Scale::Practice, Some("practice-uncharged")).unwrap();
    assert_eq!(person.scale, Scale::Person);
    assert_eq!(practice.scale, Scale::Practice);
    // Same four stages and the same four checks on both.
    assert!(!person.pain.statement.is_empty());
    assert!(!practice.pain.statement.is_empty());
    assert!(!person.diagnosis.statement.is_empty());
    assert!(!practice.diagnosis.statement.is_empty());
    assert!(!person.plan.protocol_name.is_empty());
    assert!(!practice.plan.protocol_name.is_empty());
    assert!(!person.plan.milestones.is_empty());
    assert!(!practice.plan.milestones.is_empty());
    assert!(!person.goal.expected.is_empty());
    assert!(!practice.goal.expected.is_empty());
    assert_eq!(person.review.diagnosis_right.question, practice.review.diagnosis_right.question);
    assert_eq!(person.review.protocol_right.question, practice.review.protocol_right.question);
    assert_eq!(
        person.review.protocol_followed.question,
        practice.review.protocol_followed.question
    );
    assert_eq!(
        person.review.outcome_aligned.question,
        practice.review.outcome_aligned.question
    );
    assert!(person.subject_name.contains("EXAMPLE"));
    assert!(practice.subject_name.contains("EXAMPLE"));
    assert!(person.title.to_lowercase().contains("acl"));
}

#[test]
fn each_review_check_has_at_least_one_failure_at_each_scale() {
    let r = report();
    let has = |scale: Scale, pred: fn(&margin_workchart::pathway::LoopCase) -> bool| {
        r.pathway.cases.iter().any(|c| c.scale == scale && pred(c))
    };
    for scale in [Scale::Person, Scale::Practice] {
        assert!(
            has(scale, |c| c.review.diagnosis_right.verdict == Verdict::No),
            "need a wrong diagnosis at {:?}",
            scale
        );
        assert!(
            has(scale, |c| c.review.protocol_right.verdict == Verdict::No),
            "need a wrong protocol at {:?}",
            scale
        );
        assert!(
            has(scale, |c| c.review.protocol_followed.verdict == Verdict::No),
            "need an adherence failure at {:?}",
            scale
        );
        assert!(
            has(scale, |c| c.review.outcome_aligned.verdict == Verdict::No
                || c.goal.result == OutcomeResult::Broken),
            "need a broken outcome at {:?}",
            scale
        );
        assert!(
            has(scale, |c| c.review.diagnosis_right.verdict == Verdict::Yes),
            "need a correctly-diagnosed case at {:?}",
            scale
        );
    }
}

#[test]
fn headlines_are_rates_over_the_same_cases() {
    let r = report();
    let h = &r.pathway.headlines;
    assert_eq!(h.cases_n, r.pathway.cases.len() as i64);
    assert!(h.diagnosis_no >= 1);
    assert!(h.protocol_no >= 1);
    assert!(h.outcome_broken >= 1);
    let acc = h.diagnosis_accuracy.unwrap();
    assert!((0.0..=1.0).contains(&acc));
    let expected = h.diagnosis_yes as f64 / (h.diagnosis_yes + h.diagnosis_no) as f64;
    assert!((acc - expected).abs() < 1e-12);
    let fit = h.protocol_fit.unwrap();
    assert!((0.0..=1.0).contains(&fit));
    let adh = h.adherence.unwrap();
    assert!((0.0..=1.0).contains(&adh));
    let out = h.outcome_alignment.unwrap();
    assert!((0.0..=1.0).contains(&out));
    // The example is built so the loop shows breaks — not a perfect 100%.
    assert!(acc < 1.0 && fit < 1.0 && adh < 1.0 && out < 1.0);
}

#[test]
fn all_seven_red_flags_have_cases() {
    let r = report();
    assert_eq!(r.pathway.red_flags.len(), 7);
    for f in &r.pathway.red_flags {
        assert!(
            f.count > 0,
            "red flag {} should be exercised by the EXAMPLE data",
            f.name
        );
        assert_eq!(f.count, f.rows.len() as i64);
    }
}

#[test]
fn acl_and_uncharged_are_the_featured_lanes() {
    let r = report();
    let person = featured(&r.pathway.cases, Scale::Person, None).unwrap();
    let practice = featured(&r.pathway.cases, Scale::Practice, None).unwrap();
    assert_eq!(person.id, "person-acl-owen");
    assert_eq!(practice.id, "practice-uncharged");
    assert_eq!(practice.review.diagnosis_right.verdict, Verdict::Yes);
    assert_eq!(practice.review.protocol_right.verdict, Verdict::Yes);
    assert_eq!(practice.review.protocol_followed.verdict, Verdict::No);
    assert_eq!(practice.goal.result, OutcomeResult::Broken);
    assert!(!practice.diagnosis.evidence_rows.is_empty());
    assert_eq!(
        practice.diagnosis.evidence_rows.len() as i64,
        r.analysis.kpis.uncharged_completed
    );
}

#[test]
fn a_person_case_can_keep_its_goal() {
    let r = report();
    let sam = r.pathway.cases.iter().find(|c| c.id == "person-shoulder-sam").unwrap();
    assert_eq!(sam.review.diagnosis_right.verdict, Verdict::Yes);
    assert_eq!(sam.review.protocol_right.verdict, Verdict::Yes);
    assert_eq!(sam.review.protocol_followed.verdict, Verdict::Yes);
    assert_eq!(sam.goal.result, OutcomeResult::Kept);
    assert_eq!(sam.review.outcome_aligned.verdict, Verdict::Yes);
}
