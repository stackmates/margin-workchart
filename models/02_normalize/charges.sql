CREATE OR REPLACE VIEW n_charges AS
SELECT
  normal_id("Charge #") AS charge_id,
  normal_id("Appt Ref") AS appt_id,
  trim("Client Code") AS client_key,
  trim("Service") AS service_key,
  parse_messy_money("Amount") AS amount,
  parse_messy_date("Date") AS charge_date,
  trim("Contract") AS contract,
  _source_file
FROM raw_charges;
