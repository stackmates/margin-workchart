CREATE OR REPLACE VIEW n_clients AS
SELECT
  trim("Client Code") AS client_key,
  trim("Client Name") AS name,
  trim("Sex") AS sex,
  trim("Referral Source") AS referral_source,
  trim("Why Choose Us") AS why_choose_us
FROM raw_clients;
