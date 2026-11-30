-- As-is ingest. All columns stay VARCHAR. No cleaning here.
-- DuckDB local. On Snowflake, use models/snowflake/01_raw_from_stage.sql (COPY INTO VARCHAR).
-- Board: 2807:853 OLTP master; 2807:857 Service & Class Appts.
CREATE OR REPLACE VIEW raw_appointments AS
SELECT
  *,
  'appointments_export.csv' AS _source_file,
  '{{ ingested_at }}' AS _ingested_at,
  md5(CONCAT_WS('|',
    COALESCE("Appt #", ''),
    COALESCE("Client Code", ''),
    COALESCE("Date", ''),
    COALESCE("Status", '')
  )) AS _row_hash
FROM read_csv(
  '{{ raw_dir }}/appointments_export.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Appt #': 'VARCHAR',
    'Client Code': 'VARCHAR',
    'Practitioner': 'VARCHAR',
    'Service': 'VARCHAR',
    'Date': 'VARCHAR',
    'Status': 'VARCHAR',
    'Minutes': 'VARCHAR',
    'Condition #': 'VARCHAR',
    'Booked How': 'VARCHAR',
    'Notes': 'VARCHAR',
    'Site': 'VARCHAR'
  }
);
