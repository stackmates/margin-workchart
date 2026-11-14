-- Board 2807:860 Charges.
CREATE OR REPLACE VIEW fact_charge AS
SELECT charge_id, appt_id, client_key, service_key, amount, charge_date AS date, contract, _source_file
FROM n_charges;
