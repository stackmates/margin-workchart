-- Place x service roll-up at the finest grain (practitioner x service). Every coarser level
-- (site, town, region, country; modality, domain) is a GROUP BY over this view, so all
-- levels reconcile to practice totals. Same rules as src/rollup.rs: a charge sits at its
-- appointment's site and practitioner, under the charge's own service.
CREATE OR REPLACE VIEW wc_capability_flags AS
SELECT a.appt_id, a.practitioner_key, a.service_key, a.site_key, a.status, b.level,
       CASE WHEN b.level IS NULL THEN 'not_recorded' ELSE 'below_level' END AS reason
FROM fact_appointment a
LEFT JOIN bridge_practitioner_service b
  ON b.practitioner_key = a.practitioner_key AND lower(b.service_key) = lower(a.service_key)
WHERE a.status <> 'cancelled'
  AND (SELECT count(*) FROM bridge_practitioner_service) > 0
  AND COALESCE(b.level, -1) < 3;

CREATE OR REPLACE VIEW wc_rollup_grain AS
WITH appt AS (
  SELECT a.site_key, a.practitioner_key, a.service_key,
         count(*) AS booked,
         sum(a.labour_cost) AS labour_cost,
         count(*) FILTER (WHERE a.status = 'completed') AS completed,
         count(*) FILTER (WHERE a.status = 'completed' AND NOT a.charged) AS uncharged_completed,
         sum(CASE WHEN a.status = 'completed' AND NOT a.charged THEN a.expected_fee ELSE 0 END) AS uncharged_fee,
         count(*) FILTER (WHERE a.status = 'dna') AS dna,
         count(f.appt_id) AS capability_flags
  FROM fact_appointment a
  LEFT JOIN wc_capability_flags f ON f.appt_id = a.appt_id
  GROUP BY 1, 2, 3
),
chg AS (
  SELECT COALESCE(a.site_key, 'Unassigned') AS site_key,
         COALESCE(a.practitioner_key, 'Unassigned') AS practitioner_key,
         c.service_key,
         sum(c.amount) AS revenue
  FROM fact_charge c
  LEFT JOIN fact_appointment a ON a.appt_id = c.appt_id
  GROUP BY 1, 2, 3
),
grain AS (
  SELECT COALESCE(appt.site_key, chg.site_key) AS site_key,
         COALESCE(appt.practitioner_key, chg.practitioner_key) AS practitioner_key,
         COALESCE(appt.service_key, chg.service_key) AS service_key,
         COALESCE(chg.revenue, 0) AS revenue,
         COALESCE(appt.labour_cost, 0) AS labour_cost,
         COALESCE(appt.booked, 0) AS booked,
         COALESCE(appt.completed, 0) AS completed,
         COALESCE(appt.uncharged_completed, 0) AS uncharged_completed,
         COALESCE(appt.uncharged_fee, 0) AS uncharged_fee,
         COALESCE(appt.dna, 0) AS dna,
         COALESCE(appt.capability_flags, 0) AS capability_flags
  FROM appt
  FULL OUTER JOIN chg
    ON chg.site_key = appt.site_key AND chg.practitioner_key = appt.practitioner_key
   AND lower(chg.service_key) = lower(appt.service_key)
)
SELECT COALESCE(s.country, 'Unassigned') AS country,
       COALESCE(s.region, 'Unassigned') AS region,
       COALESCE(s.town, 'Unassigned') AS town,
       g.site_key AS site,
       g.practitioner_key AS practitioner,
       COALESCE(d.domain, 'Unclassified') AS domain,
       COALESCE(d.modality, 'Unclassified') AS modality,
       g.service_key AS service,
       g.revenue, g.labour_cost, g.revenue - g.labour_cost AS contribution,
       g.booked, g.completed, g.uncharged_completed, g.uncharged_fee, g.dna, g.capability_flags
FROM grain g
LEFT JOIN dim_site s ON s.site_key = g.site_key
LEFT JOIN dim_service d ON lower(d.service_key) = lower(g.service_key);

-- Example: region x domain.
--   SELECT region, domain, sum(revenue), sum(labour_cost), sum(contribution), sum(capability_flags)
--   FROM wc_rollup_grain GROUP BY ALL ORDER BY ALL;
