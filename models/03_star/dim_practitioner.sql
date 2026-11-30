CREATE OR REPLACE VIEW dim_practitioner AS
SELECT practitioner_key, name, role, discipline, hourly_cost, home_site
FROM n_practitioners;
