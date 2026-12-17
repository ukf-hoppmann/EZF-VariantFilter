# Classes

<!-- Current state only. Only the main types; helpers and request/response
types are left out. -->

## Layers

```mermaid
flowchart TB
    Lib[lib.rs<br/>VariantFilter: IPlugin] --> Api
    Api --> App[Application<br/>use cases, caches, filter engine]
    Api --> Adp[Adapters<br/>Molgen, settings file]
    Adp -->|implements ports of| App
    App --> Dom[Domain<br/>data types and rules]
    Adp --> Dom
    Adp --> Sup[Support<br/>embedded SQL]
```

## Main types

```mermaid
classDiagram
    direction LR

    class VariantFilter {
        <<IPlugin>>
        session_cache
        settings
        handle_endpoint()
    }
    class Api {
        <<module>>
        manifest()
        handle()
        error_response()
    }

    class SessionCache {
        raw() filtered()
        table_view() state()
    }
    class SnvLoadSource {
        <<port>>
        check()
        load()
    }
    class MolgenSnvSource {
        <<adapter>>
    }
    class FilterFactory {
        from_settings()
    }
    class IFilter {
        <<trait>>
        complexity()
        evaluation()
        required_annotations()
    }
    class FilterMain {
        run()
    }
    class SnvDataset {
        raw_data
        variant_map
    }
    class SnvLookups
    class FilterSettings
    class VariantFilterError {
        <<enum>>
    }

    VariantFilter --> SessionCache : owns
    VariantFilter --> Api : handle()
    Api --> SessionCache : store traits
    Api --> FilterFactory
    Api --> MolgenSnvSource : wires
    MolgenSnvSource ..|> SnvLoadSource
    FilterFactory --> IFilter : creates
    FilterMain o-- IFilter
    SessionCache o-- SnvDataset : Arc
    SessionCache o-- SnvLookups : Arc
    SnvLookups ..> SnvDataset : derived from
    FilterFactory ..> FilterSettings
    Api ..> VariantFilterError : translates
```

## Filter engine

```mermaid
classDiagram
    direction LR
    class IFilter {
        <<trait>>
        complexity()
        evaluation()
    }
    class VariantFilter {
        <<trait>>
        keep(candidate)
    }
    class SetFilter {
        <<trait>>
        apply(set)
    }
    IFilter ..> VariantFilter : PerVariant
    IFilter ..> SetFilter : WholeSet
    VariantFilter <|.. PanelGeneFilter
    VariantFilter <|.. LookupGeneFilter
    VariantFilter <|.. ReadDepthFilter
    VariantFilter <|.. ImpactFilter
    VariantFilter <|.. CustomColumnFilter
    VariantFilter <|.. MoiVariantFilter
    SetFilter <|.. CompHetFilter
```

A new filter is one type plus one entry in `FilterFactory`.

## Data model

```mermaid
classDiagram
    direction LR
    class SnvDataset {
        try_from_raw_data()
    }
    class SnvRawData {
        patients, samples, sequences
        analyses, simple_variants, annotations
        validate()
    }
    class VariantMap {
        variant → patient → occurrences
    }
    class SnvLookups {
        build()
    }
    SnvDataset *-- SnvRawData : authoritative records
    SnvDataset *-- VariantMap : derived index, ids only
    SnvLookups ..> SnvDataset : built once per load
```
