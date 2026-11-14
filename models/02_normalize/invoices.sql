CREATE OR REPLACE VIEW n_invoices AS
SELECT
  trim("Inv No") AS invoice_id,
  trim("Client Code") AS client_key,
  parse_messy_date("Date Raised") AS raised_on,
  parse_messy_money("Amount (ex GST)") AS amount,
  parse_messy_date("Paid On") AS paid_on,
  lower(trim("Status")) AS status
FROM raw_invoices;
