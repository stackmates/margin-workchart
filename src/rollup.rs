//! Roll-ups by two taxonomies, the way a multi-site practice reads its numbers
//! (Gensolve-style KPI analysis):
//!
//! - **Place:** country -> region -> town -> site -> practitioner.
//! - **Service:** domain -> modality -> service.
//!
//! Any level of one can be crossed with any level of the other, and either can be
//! sliced to one member and drilled one level down. Every cube reconciles: the sum of
//! its rows equals the practice totals in `analyze::Kpis` (revenue and labour).
//!
//! Capability: the practitioner x service bridge (META - SKILLS 0-6) flags any
//! appointment booked to someone not recorded as able to deliver that service.

use crate::star::{Star, UNASSIGNED, UNCLASSIFIED};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// META - SKILLS scale: 3 and above counts as able to deliver the service unsupervised.
pub const CAPABLE_LEVEL: i64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PlaceLevel {
    Country,
    Region,
    Town,
    Site,
    Practitioner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ServiceLevel {
    All,
    Domain,
    Modality,
    Service,
}

impl PlaceLevel {
    pub const ALL: [PlaceLevel; 5] = [
        PlaceLevel::Country,
        PlaceLevel::Region,
        PlaceLevel::Town,
        PlaceLevel::Site,
        PlaceLevel::Practitioner,
    ];
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "country" => PlaceLevel::Country,
            "region" => PlaceLevel::Region,
            "town" => PlaceLevel::Town,
            "site" => PlaceLevel::Site,
            "practitioner" | "provider" => PlaceLevel::Practitioner,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            PlaceLevel::Country => "country",
            PlaceLevel::Region => "region",
            PlaceLevel::Town => "town",
            PlaceLevel::Site => "site",
            PlaceLevel::Practitioner => "practitioner",
        }
    }
    pub fn below(self) -> Option<Self> {
        let i = Self::ALL.iter().position(|l| *l == self)?;
        Self::ALL.get(i + 1).copied()
    }
}

impl ServiceLevel {
    pub const ALL: [ServiceLevel; 4] = [
        ServiceLevel::All,
        ServiceLevel::Domain,
        ServiceLevel::Modality,
        ServiceLevel::Service,
    ];
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "all" => ServiceLevel::All,
            "domain" => ServiceLevel::Domain,
            "modality" => ServiceLevel::Modality,
            "service" => ServiceLevel::Service,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            ServiceLevel::All => "all",
            ServiceLevel::Domain => "domain",
            ServiceLevel::Modality => "modality",
            ServiceLevel::Service => "service",
        }
    }
    pub fn below(self) -> Option<Self> {
        let i = Self::ALL.iter().position(|l| *l == self)?;
        Self::ALL.get(i + 1).copied()
    }
}

/// Keep only rows whose place and/or service at a given level equals a value.
#[derive(Debug, Clone, Default)]
pub struct Slice {
    pub place: Option<(PlaceLevel, String)>,
    pub service: Option<(ServiceLevel, String)>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct CubeRow {
    pub place: String,
    pub service: String,
    pub revenue_cents: i64,
    pub labour_cost_cents: i64,
    pub contribution_cents: i64,
    pub booked: i64,
    pub completed: i64,
    pub uncharged_completed: i64,
    /// Standard fee of completed appointments that were never charged.
    pub uncharged_fee_cents: i64,
    pub dna: i64,
    pub capability_flags: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Cube {
    pub place_level: PlaceLevel,
    pub service_level: ServiceLevel,
    pub rows: Vec<CubeRow>,
    pub total: CubeRow,
}

/// Where one appointment (or a charge through its appointment) sits in both hierarchies.
#[derive(Debug, Clone)]
struct Coords {
    country: String,
    region: String,
    town: String,
    site: String,
    practitioner: String,
    domain: String,
    modality: String,
    service: String,
}

impl Coords {
    fn place(&self, l: PlaceLevel) -> &str {
        match l {
            PlaceLevel::Country => &self.country,
            PlaceLevel::Region => &self.region,
            PlaceLevel::Town => &self.town,
            PlaceLevel::Site => &self.site,
            PlaceLevel::Practitioner => &self.practitioner,
        }
    }
    fn service(&self, l: ServiceLevel) -> &str {
        match l {
            ServiceLevel::All => "All services",
            ServiceLevel::Domain => &self.domain,
            ServiceLevel::Modality => &self.modality,
            ServiceLevel::Service => &self.service,
        }
    }
    fn in_slice(&self, s: &Slice) -> bool {
        s.place.as_ref().map_or(true, |(l, v)| self.place(*l) == v)
            && s.service.as_ref().map_or(true, |(l, v)| self.service(*l) == v)
    }
}

struct Resolver<'a> {
    sites: HashMap<&'a str, (&'a str, &'a str, &'a str)>,
    services: HashMap<String, (&'a str, &'a str)>,
}

