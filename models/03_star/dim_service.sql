CREATE OR REPLACE VIEW dim_service AS
SELECT service_key, service_key AS name, channel, standard_fee
FROM n_service_fees;
