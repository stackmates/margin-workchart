//! Better Practice OLAP schema (board 2807:852 / 1024:940).
//! Facts and dimensions follow the OLTP entities on the board:
//! Contacts, Service & Class Appts, Conditions & Contracts, Charges, Accounting (2807:856–860).

use crate::ingest::{RawBundle, RawTable};
use crate::parse::{messy_date, money_cents, normal_id, normal_status};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct DimClient {
    pub client_key: String,
    pub name: String,
    pub sex: String,
    pub referral_source: String,
    pub why_choose_us: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DimPractitioner {
    pub practitioner_key: String,
    pub name: String,
    pub role: String,
    pub discipline: String,
    pub hourly_cost_cents: i64,
    /// Site the practitioner normally works from (practitioners.csv "Home Site").
    pub home_site: String,
}

/// Place hierarchy: site -> town -> region -> country (ref/sites.csv).
#[derive(Debug, Clone, Serialize)]
pub struct DimSite {
    pub site_key: String,
    pub town: String,
    pub region: String,
    pub country: String,
}

/// Bridge: what each practitioner is able to deliver, on the META - SKILLS 0-6 scale
/// (practitioner_skills.csv). Level >= `crate::rollup::CAPABLE_LEVEL` counts as capable.
#[derive(Debug, Clone, Serialize)]
pub struct PractitionerSkill {
    pub practitioner_key: String,
    pub service_key: String,
    pub level: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DimService {
    pub service_key: String,
    pub name: String,
    pub channel: String,
    pub standard_fee_cents: i64,
    /// Service hierarchy: service -> modality -> domain (ref/service_taxonomy.csv).
    pub modality: String,
    pub domain: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DimCondition {
    pub condition_key: String,
    pub client_key: String,
    pub name: String,
    pub started_on: Option<NaiveDate>,
    pub discharged: bool,
    pub discharged_on: Option<NaiveDate>,
    pub goal: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FactAppointment {
    pub appt_id: String,
    pub client_key: String,
    pub practitioner_key: String,
    pub service_key: String,
    /// Site the appointment was delivered at ("Site" column, else the practitioner's home site).
    pub site_key: String,
    pub condition_key: String,
    pub date: Option<NaiveDate>,
    pub status: String,
    pub raw_status: String,
    pub minutes: i64,
    pub booked_how: String,
    pub charged: bool,
    pub labour_cost_cents: i64,
    pub expected_fee_cents: i64,
    pub notes: String,
    pub source_file: String,
    pub row_hash: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FactCharge {
    pub charge_id: String,
    pub appt_id: String,
    pub client_key: String,
    pub service_key: String,
    pub amount_cents: i64,
    pub date: Option<NaiveDate>,
    pub contract: String,
    pub source_file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FactInvoice {
    pub invoice_id: String,
    pub client_key: String,
    pub raised_on: Option<NaiveDate>,
    pub amount_cents: i64,
    pub paid_on: Option<NaiveDate>,
    pub status: String,
    pub days_outstanding: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Star {
    pub dim_client: Vec<DimClient>,
    pub dim_practitioner: Vec<DimPractitioner>,
    pub dim_service: Vec<DimService>,
    pub dim_condition: Vec<DimCondition>,
    pub fact_appointment: Vec<FactAppointment>,
    pub fact_charge: Vec<FactCharge>,
    pub fact_invoice: Vec<FactInvoice>,
    pub dim_site: Vec<DimSite>,
    pub bridge_practitioner_service: Vec<PractitionerSkill>,
}

fn col(t: &RawTable, r: usize, names: &[&str]) -> String {
    for n in names {
        let v = t.get(r, n);
        if !v.trim().is_empty() || t.headers.iter().any(|h| h.eq_ignore_ascii_case(n)) {
            // return even if empty if the column exists; try next only if missing
            if t.headers.iter().any(|h| h.eq_ignore_ascii_case(n)) {
                return v.trim().to_string();
            }
        }
    }
    String::new()
}

pub fn build(raw: &RawBundle, fees: &HashMap<String, i64>, as_of: NaiveDate) -> Star {
    let clients_t = &raw.tables["clients"];
    let pract_t = &raw.tables["practitioners"];
    let cond_t = &raw.tables["conditions"];
    let appt_t = &raw.tables["appointments"];
    let chg_t = &raw.tables["charges"];
    let inv_t = &raw.tables["invoices"];

    let dim_client: Vec<DimClient> = (0..clients_t.rows.len())
        .map(|r| DimClient {
            client_key: col(clients_t, r, &["Client Code"]),
            name: col(clients_t, r, &["Client Name"]),
            sex: col(clients_t, r, &["Sex"]),
            referral_source: col(clients_t, r, &["Referral Source"]),
            why_choose_us: col(clients_t, r, &["Why Choose Us"]),
        })
        .collect();

    let dim_practitioner: Vec<DimPractitioner> = (0..pract_t.rows.len())
        .map(|r| {
            let name = col(pract_t, r, &["Staff Name"]);
            DimPractitioner {
                practitioner_key: name.clone(),
                name,
                role: col(pract_t, r, &["Role"]),
                discipline: col(pract_t, r, &["Discipline"]),
                hourly_cost_cents: money_cents(&col(pract_t, r, &["Hourly Cost NZD"])).unwrap_or(0),
                home_site: col(pract_t, r, &["Home Site", "Site", "Location"]),
            }
        })
        .collect();
    let pract_cost: HashMap<String, i64> = dim_practitioner
        .iter()
        .map(|p| (p.practitioner_key.clone(), p.hourly_cost_cents))
        .collect();
    let pract_home: HashMap<String, String> = dim_practitioner
        .iter()
        .map(|p| (p.practitioner_key.clone(), p.home_site.clone()))
        .collect();

    let dim_condition: Vec<DimCondition> = (0..cond_t.rows.len())
        .map(|r| {
            let discharged = col(cond_t, r, &["Discharged"]).eq_ignore_ascii_case("yes");
            DimCondition {
                condition_key: col(cond_t, r, &["Condition #"]),
                client_key: col(cond_t, r, &["Client Code"]),
                name: col(cond_t, r, &["Condition"]),
                started_on: messy_date(&col(cond_t, r, &["Start"])),
                discharged,
                discharged_on: messy_date(&col(cond_t, r, &["Discharge Date"])),
                goal: col(cond_t, r, &["Goal"]),
            }
        })
        .collect();

    let mut dim_service_map: HashMap<String, DimService> = HashMap::new();
    for (name, fee) in fees {
        let channel = if name.to_ascii_lowercase().contains("pilates") {
            "Class"
        } else if name.to_ascii_lowercase().contains("product") {
            "Product"
        } else {
            "Service"
        };
        dim_service_map.insert(
            name.clone(),
            DimService {
                service_key: name.clone(),
                name: name.clone(),
                channel: channel.into(),
                standard_fee_cents: *fee,
                modality: UNCLASSIFIED.into(),
                domain: UNCLASSIFIED.into(),
            },
        );
    }

    let fact_charge: Vec<FactCharge> = (0..chg_t.rows.len())
        .map(|r| FactCharge {
            charge_id: col(chg_t, r, &["Charge #"]),
            appt_id: normal_id(&col(chg_t, r, &["Appt Ref"])),
            client_key: col(chg_t, r, &["Client Code"]),
            service_key: col(chg_t, r, &["Service"]),
            amount_cents: money_cents(&col(chg_t, r, &["Amount"])).unwrap_or(0),
            date: messy_date(&col(chg_t, r, &["Date"])),
            contract: col(chg_t, r, &["Contract"]),
            source_file: chg_t.source_file.clone(),
        })
        .collect();
    let charged_appts: std::collections::HashSet<String> =
        fact_charge.iter().map(|c| c.appt_id.clone()).collect();

    for r in 0..appt_t.rows.len() {
        let service = col(appt_t, r, &["Service"]);
        let fee = fees.get(&service).copied().unwrap_or(0);
        dim_service_map.entry(service.clone()).or_insert(DimService {
            service_key: service.clone(),
            name: service,
            channel: "Service".into(),
            standard_fee_cents: fee,
            modality: UNCLASSIFIED.into(),
            domain: UNCLASSIFIED.into(),
        });
    }

    let fact_appointment: Vec<FactAppointment> = (0..appt_t.rows.len())
        .map(|r| {
            let appt_id = normal_id(&col(appt_t, r, &["Appt #"]));
            let service = col(appt_t, r, &["Service"]);
            let pract = col(appt_t, r, &["Practitioner"]);
            let minutes: i64 = col(appt_t, r, &["Minutes"]).parse().unwrap_or(0);
            let hourly = pract_cost.get(&pract).copied().unwrap_or(0);
            let labour = hourly * minutes / 60;
            let fee = fees.get(&service).copied().unwrap_or(0);
            let site = col(appt_t, r, &["Site", "Location", "Clinic"]);
            let site_key = if !site.is_empty() {
                site
            } else {
                pract_home.get(&pract).cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| UNASSIGNED.into())
            };
            FactAppointment {
                appt_id: appt_id.clone(),
                client_key: col(appt_t, r, &["Client Code"]),
                practitioner_key: pract,
                service_key: service,
                site_key,
                condition_key: col(appt_t, r, &["Condition #"]),
                date: messy_date(&col(appt_t, r, &["Date"])),
                status: normal_status(&col(appt_t, r, &["Status"])).to_string(),
                raw_status: col(appt_t, r, &["Status"]),
                minutes,
                booked_how: col(appt_t, r, &["Booked How"]),
                charged: charged_appts.contains(&appt_id),
                labour_cost_cents: labour,
                expected_fee_cents: fee,
                notes: col(appt_t, r, &["Notes"]),
                source_file: appt_t.source_file.clone(),
                row_hash: appt_t.hashes.get(r).cloned().unwrap_or_default(),
            }
        })
        .collect();

    let fact_invoice: Vec<FactInvoice> = (0..inv_t.rows.len())
        .map(|r| {
            let raised = messy_date(&col(inv_t, r, &["Date Raised"]));
            let paid = messy_date(&col(inv_t, r, &["Paid On"]));
            let status = col(inv_t, r, &["Status"]);
            let days = if status.eq_ignore_ascii_case("paid") {
                None
            } else {
                raised.map(|d| (as_of - d).num_days())
            };
            FactInvoice {
                invoice_id: col(inv_t, r, &["Inv No"]),
                client_key: col(inv_t, r, &["Client Code"]),
                raised_on: raised,
                amount_cents: money_cents(&col(inv_t, r, &["Amount (ex GST)"])).unwrap_or(0),
                paid_on: paid,
                status,
                days_outstanding: days,
            }
        })
        .collect();

    let mut dim_service: Vec<DimService> = dim_service_map.into_values().collect();
    dim_service.sort_by(|a, b| a.name.cmp(&b.name));

    Star {
        dim_client,
        dim_practitioner,
        dim_service,
        dim_condition,
        fact_appointment,
        fact_charge,
        fact_invoice,
        dim_site: Vec::new(),
        bridge_practitioner_service: Vec::new(),
    }
}

/// Label for a site, town, region or country that the extracts do not name.
pub const UNASSIGNED: &str = "Unassigned";
/// Label for a service with no modality or domain in ref/service_taxonomy.csv.
pub const UNCLASSIFIED: &str = "Unclassified";

/// Attach the two roll-up taxonomies and the capability bridge to a built star.
/// Every table is optional: a clinic without them still runs, rolled up to "Unassigned" /
/// "Unclassified", and with no capability check.
pub fn apply_taxonomies(
    star: &mut Star,
    sites: Option<&RawTable>,
    services: Option<&RawTable>,
    skills: Option<&RawTable>,
) {
    if let Some(t) = sites {
        let mut seen = std::collections::HashSet::new();
        for r in 0..t.rows.len() {
            let site_key = col(t, r, &["site"]);
            if site_key.is_empty() || !seen.insert(site_key.clone()) {
                continue;
            }
            let or_un = |v: String| if v.is_empty() { UNASSIGNED.to_string() } else { v };
            star.dim_site.push(DimSite {
                site_key,
                town: or_un(col(t, r, &["town"])),
                region: or_un(col(t, r, &["region"])),
                country: or_un(col(t, r, &["country"])),
            });
        }
    }
    if let Some(t) = services {
        let map: HashMap<String, (String, String)> = (0..t.rows.len())
            .map(|r| {
                (
                    col(t, r, &["service"]).to_ascii_lowercase(),
                    (col(t, r, &["modality"]), col(t, r, &["domain"])),
                )
            })
            .collect();
        for s in &mut star.dim_service {
            if let Some((m, d)) = map.get(&s.service_key.to_ascii_lowercase()) {
                if !m.is_empty() {
                    s.modality = m.clone();
                }
                if !d.is_empty() {
                    s.domain = d.clone();
                }
            }
        }
    }
    if let Some(t) = skills {
        star.bridge_practitioner_service = (0..t.rows.len())
            .filter_map(|r| {
                let level: i64 = col(t, r, &["Level"]).parse().ok()?;
                Some(PractitionerSkill {
                    practitioner_key: col(t, r, &["Staff Name", "Practitioner"]),
                    service_key: col(t, r, &["Service"]),
                    level: level.clamp(0, 6),
                })
            })
            .collect();
    }
}
