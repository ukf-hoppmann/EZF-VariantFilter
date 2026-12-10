# EZF-Backend core rules (copy)

Unchanged copies of the EZF-Backend plugin documentation. They are the binding
plugin specification for VariantFilter (see `docs/development/architecture.md`).

- Source: repository `ukf-hoppmann/EZF-Backend`, branch `Development`,
  commit `cde254e` (2026-12-10), folder `docs/`.
- Copied: 2026-12-10.
- Files: `DOMAIN_PLUGIN_COOKBOOK.md`, `REST_API_ARCHITECTURE.md`,
  `DATABASE_PLUGIN_ARCHITECTURE.md`, each with its German version `*_DE.md`.

Rules for these files:

- Do not edit them. They belong to the backend team; corrections happen in the
  EZF-Backend repository.
- To update, copy the current files from the backend again and change the
  source commit and date above.
- Paths inside the documents (`UserApi/…`, `Plugin-Platform/…`, `Plugins/…`)
  refer to the EZF-Backend repository, not to this one.
- Known deviations of the copied state: none in substance. The documents name
  the SDK pin `ee994ace` for VariantFilter, which is the pin of this
  repository, and `PLUGIN_CONTRACT_VERSION = 12` throughout. The English
  cookbook repeats the paragraph on `display_handling` (section on errors);
  the German version has it once.
