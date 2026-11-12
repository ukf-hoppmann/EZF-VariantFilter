# EZF-Backend core rules (copy)

Unchanged copies of the EZF-Backend plugin documentation. They are the binding
plugin specification for VariantFilter (see `docs/development/architecture.md`).

- Source: repository `ukf-hoppmann/EZF-Backend`, branch `DynamicRestAPI`,
  commit `9750cde` (2026-11-10), folder `docs/`.
- Copied: 2026-11-12.
- Files: `DOMAIN_PLUGIN_COOKBOOK.md`, `REST_API_ARCHITECTURE.md`,
  `DATABASE_PLUGIN_ARCHITECTURE.md`, each with its German version `*_DE.md`.

Rules for these files:

- Do not edit them. They belong to the backend team; corrections happen in the
  EZF-Backend repository.
- To update, copy the current files from the backend again and change the
  source commit and date above.
- Paths inside the documents (`UserApi/…`, `Plugin-Platform/…`, `Plugins/…`)
  refer to the EZF-Backend repository, not to this one.
- Known deviations of the copied state: the documents name the SDK pin
  `f7ba132b` for VariantFilter, VariantFilter pins `e7053b0`; the cookbook
  names `PLUGIN_CONTRACT_VERSION` once as 9 and once as 8.
