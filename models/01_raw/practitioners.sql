-- As-is ingest. Practitioners sit under the OLTP master (2807:853).
CREATE OR REPLACE VIEW raw_practitioners AS
SELECT
  *,
  'practitioners.csv' AS _source_file
FROM read_csv(
  '{{ raw_dir }}/practitioners.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Staff Name': 'VARCHAR',
    'Role': 'VARCHAR',
    'Discipline': 'VARCHAR',
    'Hourly Cost NZD': 'VARCHAR',
    'Charge Out': 'VARCHAR',
    'Home Site': 'VARCHAR'
  }
);
