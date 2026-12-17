-- @p1: JSON text, an array of {"patient_id": <uuid>, "analysis_id": <uuid>} (the chosen analysis of
-- each patient, in the order of the patients). Nothing is chosen here: exactly these pairs load.
-- Only the columns the plugin reads are selected (no created_at, changed_at, created_by, hashes,
-- tool, QC or metadata). Add a column back here and in Domain/RawData.rs when it is needed.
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
    SELECT DISTINCT sv.id, sv.variant_id, sv.reference_allele, sv.alt_allele,
        sv.variant_type, sv.chromosome, sv.start_position, sv.end_position
    FROM simple_variants sv
    INNER JOIN analysis_specific_variants asv ON asv.variant_id = sv.variant_id
    INNER JOIN @selected selected ON selected.analysis_id = asv.analysis_id
    FOR JSON PATH
), '[]')) AS simple_variants,
JSON_QUERY(COALESCE((
    SELECT DISTINCT asv.id, asv.variant_id, asv.analysis_id
    FROM analysis_specific_variants asv
    INNER JOIN simple_variants sv ON sv.variant_id = asv.variant_id
    INNER JOIN @selected selected ON selected.analysis_id = asv.analysis_id
    FOR JSON PATH
), '[]')) AS analysis_specific_variants,
JSON_QUERY(COALESCE((
    SELECT DISTINCT ann.id, ann.annotation_name, ann.annotation_value
    FROM annotations ann
    INNER JOIN annotation_maps am ON am.annotation_id = ann.id
    INNER JOIN analysis_specific_variants asv ON asv.id = am.analysis_specific_variant_id
    INNER JOIN simple_variants sv ON sv.variant_id = asv.variant_id
    INNER JOIN @selected selected ON selected.analysis_id = asv.analysis_id
    FOR JSON PATH
), '[]')) AS annotations,
JSON_QUERY(COALESCE((
    SELECT DISTINCT am.annotation_id, am.analysis_specific_variant_id
    FROM annotation_maps am
    INNER JOIN analysis_specific_variants asv ON asv.id = am.analysis_specific_variant_id
    INNER JOIN simple_variants sv ON sv.variant_id = asv.variant_id
    INNER JOIN @selected selected ON selected.analysis_id = asv.analysis_id
    FOR JSON PATH
), '[]')) AS annotation_maps
FOR JSON PATH, WITHOUT_ARRAY_WRAPPER
) AS payload;
