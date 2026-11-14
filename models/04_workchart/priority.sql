-- Rank four profitability levers and keep the single highest recoverable amount.
-- Recoverable amounts are upper bounds, not forecasts.
-- 1. Completed appointments with no service charge (board 482:1835) — full standard fee.
-- 2. DNA and late cancels (482:1836) — 50% of standard fee (slot may be refillable).
-- 3. Invoices more than 30 days outstanding (482:1704) — cash, already recognised.
-- 4. Incomplete exams (482:1841) — 50% of standard fee.
--
-- QUALIFY RANK() ... = 1 is Snowflake-only. This file uses a ranked subquery so the
-- same SQL runs on DuckDB and Snowflake.

CREATE OR REPLACE VIEW wc_levers AS
WITH contribution AS (
  SELECT
    COALESCE((SELECT sum(amount) FROM fact_charge), 0)
    - COALESCE((SELECT sum(labour_cost) FROM fact_appointment), 0) AS period_contribution
),
uncharged AS (
  SELECT
    'uncharged_completed_appts' AS lever_id,
    'Raise a service charge on every completed appointment' AS lever_name,
    COALESCE(sum(expected_fee), 0) AS recoverable_nzd,
    count(*) AS evidence_n,
    'uncharged_completed_revenue_nzd' AS outcome_metric,
    'Require a service charge on every completed appointment before the day is closed.' AS intent_statement,
    'Uncharged completed appointments fall to zero in the next equivalent period, with no drop in completed-appointment volume.' AS acceptance,
    'End-of-day pre-flight: the practice manager runs the Appointments Without Service Charges list and does not close the day until it is empty.' AS commitment,
    '482:1835 APPTS WITHOUT SERVICE CHARGES; 482:1763 SECURE REVENUE CRITICAL' AS board_node
  FROM fact_appointment
  WHERE status = 'completed' AND NOT charged
),
dna AS (
  SELECT
    'dna_and_late_cancels' AS lever_id,
    'Cut DNA and late cancellations' AS lever_name,
    COALESCE(sum(expected_fee) / 2, 0) AS recoverable_nzd,
    count(*) AS evidence_n,
    'dna_cancel_recoverable_nzd' AS outcome_metric,
    'Reduce DNA and late-cancel rate so booked slots convert to attended, charged visits.' AS intent_statement,
    'DNA and late cancels fall by at least 50% in the next equivalent period.' AS acceptance,
    'Confirm bookings the day before; apply the published DNA / late-cancel policy (board 482:1982).' AS commitment,
    '482:1836 APPTS NOT COMPLETED; 482:1982 DNA/Cancellations' AS board_node
  FROM fact_appointment
  WHERE status IN ('dna', 'cancelled')
),
debt AS (
  SELECT
    'debt_over_30_days' AS lever_id,
    'Collect invoices more than 30 days outstanding' AS lever_name,
    COALESCE(sum(amount), 0) AS recoverable_nzd,
    count(*) AS evidence_n,
    'debt_over_30_nzd' AS outcome_metric,
    'Collect invoices that are more than 30 days outstanding.' AS intent_statement,
    'Debt over 30 days falls by at least 50% by the next as-of date, with no rise in new debt.' AS acceptance,
    'Daily accounts-receivable review for invoices past 30 days (board 482:1754, 482:1973).' AS commitment,
    '482:1704 Debt over 30+ days; 482:1754 daily for healthy accounts; 482:1973 Xero accounts receivable' AS board_node
  FROM fact_invoice
  WHERE days_outstanding > 30
),
exams AS (
  SELECT
    'incomplete_exams' AS lever_id,
    'Close incomplete exams so the visit can be charged and the record is complete' AS lever_name,
    COALESCE(sum(expected_fee) / 2, 0) AS recoverable_nzd,
    count(*) AS evidence_n,
    'incomplete_exam_recoverable_nzd' AS outcome_metric,
    'Finish incomplete exams the same day, so quality records and charges are complete.' AS intent_statement,
    'Incomplete exams fall by at least 50% in the next equivalent period.' AS acceptance,
    'Action-list review of incomplete exams before close (board 482:1841).' AS commitment,
    '482:1841 INCOMPLETE EXAMS; 482:1757 record outcomes of client service interactions' AS board_node
  FROM fact_appointment
  WHERE status = 'incomplete_exam'
)
SELECT
  l.*,
  c.period_contribution,
  CASE WHEN c.period_contribution IS NULL OR c.period_contribution = 0 THEN NULL
       ELSE l.recoverable_nzd / c.period_contribution
  END AS share_of_contribution,
  rank() OVER (ORDER BY l.recoverable_nzd DESC, l.lever_id) AS lever_rank
FROM (
  SELECT * FROM uncharged
  UNION ALL SELECT * FROM dna
  UNION ALL SELECT * FROM debt
  UNION ALL SELECT * FROM exams
) l
CROSS JOIN contribution c;

-- Single top lever: intent → commitment → outcome.
CREATE OR REPLACE VIEW wc_priority AS
SELECT *
FROM wc_levers
WHERE lever_rank = 1;
