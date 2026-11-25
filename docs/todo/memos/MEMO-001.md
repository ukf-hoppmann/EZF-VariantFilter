# MEMO-001
Uid: 2d8fa8f0-253e-457f-a911-a1675614c031
Summary: Offene Klärungspunkte zum Plugin-Core mit dem Backend-Team (ab 24.11.)
Status: done
Topic:
Review: 2026-11-24T08:00:00Z
Mode: any
Created: 2026-11-12T14:23:38.123788Z
Updated: 2026-11-12T14:23:38.123788Z
Archived: false
Deleted:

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

## Ergebnis (2026-11-23)

1. **Cancellation-Token:** Der Host kann jederzeit einen Cancel senden. Das
   Plugin prüft das selbst, bei langen Prozessen an strategischen Stellen, und
   bricht dann selbstständig und ordentlich ab (z. B. den Cache nicht
   überschreiben, sodass der alte Stand bleibt). Zurückgegeben wird, dass
   abgebrochen wurde. Umsetzung: TASK-016, Regel R-CONC-5.
2. **Diagnosedetails:** Die Meldungen laufen ins Backend-Log und dienen der
   leichteren Fehlerdiagnose. Die Regel R-SEC-2 bleibt unverändert.