impl<'a> Resolver<'a> {
    fn new(star: &'a Star) -> Self {
        Resolver {
            sites: star
                .dim_site
                .iter()
                .map(|s| (s.site_key.as_str(), (s.town.as_str(), s.region.as_str(), s.country.as_str())))
                .collect(),
            services: star
                .dim_service
                .iter()
                .map(|s| (s.service_key.to_ascii_lowercase(), (s.modality.as_str(), s.domain.as_str())))
                .collect(),
        }
    }
    fn coords(&self, site: &str, practitioner: &str, service: &str) -> Coords {
        let (town, region, country) = self
            .sites
            .get(site)
            .copied()
            .unwrap_or((UNASSIGNED, UNASSIGNED, UNASSIGNED));
        let (modality, domain) = self
            .services
            .get(&service.to_ascii_lowercase())
            .copied()
            .unwrap_or((UNCLASSIFIED, UNCLASSIFIED));
        let or_un = |v: &str, d: &str| if v.trim().is_empty() { d.to_string() } else { v.to_string() };
        Coords {
            country: country.into(),
            region: region.into(),
            town: town.into(),
            site: or_un(site, UNASSIGNED),
            practitioner: or_un(practitioner, UNASSIGNED),
            domain: domain.into(),
            modality: modality.into(),
            service: or_un(service, UNCLASSIFIED),
        }
    }
}

