-- Parsers for messy as-is text. Used by later models.
--
-- Dialect notes (Snowflake-portable intent):
--   Dates:   DuckDB TRY_STRPTIME / Snowflake TRY_TO_DATE with the same format strings
--            (DD/MM/YY, DD/MM/YYYY, YYYY-MM-DD, DD Mon YYYY).
--   Money:   strip $, commas, spaces; CAST to DECIMAL(18,2). Both dialects.
--   Ids:     REGEXP_REPLACE to drop APT- / CH- / JOB- prefixes. Both dialects.
--   Macros:  DuckDB CREATE MACRO below. On Snowflake, inline the expressions
--            or create equivalent SQL UDFs with the same names.

CREATE OR REPLACE MACRO parse_messy_date(s) AS (
  COALESCE(
    TRY_STRPTIME(TRIM(s), '%d/%m/%y'),
    TRY_STRPTIME(TRIM(s), '%d/%m/%Y'),
    TRY_STRPTIME(TRIM(s), '%Y-%m-%d'),
    TRY_STRPTIME(TRIM(s), '%d %b %Y'),
    TRY_STRPTIME(TRIM(s), '%d %B %Y')
  )
);

CREATE OR REPLACE MACRO parse_messy_money(s) AS (
  TRY_CAST(REPLACE(REPLACE(REPLACE(TRIM(s), '$', ''), ',', ''), ' ', '') AS DECIMAL(18,2))
);

CREATE OR REPLACE MACRO normal_id(s) AS (
  regexp_replace(upper(TRIM(s)), '^(APT-|JOB-|CH-)', '')
);

-- Status vocabulary taken from messy Gensolve-like extracts, mapped to the board's
-- red-flag language (completed, DNA, cancelled, incomplete exam).
CREATE OR REPLACE MACRO normal_status(s) AS (
  CASE
    WHEN lower(trim(s)) IN ('completed', 'complete', 'complete.') THEN 'completed'
    WHEN lower(trim(s)) IN ('dna', 'did not arrive', 'did not attend', 'no show') THEN 'dna'
    WHEN lower(trim(s)) IN ('cancelled', 'canceled', 'cancel') THEN 'cancelled'
    WHEN lower(trim(s)) IN ('incomplete exam', 'incomplete', 'exam incomplete') THEN 'incomplete_exam'
    WHEN lower(trim(s)) LIKE '%incomplete%' THEN 'incomplete_exam'
    WHEN lower(trim(s)) LIKE '%dna%' OR lower(trim(s)) LIKE '%did not%' THEN 'dna'
    WHEN lower(trim(s)) LIKE '%cancel%' THEN 'cancelled'
    WHEN lower(trim(s)) LIKE '%complete%' THEN 'completed'
    ELSE 'other'
  END
);
