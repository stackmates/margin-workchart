-- As-is ingest. Board: 2807:858 Contacts.
CREATE OR REPLACE VIEW raw_clients AS
SELECT
  *,
  'clients.csv' AS _source_file,
  md5(CONCAT_WS('|', COALESCE("Client Code", ''), COALESCE("Client Name", ''))) AS _row_hash
FROM read_csv(
  '{{ raw_dir }}/clients.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Client Code': 'VARCHAR',
    'Client Name': 'VARCHAR',
    'Sex': 'VARCHAR',
    'Referral Source': 'VARCHAR',
    'Why Choose Us': 'VARCHAR',
    'Notes': 'VARCHAR'
  }
);
