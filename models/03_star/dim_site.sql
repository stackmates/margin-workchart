-- Place hierarchy: site -> town -> region -> country.
CREATE OR REPLACE VIEW dim_site AS
SELECT site_key, town, region, country FROM n_sites;
