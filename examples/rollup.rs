//! Print the example practice rolled up by place and service: `cargo run --example rollup -- region domain`.
use margin_workchart::parse::fmt_nzd;
use margin_workchart::rollup::{cube, PlaceLevel, ServiceLevel, Slice};
use margin_workchart::{project_root, run_example};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = args.get(1).and_then(|s| PlaceLevel::parse(s)).unwrap_or(PlaceLevel::Region);
    let s = args.get(2).and_then(|s| ServiceLevel::parse(s)).unwrap_or(ServiceLevel::Domain);
    let r = run_example(&project_root()).expect("example");
    let c = cube(&r.star, p, s, &Slice::default());
    println!("{:<34} {:<34} {:>12} {:>12} {:>12} {:>6} {:>6}", p.as_str(), s.as_str(), "revenue", "labour", "contrib", "unchg", "flags");
    for x in c.rows.iter().chain(std::iter::once(&c.total)) {
        println!("{:<34} {:<34} {:>12} {:>12} {:>12} {:>6} {:>6}", x.place, x.service, fmt_nzd(x.revenue_cents), fmt_nzd(x.labour_cost_cents), fmt_nzd(x.contribution_cents), x.uncharged_completed, x.capability_flags);
    }
    for f in &r.capability.flags {
        println!("flag {} {} {} {:?} {:?}", f.appt_id, f.practitioner_key, f.service_key, f.level, f.reason);
    }
}
