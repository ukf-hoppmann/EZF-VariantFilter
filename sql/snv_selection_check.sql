-- @p1: JSON text, an array of {"patient_id": <uuid>, "analysis_id": <uuid>} (the chosen pairs of
-- POST /loadSnvData). One column `payload`: a JSON array with one verdict per pair, in the order
-- of the request: {patient_id, analysis_id, belongs_to_patient, has_snv_data}.
--   belongs_to_patient: samples(patient_id) -> sequences -> seq_ana_maps(analysis_id) links them;
--                       an unknown analysis does not belong to any patient (false).
--   has_snv_data:       the analysis has a row in analysis_specific_variants whose variant has a
--                       simple_variants record (the rule of has_snv_data in patient_analyses.sql).
SELECT COALESCE((
    SELECT
        pair.patient_id,
        pair.analysis_id,
        CASE WHEN EXISTS (
            SELECT 1
            FROM samples s
            INNER JOIN sequences seq ON seq.sample_id = s.id
            INNER JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
            WHERE s.patient_id = pair.patient_id AND sam.analysis_id = pair.analysis_id
        ) THEN CAST(1 AS bit) ELSE CAST(0 AS bit) END AS belongs_to_patient,
        CASE WHEN EXISTS (
            SELECT 1
            FROM analysis_specific_variants asv
            INNER JOIN simple_variants sv ON sv.variant_id = asv.variant_id
            WHERE asv.analysis_id = pair.analysis_id
        ) THEN CAST(1 AS bit) ELSE CAST(0 AS bit) END AS has_snv_data
    FROM OPENJSON(@p1) AS item
    CROSS APPLY OPENJSON(item.value) WITH (
        patient_id uniqueidentifier '$.patient_id',
        analysis_id uniqueidentifier '$.analysis_id'
    ) AS pair
    WHERE pair.patient_id IS NOT NULL AND pair.analysis_id IS NOT NULL
    ORDER BY CONVERT(int, item.[key])
    FOR JSON PATH
), '[]') AS payload;
