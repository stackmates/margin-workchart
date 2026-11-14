-- As-is ingest. Board: 2807:860 Charges.
CREATE OR REPLACE VIEW raw_charges AS
SELECT
  *,
  'charges_export.csv' AS _source_file,
  '{{ ingested_at }}' AS _ingested_at,
  md5(CONCAT_WS('|',
    COALESCE("Charge #", ''),
    COALESCE("Appt Ref", ''),
    COALESCE("Amount", ''),
    COALESCE("Date", '')
  )) AS _row_hash
FROM read_csv(
  '{{ raw_dir }}/charges_export.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Charge #': 'VARCHAR',
    'Appt Ref': 'VARCHAR',
    'Client Code': 'VARCHAR',
    'Service': 'VARCHAR',
    'Amount': 'VARCHAR',
    'Date': 'VARCHAR',
    'Contract': 'VARCHAR',
    'Notes': 'VARCHAR'
  }
);
