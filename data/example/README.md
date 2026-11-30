# Example data — SYNTHETIC

**This is fictional example data. It is not a real clinic, not a real client, and not derived from any Gensolve, Xero or ACC records.**

The imaginary practice is **Harbour Physio (EXAMPLE)**, a small allied-health clinic in the fictional town of Example Bay, New Zealand. The period is October–November 2026. Twenty imaginary clients, five imaginary staff, and the usual messy exports: mixed appointment numbers (`APT-1302` vs `1302`), mixed status spellings (`Completed`, `COMPLETE`, `complete`, `DNA`, `Did Not Arrive`), and money with and without `$`.

Roll-up inputs are synthetic too: three imaginary sites in `ref/sites.csv` (Ponsonby and Mount Maunganui in New Zealand, Bondi in Australia, all amounts in NZD), a service → modality → domain map in `ref/service_taxonomy.csv`, a `Site` column on appointments, a `Home Site` column on practitioners, and `raw/practitioner_skills.csv` (0–6). Tom Chen (EXAMPLE) is recorded at level 2 for orthotics and is flagged for the one orthotics sale he made; two of his follow-ups were delivered at Ponsonby, away from his home site.

Do not treat totals, margins or the recommended priority as a real commercial result.

A second extract — `loop_cases.csv`, `loop_milestones.csv`, `loop_measures.csv` — is the same Pain → Diagnosis → Plan/protocol → Goal loop at two scales: a person (including a synthetic ACL rehab) and the practice (revenue leaks). Every row is fictional and labelled EXAMPLE. Some cases fail each of the four review checks (diagnosis right, protocol right, protocol followed, outcome as expected) so the loop can show where it breaks.
