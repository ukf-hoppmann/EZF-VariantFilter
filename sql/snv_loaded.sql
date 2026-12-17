-- @p1: JSON text, an array of {"patient_id": <uuid>, "analysis_id": <uuid>} (the chosen analysis of
-- each patient, in the order of the patients). Nothing is chosen here: exactly these pairs load.
-- Only the columns the plugin reads are selected (no created_at, changed_at, created_by, hashes,
-- tool, QC or metadata). Add a column back here and in Domain/RawData.rs when it is needed.
-- Annotations: `annotations` lists each annotation once with a number (`index`) for this answer.
-- `variant_annotations` holds, once per variant, the numbers every loaded occurrence of the variant
-- has; `occurrence_annotations` the numbers an occurrence has beyond those. `annotation_maps` is
-- only joined here and not sent: one row per annotation and occurrence was most of the answer, and
-- the SDK refuses an answer above 64 MiB.
DECLARE @selected TABLE (
    ordinal int NOT NULL,
    patient_id uniqueidentifier NOT NULL,
    analysis_id uniqueidentifier NOT NULL
);
INSERT INTO @selected (ordinal, patient_id, analysis_id)
SELECT CONVERT(int, item.[key]), pair.patient_id, pair.analysis_id
FROM OPENJSON(@p1) AS item
CROSS APPLY OPENJSON(item.value) WITH (
    patient_id uniqueidentifier '$.patient_id',
    analysis_id uniqueidentifier '$.analysis_id'
) AS pair
WHERE pair.patient_id IS NOT NULL AND pair.analysis_id IS NOT NULL;

DROP TABLE IF EXISTS #occurrences;
DROP TABLE IF EXISTS #links;
DROP TABLE IF EXISTS #shared;
DROP TABLE IF EXISTS #dictionary;

-- The occurrences of the chosen analyses whose variant has a simple variant. The analysis must
-- belong to its patient through samples, sequences and seq_ana_maps (also checked beforehand by
-- snv_selection_check.sql).
CREATE TABLE #occurrences (
    id uniqueidentifier NOT NULL PRIMARY KEY,
    variant_id uniqueidentifier NOT NULL,
    analysis_id uniqueidentifier NOT NULL
);
INSERT INTO #occurrences (id, variant_id, analysis_id)
SELECT DISTINCT asv.id, asv.variant_id, asv.analysis_id
FROM analysis_specific_variants asv
INNER JOIN @selected selected ON selected.analysis_id = asv.analysis_id
WHERE EXISTS (SELECT 1 FROM simple_variants sv WHERE sv.variant_id = asv.variant_id)
    AND EXISTS (
        SELECT 1
        FROM samples s
        INNER JOIN sequences seq ON seq.sample_id = s.id
        INNER JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
        WHERE s.patient_id = selected.patient_id AND sam.analysis_id = asv.analysis_id
    );
CREATE INDEX ix_occurrences_variant ON #occurrences (variant_id);

-- Which occurrence has which annotation (only joined here, never sent).
CREATE TABLE #links (
    occurrence_id uniqueidentifier NOT NULL,
    annotation_id uniqueidentifier NOT NULL,
    variant_id uniqueidentifier NOT NULL,
    PRIMARY KEY (occurrence_id, annotation_id)
);
INSERT INTO #links (occurrence_id, annotation_id, variant_id)
SELECT o.id, am.annotation_id, o.variant_id
FROM #occurrences o
INNER JOIN annotation_maps am ON am.analysis_specific_variant_id = o.id;

-- The annotations every loaded occurrence of a variant has: held once per variant.
CREATE TABLE #shared (
    variant_id uniqueidentifier NOT NULL,
    annotation_id uniqueidentifier NOT NULL,
    PRIMARY KEY (variant_id, annotation_id)
);
INSERT INTO #shared (variant_id, annotation_id)
SELECT l.variant_id, l.annotation_id
FROM #links l
INNER JOIN (
    SELECT variant_id, COUNT(*) AS occurrence_count FROM #occurrences GROUP BY variant_id
) counted ON counted.variant_id = l.variant_id
GROUP BY l.variant_id, l.annotation_id, counted.occurrence_count
HAVING COUNT(*) = counted.occurrence_count;

