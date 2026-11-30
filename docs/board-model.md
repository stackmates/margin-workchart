# Board-to-model map

Source: the Better Practice analysis model (13 Nov 2026, NZDT).

The board is a Better Practice (allied-health clinic) analysis system. The engine models **that** domain, not a print shop.

## The pipeline the board draws

1. **OLTP sources** land as they are: Gensolve-like practice data and Xero accounting (490:842 BETTER PRACTICE; 2807:846 Gensolve; 2807:847 Xero; 482:1915 Xero Dashboard).
2. They feed a **master OLTP schema** whose entities are Accounting, Service & Class Appts, Contacts, Conditions & Contracts, and Charges (2807:853, 2807:856–860).
3. That is published as a **Better Practice OLAP schema** (2807:852 / 1024:940) and a **Decisions Dashboard** (2807:872). “Dashboards exist to decide actions” (491:1180); “focus on providing clear signal through the noise” (491:1149).
4. The dashboard is organised by **business function** — Finance, Marketing, Productivity, Quality, Operations, Treatment (482:1846–1907) — with good/bad news (482:1673–1677, 482:1901–1904).
5. **Red-flag reports** name the blockages in the appointment flow (482:1834–1841). The critical line: “Plan your week a week ahead… analyse biggest blockages that prevent flow” (482:1766). “Secure revenue [is a] critical indicator” (482:1763). “Absolutely critical that any business records outcomes of client service interactions” (482:1757).
6. The recommended action is an **intent**, with a **commitment** (who does the end-of-day pre-flight) and an **outcome** to measure on the next run — the drmg / stackmates loop.

## Entities → star

| Board node | Board text | Model |
|---|---|---|
| 2807:858 | Contacts | `dim_client` |
| 2807:857 | Service & Class Appts | `dim_service`, `fact_appointment` |
| 2807:859 | Conditions & Contracts | `dim_condition` (discharged flag) |
| 2807:860 | Charges | `fact_charge` |
| 2807:856, 482:1915, 482:1973 | Accounting / Xero / receivables | `fact_invoice` |
| 2807:847 | Xero (Accounting & HR) | practitioner hourly cost on `dim_practitioner`; labour on each appointment |
| 2807:852 | BETTER PRACTICE OLAP SCHEMA | the star itself |
| not yet on the board | Place roll-up: site → town → region → country (Gensolve-style multi-site KPI analysis) | `dim_site`, `site_key` on `fact_appointment`, `home_site` on `dim_practitioner` |
| not yet on the board | Service roll-up: service → modality → domain | `modality`, `domain` on `dim_service` |
| META - SKILLS tab (0–6) in the better practice community-space workbook | What each practitioner is able to deliver | `bridge_practitioner_service`; bookings below level 3 or unrecorded are flagged |

## Flows

Booked → Attended → Charged → Condition discharged.

| Drop | Board node |
|---|---|
| DNA / cancelled (not attended) | 482:1836 APPTS NOT COMPLETED; 482:1982 DNA/Cancellations |
| Attended but not charged | 482:1835 APPTS WITHOUT SERVICE CHARGES |
| Incomplete exam | 482:1841 INCOMPLETE EXAMS |
| Condition not discharged | 482:1838 CLIENTS NOT SEEN OR DISCHARGED; 482:1746 providers not completing discharge |

## Metrics (KPI cards)

| Board node | Metric | In the engine |
|---|---|---|
| 482:1849 | Debt % of Revenue | `debt_pct_of_revenue`, `debt_over_30` (482:1704, 482:1754 daily) |
| 482:1885 | Wages % of Total Revenue | labour / charged revenue |
| 482:1855 | New Clients | clients with a first appointment in the extracts |
| 482:1891 | Referrals by Existing Clients | referral source / “why choose us” |
| 482:1861 | Intra Referrals | intra source or booked-how |
| 482:1867 | Avg Appointments Per Condition | appointments / conditions |
| 482:1873 | Discharged Conditions | `discharged_pct` vs open |
| 482:1879 | Avg Saturation | not fully computed (needs rostered hours); labour % is the proxy (482:1701 “faster proxy for saturation”) |
| 482:1829–1832 | Top customers; profit by service channel; average spend | `top_customers`, `profit_by_channel` |

## Analysis steps → levers

| Step on the board | Lever id |
|---|---|
| 482:1835 Appts without service charges; 482:1763 secure revenue | `uncharged_completed_appts` (usually the top lever on the example) |
| 482:1836 / 482:1982 DNA and cancellations | `dna_and_late_cancels` (valued at 50% of the fee) |
| 482:1704 Debt over 30+ days | `debt_over_30_days` (cash, already recognised) |
| 482:1841 Incomplete exams; 482:1757 record outcomes | `incomplete_exams` (valued at 50% of the fee) |

Three ways to grow a business (2807:979–980) — more clients, higher average transaction, higher frequency — sit behind those levers, and are not a separate ranking.

## Implementation rules used from the board

- 482:1716: a snapshot of what is happening now; click into an area to analyse or implement an action. The web front end is that snapshot: KPIs, flow, then the ranked action.
- 482:1710 / 482:1766: pre-flight at close of day, then look at blockages to flow. The top commitment is an end-of-day pre-flight on uncharged appointments.
- 491:1180: dashboards exist to decide actions — the page ends on one intent, not a gallery of charts.
