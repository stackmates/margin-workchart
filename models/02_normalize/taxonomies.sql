CREATE OR REPLACE VIEW n_sites AS
SELECT trim(site) AS site_key,
       COALESCE(NULLIF(trim(town), ''), 'Unassigned') AS town,
       COALESCE(NULLIF(trim(region), ''), 'Unassigned') AS region,
       COALESCE(NULLIF(trim(country), ''), 'Unassigned') AS country
FROM raw_sites
WHERE NULLIF(trim(site), '') IS NOT NULL;
CREATE OR REPLACE VIEW n_service_taxonomy AS
SELECT trim(service) AS service_key, NULLIF(trim(modality), '') AS modality, NULLIF(trim(domain), '') AS domain
FROM raw_service_taxonomy;
CREATE OR REPLACE VIEW n_practitioner_skills AS
SELECT trim("Staff Name") AS practitioner_key, trim("Service") AS service_key,
       LEAST(GREATEST(TRY_CAST(trim("Level") AS INTEGER), 0), 6) AS level
FROM raw_practitioner_skills
WHERE TRY_CAST(trim("Level") AS INTEGER) IS NOT NULL;
