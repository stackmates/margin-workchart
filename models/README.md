# SQL models (DuckDB locally, Snowflake in a warehouse)

These files document the same pipeline the Rust engine runs. The raw layer keeps every column as text. Cleaning starts at normalise.

- `01_raw/` — DuckDB `read_csv(..., all_varchar = true)`. On Snowflake, `COPY INTO` VARCHAR tables from a stage (`snowflake/01_raw_from_stage.sql`).
- `02_normalize/` — date, money, id, and status parsers. DuckDB macros; Snowflake equivalents are noted in `00_helpers.sql`.
- `03_star/` — Better Practice OLAP schema from the board (nodes 2807:852 and 1024:940): contacts, practitioners, services, conditions, appointments, charges, invoices, date.
- `04_workchart/` — appointment flow Booked → Attended → Charged → Discharged, four levers, and `wc_priority` (the single highest recoverable amount). Ranked with `rank() OVER` and `WHERE lever_rank = 1` so the same SQL runs on DuckDB and Snowflake (no `QUALIFY`).

The Rust crate is the executable engine. These models are the portable, warehouse-shaped description of that engine.
