-- Board 2807:857 Service & Class Appts. Labour = minutes/60 * practitioner hourly cost.
CREATE OR REPLACE VIEW fact_appointment AS
SELECT
  a.appt_id,
  a.client_key,
  a.practitioner_key,
  a.service_key,
  COALESCE(a.site_key, p.home_site, 'Unassigned') AS site_key,
  a.condition_key,
  a.appt_date AS date,
  a.status,
  a.raw_status,
  COALESCE(a.minutes, 0) AS minutes,
  a.booked_how,
  CASE WHEN c.charge_id IS NOT NULL THEN TRUE ELSE FALSE END AS charged,
  ROUND(COALESCE(a.minutes, 0) / 60.0 * COALESCE(p.hourly_cost, 0), 2) AS labour_cost,
  COALESCE(s.standard_fee, 0) AS expected_fee,
  a.notes,
  a._source_file,
  a._row_hash
FROM n_appointments a
LEFT JOIN dim_practitioner p ON p.practitioner_key = a.practitioner_key
LEFT JOIN dim_service s ON lower(s.service_key) = lower(a.service_key)
LEFT JOIN (
  SELECT appt_id, MIN(charge_id) AS charge_id
  FROM n_charges
  GROUP BY appt_id
) c ON c.appt_id = a.appt_id;
