CREATE OR REPLACE VIEW n_conditions AS
SELECT
  normal_id("Condition #") AS condition_key,
  trim("Client Code") AS client_key,
  trim("Condition") AS name,
  parse_messy_date("Start") AS started_on,
  CASE
    WHEN lower(trim("Discharged")) IN ('y', 'yes', 'true', '1', 'discharged') THEN TRUE
    ELSE FALSE
  END AS discharged,
  parse_messy_date("Discharge Date") AS discharged_on,
  trim("Goal") AS goal
FROM raw_conditions;
