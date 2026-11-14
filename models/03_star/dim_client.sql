-- Better Practice OLAP (board 2807:852). Contacts.
CREATE OR REPLACE VIEW dim_client AS
SELECT client_key, name, sex, referral_source, why_choose_us
FROM n_clients;
