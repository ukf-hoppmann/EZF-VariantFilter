# Cache

<!-- Current state only. Limits and defaults: see ../configuration.md. -->

All session data is in memory and belongs to the plugin instance. One
`SessionCache` holds one entry per opaque `session_id`; every access checks the
owning `user_id`.

## Structure

```mermaid
flowchart TB
    SC[SessionCache<br/>one lock, bounded number of sessions] --> E1[Entry session A]
    SC --> E2[Entry session B]
    E1 --> T[active load ticket<br/>generation counter]
    E1 --> Raw[raw<br/>SnvDataset + SnvLookups<br/>shared by Arc]
    E1 --> Fil[filtered<br/>occurrence ids only]
    E1 --> TV[table_view<br/>row ids only]
    E1 --> St[state<br/>load facts + applied filter]
    Fil -.depends on.-> Raw
    TV -.depends on.-> Raw
    St -.written with.-> Raw
```

| Sub-cache | Holds | Written by | Own timer | Memory budget |
|---|---|---|---|---|
| `raw` | Dataset and lookups of the last load | `/loadSnvData` | optional | none |
| `filtered` | Surviving occurrence ids, settings fingerprint | `/filterSnvData`, `/getSnvTable` (rebuild) | optional | yes |
| `table_view` | Ordered row ids, query fingerprint | `/getSnvTable` | optional | yes |
| `state` | Patients and warnings of the load, applied filter | load, filter run, reset | optional | none |

The access to each sub-cache is its own store trait (`SnvCacheStore`,
`FilteredResultCacheStore`, `TableViewCacheStore`, `StateCacheStore`).
Everything that spans several sub-caches happens inside the cache under one
lock.

## What replaces or clears what

```mermaid
flowchart LR
    Load[new load published] -->|replaces| Raw[raw + state]
    Load -->|clears| Fil[filtered]
    Load -->|clears| TV[table_view]
    Filter[filter run] -->|writes together| FS[filtered + applied filter]
    Reset[filter body null] -->|clears| FS2[filtered + applied filter]
    Table[new table query<br/>or other source] -->|replaces| TV2[table_view]
    Close[on_session_closed] -->|removes| Entry[whole entry]
    Unload[on_unload] -->|removes| All[all entries]
```

A failed load or filter run changes nothing. A result written for another
dataset than the current one is dropped.

## Load ticket

```mermaid
sequenceDiagram
    participant A as load_snvs_with
    participant C as raw store
    A->>C: begin_load (new ticket, generation)
    Note over C: the previous dataset stays readable
    A->>A: read DB, normalize, validate, build lookups
    alt success
        A->>C: publish(ticket, dataset, lookups, facts)
        Note over C: ticket still current?<br/>raw + state replaced, rest cleared
    else failure
        A->>C: abort_load(ticket)
    end
```

A stale ticket cannot overwrite newer data; a ticket older than the session
timer counts as dead.

## Reuse of cached results

```mermaid
flowchart LR
    Req[request] --> G{generation of the<br/>cached entry = raw?}
    G -->|no| Drop[treated as not found,<br/>built again]
    G -->|yes| F{fingerprint matches?<br/>settings / table query}
    F -->|no| Build[build again, replace]
    F -->|yes| Use[use cached ids]
```

## Lifetime and limits

- **Session timer:** idle timer of the whole entry (default 30 minutes). When
  it runs out the entry is removed, unless a load is in progress.
- **Sub-cache timer:** a number of minutes or `session` (no timer of its own,
  the default). An expired sub-cache is cleared alone.
- **Number of sessions** is bounded; the least recently used session without a
  running load is evicted first.
- **Memory budget** for `filtered` and `table_view`, each over all sessions;
  `raw` has none (a load above 10,000 variants is only logged).
- Every read or successful write renews the timers.
- A request keeps the `Arc` of the dataset it started with, even if a newer
  load replaces the entry meanwhile.