-- Each annotation of the answer once, with its number.
CREATE TABLE #dictionary (
    annotation_index int NOT NULL,
    annotation_id uniqueidentifier NOT NULL PRIMARY KEY
);
INSERT INTO #dictionary (annotation_index, annotation_id)
SELECT ROW_NUMBER() OVER (ORDER BY annotation_id) - 1, annotation_id
FROM (SELECT DISTINCT annotation_id FROM #links) used;

SELECT (
SELECT
JSON_QUERY(COALESCE((
    SELECT patient_id, analysis_id FROM @selected ORDER BY ordinal FOR JSON PATH
), '[]')) AS selections,
JSON_QUERY(COALESCE((
    SELECT DISTINCT p.id, p.first_name, p.last_name, p.primary_hospital_id
    FROM patients p
    INNER JOIN @selected selected ON selected.patient_id = p.id
    FOR JSON PATH
), '[]')) AS patients,
JSON_QUERY(COALESCE((
    SELECT DISTINCT s.id, s.patient_id
    FROM samples s
    INNER JOIN sequences seq ON seq.sample_id = s.id
    INNER JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
    INNER JOIN @selected selected
        ON selected.patient_id = s.patient_id AND selected.analysis_id = sam.analysis_id
    FOR JSON PATH
), '[]')) AS samples,
JSON_QUERY(COALESCE((
    SELECT DISTINCT seq.id, seq.sample_id
    FROM sequences seq
    INNER JOIN samples s ON s.id = seq.sample_id
    INNER JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
    INNER JOIN @selected selected
        ON selected.patient_id = s.patient_id AND selected.analysis_id = sam.analysis_id
    FOR JSON PATH
), '[]')) AS sequences,
JSON_QUERY(COALESCE((
    SELECT DISTINCT sam.analysis_id, sam.sequence_id
    FROM seq_ana_maps sam
    INNER JOIN sequences seq ON seq.id = sam.sequence_id
    INNER JOIN samples s ON s.id = seq.sample_id
    INNER JOIN @selected selected
        ON selected.patient_id = s.patient_id AND selected.analysis_id = sam.analysis_id
    FOR JSON PATH
), '[]')) AS seq_ana_maps,
JSON_QUERY(COALESCE((
    SELECT DISTINCT a.id
    FROM analyses a
    INNER JOIN @selected selected ON selected.analysis_id = a.id
    FOR JSON PATH
), '[]')) AS analyses,
JSON_QUERY(COALESCE((
    SELECT sv.id, sv.variant_id, sv.reference_allele, sv.alt_allele,
        sv.variant_type, sv.chromosome, sv.start_position, sv.end_position
    FROM simple_variants sv
    WHERE sv.variant_id IN (SELECT variant_id FROM #occurrences)
    FOR JSON PATH
), '[]')) AS simple_variants,
JSON_QUERY(COALESCE((
    SELECT o.id, o.variant_id, o.analysis_id FROM #occurrences o FOR JSON PATH
), '[]')) AS analysis_specific_variants,
JSON_QUERY(COALESCE((
    SELECT d.annotation_index AS [index], ann.id, ann.annotation_name, ann.annotation_value
    FROM #dictionary d
    INNER JOIN annotations ann ON ann.id = d.annotation_id
    FOR JSON PATH
), '[]')) AS annotations,
JSON_QUERY(COALESCE((
    SELECT sh.variant_id,
        JSON_QUERY('[' + STRING_AGG(CAST(d.annotation_index AS varchar(max)), ',') + ']') AS ids
    FROM #shared sh
    INNER JOIN #dictionary d ON d.annotation_id = sh.annotation_id
    GROUP BY sh.variant_id
    FOR JSON PATH
), '[]')) AS variant_annotations,
JSON_QUERY(COALESCE((
    SELECT l.occurrence_id,
        JSON_QUERY('[' + STRING_AGG(CAST(d.annotation_index AS varchar(max)), ',') + ']') AS ids
    FROM #links l
    INNER JOIN #dictionary d ON d.annotation_id = l.annotation_id
    WHERE NOT EXISTS (
        SELECT 1 FROM #shared sh
        WHERE sh.variant_id = l.variant_id AND sh.annotation_id = l.annotation_id
    )
    GROUP BY l.occurrence_id
    FOR JSON PATH
), '[]')) AS occurrence_annotations
FOR JSON PATH, WITHOUT_ARRAY_WRAPPER
) AS payload;
