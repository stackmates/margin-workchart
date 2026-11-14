-- Board 2807:859 Conditions & Contracts.
CREATE OR REPLACE VIEW dim_condition AS
SELECT condition_key, client_key, name, started_on, discharged, discharged_on, goal
FROM n_conditions;
