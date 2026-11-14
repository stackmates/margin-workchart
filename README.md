# margin-workchart (Rust)

**A Better Practice decisions dashboard.** The landing page shows one key insight from each of four types — operational (pain, what needs action now), analytical (diagnosis, why), tactical (plan, is the fix on track), and strategic (goal, outcome vs what was set in advance). Each insight opens its full dashboard. Each of those four has two perspectives, switched with `?view=client` or `?view=business`: a client treatment-journey view (ACL-style, per person) and a business view (the same loop applied to friction where margin leaks, ranked by derived loss). The same four review checks run at both scales.

**Ingest a clinic’s operational extracts as they arrive, map them into the Better Practice OLAP star, and name the single highest-leverage change that would improve profitability.**

This is a local tool with a web front end. It is not a customer engagement and is not connected to a live Gensolve or Xero system. The bundled practice is a **synthetic example** — Harbour Physio (EXAMPLE) — and is not a real clinic.

It is modelled on the [better-practice-analysis](https://www.figma.com/board/XuJ11nhurRFA6eXynHn5fa/better-practice-analysis) FigJam board (read-only). The board-to-model map, with node ids, is in [docs/board-model.md](docs/board-model.md).

This repository is the clinic workchart. An earlier Python print-shop prototype is a separate local tree and is not included here.

## What it does

1. **Gather data as-is.** Practice and accounting CSVs land as text: mixed appointment numbers, mixed status spellings, money with and without `$`. The `csv` crate reads the raw layer as text, with no type coercion. Each row keeps a hash. (Polars 0.46 was considered; it pulls crates that need rustc 1.88, and this project targets 1.85, so the raw layer stays on the `csv` crate.)
2. **Normalise.** Types, keys, dates, money, and appointment status (`Completed`, `COMPLETE`, `DNA`, `Did Not Arrive`, and so on).
3. **Star schema** — the board’s Better Practice OLAP schema (2807:852): contacts, practitioners, services, conditions, appointments, charges, invoices.
4. **Work-chart analysis.** The appointment flow Booked → Attended → Charged → Discharged, with drop-offs at the board’s red flags (DNA, uncharged completed visits, incomplete exams, open conditions). KPIs follow the dashboard functions (finance, marketing, quality, operations). Four levers are scored; the run keeps the single highest as an **intent**, a suggested **commitment**, and an **outcome** metric for the next run.

## Run

Rust 1.85. Dependencies are pinned to releases that build on 1.85. From this directory:

```bash
# tests
cargo test

# command line: prints the priority and writes outputs/priority.md
cargo run --bin mw

# web front end (axum): landing + four dashboards, two perspectives
cargo run --bin web
# then open http://127.0.0.1:8787
#   /                 landing: one insight per type, client and business
#   /operational      pain, red flags, flow          ?view=client|business
#   /analytical       diagnosis, friction ranked     ?view=client|business
#   /tactical         plans, milestones, followed?   ?view=client|business
#   /strategic        KPIs, outcomes, four-check rates
#   /about            pipeline and data-source notes
# MW_ADDR=127.0.0.1:8787 to change the bind address
```

Expected on the bundled example: the top lever is **raise a service charge on every completed appointment** (board 482:1835). The exact dollar figure is an upper bound on synthetic data, printed by the CLI and shown on the web page. It is not a commercial result.

SQL models for the same pipeline, written so they can run on DuckDB locally and on Snowflake (raw layer is `COPY INTO` VARCHAR; later views use `rank()` rather than Snowflake-only `QUALIFY`), live in `models/`.

## Layout

```text
src/                  Rust engine (ingest, star, analyse) and bins (mw, web)
data/example/raw/     messy SYNTHETIC clinic extracts
data/example/ref/     standard service fees
models/               Snowflake-portable SQL (documentation of the same pipeline)
docs/board-model.md   board node → model map
docs/screenshot-*.png local web UI on the synthetic Harbour Physio example
tests/                pipeline, KPI, pathway and friction tests
```

## Limits

- Example data only. Do not cite these figures as a clinic or Dreamineering result.
- Recoverable dollars are ceilings (waste to zero, or a stated 50% for DNA and incomplete exams).
- Debt over 30 days is cash collection of already-recognised charges, ranked for comparison.
- Average saturation is only proxied (labour as a share of revenue), because the example has no rostered-hours extract (board 482:1701).

## Licence

MIT. See [LICENSE](LICENSE).
