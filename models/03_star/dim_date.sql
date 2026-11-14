-- Calendar from appointment, charge, and invoice dates.
CREATE OR REPLACE VIEW dim_date AS
SELECT DISTINCT d AS date_key,
       EXTRACT(year FROM d) AS year,
       EXTRACT(month FROM d) AS month,
       EXTRACT(day FROM d) AS day
FROM (
  SELECT appt_date AS d FROM n_appointments WHERE appt_date IS NOT NULL
  UNION
  SELECT charge_date FROM n_charges WHERE charge_date IS NOT NULL
  UNION
  SELECT raised_on FROM n_invoices WHERE raised_on IS NOT NULL
) x;
