-- As-is ingest. Board: 2807:859 Conditions & Contracts.
CREATE OR REPLACE VIEW raw_conditions AS
SELECT
  *,
  'conditions.csv' AS _source_file
FROM read_csv(
  '{{ raw_dir }}/conditions.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Condition #': 'VARCHAR',
    'Client Code': 'VARCHAR',
    'Condition': 'VARCHAR',
    'Start': 'VARCHAR',
    'Discharged': 'VARCHAR',
    'Discharge Date': 'VARCHAR',
    'Goal': 'VARCHAR'
  }
);
