-- Board 2807:856 Accounting. days_outstanding uses :as_of (example: 2026-11-13).
CREATE OR REPLACE VIEW fact_invoice AS
SELECT
  invoice_id,
  client_key,
  raised_on,
  amount,
  paid_on,
  status,
  CASE
    WHEN paid_on IS NOT NULL THEN DATE_DIFF('day', raised_on, paid_on)
    WHEN raised_on IS NOT NULL THEN DATE_DIFF('day', raised_on, DATE '{{ as_of }}')
    ELSE NULL
  END AS days_outstanding
FROM n_invoices;
-- Snowflake: DATEDIFF('day', raised_on, COALESCE(paid_on, DATE '{{ as_of }}'))
