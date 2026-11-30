CREATE OR REPLACE VIEW n_practitioners AS
SELECT
  trim("Staff Name") AS practitioner_key,
  trim("Staff Name") AS name,
  trim("Role") AS role,
  trim("Discipline") AS discipline,
  parse_messy_money("Hourly Cost NZD") AS hourly_cost,
  parse_messy_money("Charge Out") AS charge_out,
  NULLIF(trim("Home Site"), '') AS home_site
FROM raw_practitioners;
