/// Domain module: the data types of the plugin (Structs and Enums, including the filter and load
/// contract types) together with the rules that create, validate, and transform them (MOI rules,
/// derived-value resolvers, dataset building). It imports no other plugin module.
///
/// This module provides three main sub-modules:
///
/// - [`Annotation`]: Defines annotation types and utilities for interpreting variant annotations
/// - [`RawData`]: Contains raw data structures for representing genetic records and analysis data
/// - [`VariantMap`]: Provides variant mapping and dataset serialization functionality
///
/// # Exported Types
///
/// ## Annotation Types
/// - [`AnnotationKind`]: Enumeration of annotation categories
/// - [`AnnotationValue`]: Individual annotation values
/// - [`AnnotationValuesByName`]: Mapping of annotation names to their values
/// - [`PatientSpecificNames`]: The configured annotation names (or patterns) that differ per patient
/// - [`TypedAnnotationValue`]: Annotation values with type information
/// - [`Zygosity`]: Genetic zygosity states
///
/// ## Raw Data Types
/// - [`AnalysisRecord`]: Represents a genetic analysis
/// - [`PatientRecord`]: Patient information record
/// - [`SampleRecord`]: Biological sample information
/// - [`SequenceRecord`]: Sequence analysis data
/// - [`VariantRecord`]: Genetic variant information
/// - [`SimpleVariantRecord`]: Simplified variant representation
/// - [`Chromosome`]: Chromosome identifiers
/// - [`PatientSex`]: Patient biological sex
/// - [`VariantType`]: Classification of genetic variants
/// - [`SnvRawData`]: Single nucleotide variant raw data container
/// - [`SnvModelError`]: Errors in SNV data modeling
/// - Various key and map record types for data association
///
/// ## Variant Map Types
/// - [`VariantMap`]: Maps variants for efficient querying
/// - [`SnvDataset`]: Dataset of SNV variants
///
/// # Functions
/// - [`annotation_kind`]: Determines the kind of an annotation
/// - [`interpret_annotation`]: Interprets annotation values
/// - [`interpret_annotation_ref`]: The same interpretation, borrowing instead of copying
pub mod Annotation;
pub mod Error;
pub mod Derived;
pub mod SnvFilter;
pub mod SnvLoad;
pub mod Moi;
pub mod Lookups;
pub mod Columns;
pub(crate) mod RawData;
pub(crate) mod Dataset;

pub use Annotation::{
    AnnotationKind,
    AnnotationValue,
    AnnotationValuesByName,
    ImpactSeverity,
    PatientSpecificNames,
    TypedAnnotationValue,
    TypedValueRef,
    Zygosity,
    annotation_kind,
    interpret_annotation,
    interpret_annotation_ref,
};
pub use RawData::{
    AnalysisRecord,
    AnalysisSpecificVariantRecord,
    AnnotationMapKey,
    AnnotationMapRecord,
    AnnotationRecord,
    Chromosome,
    PatientRecord,
    PatientSex,
    SampleRecord,
    SeqAnaMapKey,
    SeqAnaMapRecord,
    SequenceRecord,
    SimpleVariantRecord,
    SnvRawData,
    VariantRecord,
    VariantType,
};
pub use Dataset::{ SnvDataset, VariantMap };
pub use Lookups::{ SnvClass, SnvLookups };
pub use Columns::{ Cell, ColumnGroup, ColumnType, SnvColumn, SnvColumns };
pub use Error::{ FilterSettingsError, SnvModelError, VariantFilterError };
