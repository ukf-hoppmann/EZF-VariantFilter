# Interfaces

<!-- Index of the interface docs for the AI: how things are done (APIs, file
formats, shared building blocks). Always English and current-state only. One
line per file below interfaces/, each with a link; add the line when you add
the file. A file X.md may sit next to a folder X/ with its parts. Catalogs
list the reusable building blocks of one owner (start them from catalog.md),
single interfaces start from interface.md. What is mandatory is decided in
architecture.md and its scopes, not here. -->

| File | Covers |
|---|---|
| [interfaces/error-handling.md](interfaces/error-handling.md) | The shared error enum `VariantFilterError`, the one translation to status, code, and message in `Api`, and the rules for adding an entry |
| [interfaces/filter-contract.md](interfaces/filter-contract.md) | The typed filter request `FilterSettings`, its validation, the evaluation order, the inheritance (MOI) rules, Gene-MOI/Stringent, and derived values for `POST /filterSnvData` |
| [interfaces/table-view.md](interfaces/table-view.md) | `GET /getSnvTable` and `GET /getSnvColumns`: the column definition, the table query of the UI, the columns and expressions, the table view cache, the page response, and the reusable building blocks of `Application/table_view` |
| [interfaces/snv-load.md](interfaces/snv-load.md) | `POST /loadSnvData` and `GET /getPatientAnalyses`: request and response fields, the selection check of the chosen analyses, cancellation, atomic publication, generations, and session reset |
