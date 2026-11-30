CREATE OR REPLACE VIEW dim_service AS
-- Service hierarchy: service -> modality -> domain (ref/service_taxonomy.csv).
SELECT f.service_key, f.service_key AS name, f.channel, f.standard_fee,
       COALESCE(t.modality, 'Unclassified') AS modality,
       COALESCE(t.domain, 'Unclassified') AS domain
FROM n_service_fees f
LEFT JOIN n_service_taxonomy t ON lower(t.service_key) = lower(f.service_key);