/// Cross one place level with one service level, optionally sliced.
pub fn cube(star: &Star, place_level: PlaceLevel, service_level: ServiceLevel, slice: &Slice) -> Cube {
    let res = Resolver::new(star);
    let flags: std::collections::HashSet<String> =
        capability_flags(star).into_iter().map(|f| f.appt_id).collect();

    let mut acc: BTreeMap<(String, String), CubeRow> = BTreeMap::new();
    let mut appt_coords: HashMap<&str, Coords> = HashMap::new();

    for a in &star.fact_appointment {
        let c = res.coords(&a.site_key, &a.practitioner_key, &a.service_key);
        appt_coords.insert(a.appt_id.as_str(), c.clone());
        if !c.in_slice(slice) {
            continue;
        }
        let key = (c.place(place_level).to_string(), c.service(service_level).to_string());
        let row = acc.entry(key).or_default();
        row.booked += 1;
        row.labour_cost_cents += a.labour_cost_cents;
        match a.status.as_str() {
            "completed" => {
                row.completed += 1;
                if !a.charged {
                    row.uncharged_completed += 1;
                    row.uncharged_fee_cents += a.expected_fee_cents;
                }
            }
            "dna" => row.dna += 1,
            _ => {}
        }
        if flags.contains(&a.appt_id) {
            row.capability_flags += 1;
        }
    }

    for ch in &star.fact_charge {
        // A charge sits where its appointment was delivered; its own service wins
        // (a product sold in a physio appointment rolls up under Products).
        let c = match appt_coords.get(ch.appt_id.as_str()) {
            Some(ac) => res.coords(&ac.site, &ac.practitioner, &ch.service_key),
            None => res.coords("", "", &ch.service_key),
        };
        if !c.in_slice(slice) {
            continue;
        }
        let key = (c.place(place_level).to_string(), c.service(service_level).to_string());
        acc.entry(key).or_default().revenue_cents += ch.amount_cents;
    }

    let mut total = CubeRow {
        place: "Total".into(),
        service: "Total".into(),
        ..Default::default()
    };
    let rows: Vec<CubeRow> = acc
        .into_iter()
        .map(|((place, service), mut r)| {
            r.place = place;
            r.service = service;
            r.contribution_cents = r.revenue_cents - r.labour_cost_cents;
            total.revenue_cents += r.revenue_cents;
            total.labour_cost_cents += r.labour_cost_cents;
            total.booked += r.booked;
            total.completed += r.completed;
            total.uncharged_completed += r.uncharged_completed;
            total.uncharged_fee_cents += r.uncharged_fee_cents;
            total.dna += r.dna;
            total.capability_flags += r.capability_flags;
            r
        })
        .collect();
    total.contribution_cents = total.revenue_cents - total.labour_cost_cents;
    Cube {
        place_level,
        service_level,
        rows,
        total,
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub enum FlagReason {
    /// Skill recorded below `CAPABLE_LEVEL`.
    BelowLevel,
    /// No skill row for this practitioner and service.
    NotRecorded,
}

#[derive(Debug, Clone, Serialize)]
pub struct CapabilityFlag {
    pub appt_id: String,
    pub practitioner_key: String,
    pub service_key: String,
    pub site_key: String,
    pub status: String,
    pub level: Option<i64>,
    pub reason: FlagReason,
}

#[derive(Debug, Clone, Serialize)]
pub struct Capability {
    /// False when no practitioner_skills.csv was supplied: nothing is checked.
    pub recorded: bool,
    pub capable_level: i64,
    pub practitioners: Vec<String>,
    pub services: Vec<String>,
    /// levels[p][s] for practitioners[p] and services[s]; None = not recorded.
    pub levels: Vec<Vec<Option<i64>>>,
    pub flags: Vec<CapabilityFlag>,
}

fn capability_flags(star: &Star) -> Vec<CapabilityFlag> {
    if star.bridge_practitioner_service.is_empty() {
        return Vec::new();
    }
    let lv: HashMap<(String, String), i64> = star
        .bridge_practitioner_service
        .iter()
        .map(|b| ((b.practitioner_key.clone(), b.service_key.to_ascii_lowercase()), b.level))
        .collect();
    star.fact_appointment
        .iter()
        .filter(|a| a.status != "cancelled")
        .filter_map(|a| {
            let level = lv
                .get(&(a.practitioner_key.clone(), a.service_key.to_ascii_lowercase()))
                .copied();
            let reason = match level {
                Some(l) if l >= CAPABLE_LEVEL => return None,
                Some(_) => FlagReason::BelowLevel,
                None => FlagReason::NotRecorded,
            };
            Some(CapabilityFlag {
                appt_id: a.appt_id.clone(),
                practitioner_key: a.practitioner_key.clone(),
                service_key: a.service_key.clone(),
                site_key: a.site_key.clone(),
                status: a.status.clone(),
                level,
                reason,
            })
        })
        .collect()
}

/// Practitioner x service matrix and every appointment that breaks it.
pub fn capability(star: &Star) -> Capability {
    let practitioners: Vec<String> = star
        .dim_practitioner
        .iter()
        .map(|p| p.practitioner_key.clone())
        .collect();
    let services: Vec<String> = star.dim_service.iter().map(|s| s.service_key.clone()).collect();
    let lv: HashMap<(&str, String), i64> = star
        .bridge_practitioner_service
        .iter()
        .map(|b| ((b.practitioner_key.as_str(), b.service_key.to_ascii_lowercase()), b.level))
        .collect();
    let levels = practitioners
        .iter()
        .map(|p| {
            services
                .iter()
                .map(|s| lv.get(&(p.as_str(), s.to_ascii_lowercase())).copied())
                .collect()
        })
        .collect();
    Capability {
        recorded: !star.bridge_practitioner_service.is_empty(),
        capable_level: CAPABLE_LEVEL,
        practitioners,
        services,
        levels,
        flags: capability_flags(star),
    }
}
