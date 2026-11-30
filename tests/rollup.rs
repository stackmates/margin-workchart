//! Place and service roll-ups reconcile to the practice totals at every level,
//! slices drill down without losing money, and the capability bridge flags
//! appointments booked to someone not able to deliver the service.

use margin_workchart::rollup::{cube, FlagReason, PlaceLevel, ServiceLevel, Slice, CAPABLE_LEVEL};
use margin_workchart::{project_root, run_example};

fn report() -> margin_workchart::Report {
    run_example(&project_root()).expect("example pipeline")
}

#[test]
fn every_level_pair_reconciles_to_practice_totals() {
    let r = report();
    let k = &r.analysis.kpis;
    for p in PlaceLevel::ALL {
        for s in ServiceLevel::ALL {
            let c = cube(&r.star, p, s, &Slice::default());
            let rev: i64 = c.rows.iter().map(|x| x.revenue_cents).sum();
            let lab: i64 = c.rows.iter().map(|x| x.labour_cost_cents).sum();
            let unc: i64 = c.rows.iter().map(|x| x.uncharged_completed).sum();
            assert_eq!(rev, k.revenue_cents, "{p:?} x {s:?} revenue");
            assert_eq!(lab, k.labour_cost_cents, "{p:?} x {s:?} labour");
            assert_eq!(unc, k.uncharged_completed, "{p:?} x {s:?} uncharged");
            assert_eq!(c.total.revenue_cents, k.revenue_cents);
            assert_eq!(c.total.booked, r.star.fact_appointment.len() as i64);
        }
    }
}

#[test]
fn example_has_two_countries_and_three_sites_and_nothing_unassigned() {
    let r = report();
    let countries = cube(&r.star, PlaceLevel::Country, ServiceLevel::All, &Slice::default());
    let names: Vec<_> = countries.rows.iter().map(|x| x.place.as_str()).collect();
    assert_eq!(names, vec!["Australia", "New Zealand"]);
    let sites = cube(&r.star, PlaceLevel::Site, ServiceLevel::All, &Slice::default());
    assert_eq!(sites.rows.len(), 3);
    assert!(sites.rows.iter().all(|x| x.place != "Unassigned"));
    let svc = cube(&r.star, PlaceLevel::Country, ServiceLevel::Domain, &Slice::default());
    assert!(svc.rows.iter().all(|x| x.service != "Unclassified"));
}

#[test]
fn slicing_a_parent_and_drilling_down_keeps_its_money() {
    let r = report();
    let regions = cube(&r.star, PlaceLevel::Region, ServiceLevel::Domain, &Slice::default());
    for row in &regions.rows {
        let drill = cube(
            &r.star,
            PlaceLevel::Practitioner,
            ServiceLevel::Service,
            &Slice {
                place: Some((PlaceLevel::Region, row.place.clone())),
                service: Some((ServiceLevel::Domain, row.service.clone())),
            },
        );
        assert_eq!(drill.total.revenue_cents, row.revenue_cents, "{} / {}", row.place, row.service);
        assert_eq!(drill.total.labour_cost_cents, row.labour_cost_cents);
        assert_eq!(drill.total.booked, row.booked);
    }
}

#[test]
fn appointment_site_overrides_practitioner_home_site() {
    let r = report();
    let tom_at_ponsonby = r
        .star
        .fact_appointment
        .iter()
        .filter(|a| a.practitioner_key.starts_with("Tom Chen") && a.site_key.starts_with("Ponsonby"))
        .count();
    assert_eq!(tom_at_ponsonby, 2, "two cover sessions away from his home site");
}

#[test]
fn capability_flags_only_bookings_below_level_or_unrecorded() {
    let r = report();
    let cap = &r.capability;
    assert!(cap.recorded);
    assert_eq!(cap.capable_level, CAPABLE_LEVEL);
    assert!(!cap.flags.is_empty());
    for f in &cap.flags {
        assert_ne!(f.status, "cancelled");
        match f.reason {
            FlagReason::BelowLevel => assert!(f.level.unwrap() < CAPABLE_LEVEL),
            FlagReason::NotRecorded => assert!(f.level.is_none()),
        }
    }
    // Example: Tom Chen is recorded at level 2 for orthotic prescription.
    assert!(cap.flags.iter().any(|f| f.practitioner_key.starts_with("Tom Chen")
        && f.service_key.starts_with("Orthotics")
        && f.reason == FlagReason::BelowLevel));
    let c = cube(&r.star, PlaceLevel::Country, ServiceLevel::All, &Slice::default());
    assert_eq!(c.total.capability_flags, cap.flags.len() as i64);
}

#[test]
fn missing_taxonomy_files_fall_back_to_unassigned_without_failing() {
    use margin_workchart::{ingest, star};
    let root = project_root();
    let raw = ingest::load_dir(&root.join("data/example/raw")).unwrap();
    let fees = ingest::load_fees(&root.join("data/example/ref/service_fees.csv")).unwrap();
    let mut s = star::build(&raw, &fees, margin_workchart::as_of_default());
    star::apply_taxonomies(&mut s, None, None, None);
    let c = cube(&s, PlaceLevel::Country, ServiceLevel::Domain, &Slice::default());
    assert!(c.rows.iter().all(|x| x.place == "Unassigned" && x.service == "Unclassified"));
    assert!(!margin_workchart::rollup::capability(&s).recorded);
}
