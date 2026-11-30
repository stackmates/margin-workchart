-- Roll-up reference tables (not as-is extracts), plus the practice-maintained skills table.
-- Place: site -> town -> region -> country. Service: service -> modality -> domain.
CREATE OR REPLACE VIEW raw_sites AS
SELECT * FROM read_csv('{{ ref_dir }}/sites.csv', header = true, all_varchar = true, auto_detect = false,
  columns = {'site': 'VARCHAR', 'town': 'VARCHAR', 'region': 'VARCHAR', 'country': 'VARCHAR'});
CREATE OR REPLACE VIEW raw_service_taxonomy AS
SELECT * FROM read_csv('{{ ref_dir }}/service_taxonomy.csv', header = true, all_varchar = true, auto_detect = false,
  columns = {'service': 'VARCHAR', 'modality': 'VARCHAR', 'domain': 'VARCHAR'});
CREATE OR REPLACE VIEW raw_practitioner_skills AS
SELECT *, 'practitioner_skills.csv' AS _source_file
FROM read_csv('{{ raw_dir }}/practitioner_skills.csv', header = true, all_varchar = true, auto_detect = false,
  columns = {'Staff Name': 'VARCHAR', 'Service': 'VARCHAR', 'Level': 'VARCHAR'});
