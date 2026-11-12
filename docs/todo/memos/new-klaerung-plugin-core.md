# NEW
Summary: Offene Klärungspunkte zum Plugin-Core mit dem Backend-Team (ab 24.11.)
Status: waiting
Topic:
Review: 2026-11-24T08:00:00Z
Mode: any
Triggers:
Links:

## Klärungspunkte

1. **Cancellation-Token klären** (betrifft TASK-014 R-CONC-5 und TASK-016)

   Der Host übergibt jedem Plugin-Aufruf ein `PluginCancellation`-Objekt, einen
   Abbruch-Merker, den der Host z. B. nach dem Call-Timeout (30 s) oder bei
   Lifecycle-Timeouts (10 s) setzt. Das Plugin muss ihn selbst mit
   `is_cancelled()` abfragen; der Host stoppt nichts hart.

   Problem: ProcessTracker und PatientMaster (und bisher VariantFilter) prüfen
   ihn nur einmal am Anfang von `handle_endpoint`. Läuft die Aufgabe an, wird
   sie bis zum Ende ausgeführt; der Merker hat so kaum Wirkung. Das Cookbook
   (DOMAIN_PLUGIN_COOKBOOK, Abschnitt 9) verlangt dagegen, lange Operationen
   an sicheren Stellen regelmäßig zu prüfen.

   Zu klären: Wie ist der Token gedacht (nur Eintrittsprüfung oder
   regelmäßige Prüfung während der Arbeit)? Wann genau setzt der Host ihn
   (auch bei getrennter Client-Verbindung)? Bricht der Host laufende
   DB-Abfragen selbst ab? Ergebnis entscheidet, ob R-CONC-5 so bleibt und wie
   TASK-016 umgesetzt wird.

2. **Diagnosedetails in Fehlern** (betrifft TASK-014 R-SEC-2)

   `PluginEndpointError` hat neben Code und Nutzermeldung ein optionales
   Diagnosedetail. VariantFilter schreibt dort technische Fehlertexte hinein,
   künftig höchstens DB-UUIDs, wenn sie die Fehlerbehebung erleichtern.

   Zu klären: Gibt der Host (UserApi) das Diagnosedetail an den Client bzw.
   Browser weiter oder nur ins Server-Log?
