-- As-is ingest. Board: 2807:856 Accounting; 482:1915 Xero Dashboard.
CREATE OR REPLACE VIEW raw_invoices AS
SELECT
  *,
  'xero_invoices.csv' AS _source_file
FROM read_csv(
  '{{ raw_dir }}/xero_invoices.csv',
  header = true,
  all_varchar = true,
  auto_detect = false,
  columns = {
    'Inv No': 'VARCHAR',
    'Client Code': 'VARCHAR',
    'Date Raised': 'VARCHAR',
    'Amount (ex GST)': 'VARCHAR',
    'Paid On': 'VARCHAR',
    'Status': 'VARCHAR',
    'Notes': 'VARCHAR'
  }
);
