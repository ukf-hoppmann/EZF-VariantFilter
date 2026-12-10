DECLARE @patient uniqueidentifier = TRY_CONVERT(uniqueidentifier, @p1);

SELECT COALESCE((
    SELECT
        a.id AS analysis_id,
        a.created_at,
        a.start_of_analysis,
        a.date_of_report,
        JSON_QUERY((
            SELECT p.pipeline_name AS name, p.pipeline_version AS version
            WHERE p.id IS NOT NULL
            FOR JSON PATH, WITHOUT_ARRAY_WRAPPER, INCLUDE_NULL_VALUES
        )) AS pipeline,
        JSON_QUERY((
            SELECT rg.reference_genome_name AS name
            WHERE rg.id IS NOT NULL
            FOR JSON PATH, WITHOUT_ARRAY_WRAPPER, INCLUDE_NULL_VALUES
        )) AS reference_genome,
        JSON_QUERY(COALESCE((
            SELECT DISTINCT s.sample_id, s.sample_type, s.tissue_type, s.tumor_cell_content
            FROM seq_ana_maps sam
            INNER JOIN sequences seq ON seq.id = sam.sequence_id
            INNER JOIN samples s ON s.id = seq.sample_id
            WHERE sam.analysis_id = a.id
            ORDER BY s.sample_id
            FOR JSON PATH, INCLUDE_NULL_VALUES
        ), '[]')) AS samples,
        CASE WHEN EXISTS (
            SELECT 1
            FROM analysis_specific_variants asv
            INNER JOIN simple_variants sv ON sv.variant_id = asv.variant_id
            WHERE asv.analysis_id = a.id
        ) THEN CAST(1 AS bit) ELSE CAST(0 AS bit) END AS has_snv_data
    FROM analyses a
    LEFT JOIN pipelines p ON p.id = a.pipeline_id
    LEFT JOIN reference_genomes rg ON rg.id = a.reference_genome_id
    WHERE a.id IN (
        SELECT sam.analysis_id
        FROM samples s
        INNER JOIN sequences seq ON seq.sample_id = s.id
        INNER JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
        WHERE s.patient_id = @patient
    )
    FOR JSON PATH, INCLUDE_NULL_VALUES
), '[]') AS payload;
