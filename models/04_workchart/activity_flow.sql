-- Appointment work-chart: Booked → Attended → Charged → Condition discharged.
-- Drops map to the board's red flags (482:1835–1841).
CREATE OR REPLACE VIEW wc_flow AS
WITH counts AS (
  SELECT
    (SELECT count(*) FROM fact_appointment) AS booked,
    (SELECT count(*) FROM fact_appointment WHERE status IN ('completed', 'incomplete_exam')) AS attended,
    (SELECT count(*) FROM fact_appointment WHERE status = 'completed' AND charged) AS charged,
    (SELECT count(*) FROM dim_condition WHERE discharged) AS discharged,
    (SELECT count(*) FROM dim_condition) AS conditions
)
SELECT 1 AS step_order, 'Booked' AS name, booked AS count, 0 AS drop_from_previous,
       '2807:857 Service & Class Appts' AS board_node FROM counts
UNION ALL
SELECT 2, 'Attended', attended, booked - attended,
       '482:1836 Appts not completed (DNA / cancelled)' FROM counts
UNION ALL
SELECT 3, 'Charged', charged, attended - charged,
       '482:1835 Appts without service charges' FROM counts
UNION ALL
SELECT 4, 'Condition discharged', discharged, GREATEST(conditions - discharged, 0),
       '482:1838 Clients not seen or discharged' FROM counts;
