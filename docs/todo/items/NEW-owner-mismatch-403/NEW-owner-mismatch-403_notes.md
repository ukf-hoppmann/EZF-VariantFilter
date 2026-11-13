# NEW-owner-mismatch-403 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Umsetzungsplan mit Tests zuerst erstellen und dem Projektinhaber vorlegen; vorher entscheiden, ob alle drei Stellen oder nur /filterSnvData geändert werden.
- Open:
  - Nur /filterSnvData oder auch /getSnvCache und das Veröffentlichen des Filterergebnisses auf 403 umstellen (2026-11-13)
  - Eigener Code für die Fälle oder die vorhandenen Codes verwenden, z. B. variant_filter_owner_mismatch (2026-11-13)
- Decided:
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag und sonst nicht verfolgt würde (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Anlass und Codebefund (064d10f9e6d8)

## 2026-11-13 — Anlass und Codebefund

### Discussed

- Herkunft: In TASK-014 wurde load_snv_data auf Status je Fehlerart umgestellt (R-ERR-2: 4xx für Client-Fehler, 5xx nur intern, kein pauschales 500). Dabei fiel auf, dass filter_snv_data einen fremden Cache-Eintrag weiterhin als 500 meldet. Der Befund wurde in TASK-014 bewusst nicht geändert (außerhalb des Auftrags) und dort als „weiterhin offen“ vermerkt.
- Codebefund (src/Api/mod.rs, Stand main 0e1dfe2):
  - filter_snv_data (Zeile ca. 284): cache_entry.user_id != principal.user_id → PluginEndpointError::internal("snv_cache_owner_mismatch", …), also 500.
  - get_snv_cache: current_cache_response liefert bei fremdem Eintrag SnvCacheAccessError::OwnerMismatch (cache.rs:387); der Handler bildet jeden Fehler auf 500 variant_filter_cache_failed ab.
  - filtered_cache_error: FilteredCacheError::OwnerMismatch fällt in den Pauschalzweig 500 variant_filter_result_cache_failed.
  - load_snv_data macht es bereits richtig: SnvLoadError::OwnerMismatch → 403 variant_filter_owner_mismatch.
- Einordnung: Der Fall tritt nur auf, wenn eine session_id unter einem anderen Benutzer wiederverwendet wird. Das ist ein Zugriffsfehler des Clients bzw. der Session-Zuordnung und kein interner Fehler; 403 entspricht dem Verhalten beim Laden. Die Meldung darf keine Patienten- oder Variantendaten enthalten (R-SEC-2).

### Decided

- Eigener Task statt Nachtrag in TASK-014 (abgeschlossen) oder TASK-010 (andere Absicht).

### Open

- Umfang: nur /filterSnvData (kleinster Schritt) oder alle drei Stellen für ein einheitliches Verhalten; Empfehlung: alle drei, weil dieselbe Regel gilt und die Änderung je Stelle klein ist.
- Code der Fehler: Empfehlung ein gemeinsamer Code variant_filter_owner_mismatch wie beim Laden.
