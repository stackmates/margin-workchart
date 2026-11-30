-- What each practitioner is able to deliver (META - SKILLS 0-6; 3+ counts as capable).
CREATE OR REPLACE VIEW bridge_practitioner_service AS
SELECT practitioner_key, service_key, level, level >= 3 AS capable
FROM n_practitioner_skills;
