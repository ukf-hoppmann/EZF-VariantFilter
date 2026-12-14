# Data flow

<!-- Current state only. -->

One flowchart per endpoint. All of them run behind `Api::handle` and work on
the session cache of the calling session (see [cache](cache.md)).

## `POST /loadSnvData`

```mermaid
flowchart LR
    Api[Api: load_snv_data] --> Load[load_snvs_with]
    Load -->|validate request,<br/>begin_load| Raw[(raw)]
    Load -->|SnvLoadSource port:<br/>check pairs, then load| Molgen[Molgen adapter]
    Molgen --> DB[(MolgenDB)]
    DB -->|JSON payload| Load
    Load --> Norm[normalize_snv_payload<br/>→ SnvRawData]
    Norm --> DS[SnvDataset.try_from_raw_data<br/>validate + VariantMap]
    DS --> LK[SnvLookups.build]
    LK -->|publish: raw + state<br/>filtered, table_view cleared| Raw
```

The check of the chosen pairs runs before the ticket; a refused selection takes none. A failed or
cancelled load aborts its ticket; the previous dataset stays untouched.

## `POST /filterSnvData`

```mermaid
flowchart LR
    Api[Api: filter_snv_data] --> Null{body null?}
    Null -->|yes, reset| Reset[clear applied filter<br/>and filtered result]
    Null -->|no| Run[run_filter_with]
    Raw[(raw)] --> Run
    Run --> Fac[FilterFactory<br/>list of IFilter]
    Fac --> Main[FilterMain<br/>cheap filters first,<br/>blocks of candidates,<br/>COMP_HET as own stage]
    Main -->|surviving occurrence ids| Fil[(filtered)]
    Main -->|applied settings| State[(state)]
    Main --> Resp[FilterOutcome<br/>source, count, generation]
```

## `GET /getSnvTable`

```mermaid
flowchart LR
    Api[Api: get_snv_table] --> Q[parse table query<br/>filter + sort + row range]
    State[(state)] --> Src{applied filter?}
    Src -->|no: loaded| Rows[all loaded variants]
    Src -->|yes: filtered| Fil[(filtered)]
    Fil -.->|expired: run filter again| Run[run_filter_with]
    Run --> Fil
    Fil --> Rows2[variants of the result]
    Rows --> Build[build_table_view<br/>column filters, one sort]
    Rows2 --> Build
    Q --> Build
    Build -->|ordered row ids| TV[(table_view)]
    TV --> Page[TablePageResponse<br/>rows read by lookup + generation]
    Raw[(raw)] --> Page
```

An existing `table_view` is reused when load generation, source, and table
query are the same.

## `GET /getSnvState`

```mermaid
flowchart LR
    Api[Api: get_snv_state] --> Snap[StateCache.snapshot<br/>one lock]
    Raw[(raw)] --> Snap
    State[(state)] --> Snap
    Snap --> Resp[build_state_response<br/>loading / loaded patients / applied filter]
```

The answer is always 200 except for an owner mismatch; "nothing loaded" is an
answer, not an error.
