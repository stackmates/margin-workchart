CREATE OR REPLACE VIEW n_service_fees AS
SELECT
  trim(service) AS service_key,
  parse_messy_money(standard_fee) AS standard_fee,
  trim(channel) AS channel
FROM raw_service_fees;
