-- Reference fees (not an as-is extract). Used to value uncharged work.
CREATE OR REPLACE VIEW raw_service_fees AS
SELECT * FROM read_csv(
  '{{ ref_dir }}/service_fees.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'service': 'VARCHAR',
    'standard_fee': 'VARCHAR',
    'channel': 'VARCHAR'
  }
);
