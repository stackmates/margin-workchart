CREATE OR REPLACE VIEW n_appointments AS
SELECT
  normal_id("Appt #") AS appt_id,
  trim("Client Code") AS client_key,
  trim("Practitioner") AS practitioner_key,
  trim("Service") AS service_key,
  normal_id("Condition #") AS condition_key,
  parse_messy_date("Date") AS appt_date,
  normal_status("Status") AS status,
  "Status" AS raw_status,
  TRY_CAST(trim("Minutes") AS INTEGER) AS minutes,
  trim("Booked How") AS booked_how,
  trim("Notes") AS notes,
  NULLIF(trim("Site"), '') AS site_key,
  _source_file,
  _row_hash
FROM raw_appointments;
