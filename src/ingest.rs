//! Raw layer: every extract stays text. Cleaning starts in normalise, not here.
//! Board: OLTP sources (Gensolve-like appointments and charges, Xero invoices) land as-is
//! (2807:853 BETTER PRACTICE OLTP MASTER SCHEMA; 482:1915 Xero Dashboard).

use crate::error::{Error, Result};
use csv::ReaderBuilder;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct RawTable {
    pub name: String,
    pub source_file: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub hashes: Vec<String>,
}

pub struct RawBundle {
    pub tables: HashMap<String, RawTable>,
}

impl RawTable {
    pub fn get(&self, row: usize, col: &str) -> String {
        self.headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case(col))
            .and_then(|i| self.rows[row].get(i).cloned())
            .unwrap_or_default()
    }
}

/// Read a CSV as all text, no type inference — the as-is layer.
pub fn read_csv_as_text(path: &Path, name: &str) -> Result<RawTable> {
    let file = File::open(path)?;
    let mut rdr = ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::None)
        .from_reader(file);
    let headers: Vec<String> = rdr.headers()?.iter().map(|s| s.to_string()).collect();
    let width = headers.len();
    let mut rows = Vec::new();
    let mut hashes = Vec::new();
    for rec in rdr.records() {
        let rec = rec?;
        let mut row: Vec<String> = rec.iter().map(|s| s.to_string()).collect();
        row.resize(width, String::new());
        let mut hasher = Sha256::new();
        hasher.update(name.as_bytes());
        for v in &row {
            hasher.update(b"|");
            hasher.update(v.as_bytes());
        }
        hashes.push(hex::encode(hasher.finalize()));
        rows.push(row);
    }
    Ok(RawTable {
        name: name.to_string(),
        source_file: path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        headers,
        rows,
        hashes,
    })
}

pub fn load_dir(dir: &Path) -> Result<RawBundle> {
    let mut tables = HashMap::new();
    let expected = [
        ("appointments", "appointments_export.csv"),
        ("charges", "charges_export.csv"),
        ("clients", "clients.csv"),
        ("practitioners", "practitioners.csv"),
        ("conditions", "conditions.csv"),
        ("invoices", "xero_invoices.csv"),
    ];
    for (name, file) in expected {
        let path = dir.join(file);
        if !path.exists() {
            return Err(Error::Msg(format!(
                "missing extract {file} in {}",
                dir.display()
            )));
        }
        tables.insert(name.to_string(), read_csv_as_text(&path, name)?);
    }
    Ok(RawBundle { tables })
}

pub fn load_fees(path: &Path) -> Result<HashMap<String, i64>> {
    let table = read_csv_as_text(path, "service_fees")?;
    let mut map = HashMap::new();
    for r in 0..table.rows.len() {
        let service = table.get(r, "service");
        let fee = crate::parse::money_cents(&table.get(r, "standard_fee")).unwrap_or(0);
        map.insert(service, fee);
    }
    Ok(map)
}

/// Read an optional CSV (a reference table or a practice-maintained table) if it exists.
pub fn load_optional(path: &Path, name: &str) -> Result<Option<RawTable>> {
    if path.exists() {
        Ok(Some(read_csv_as_text(path, name)?))
    } else {
        Ok(None)
    }
}
