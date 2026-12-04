# Welle w8e: FreeVario (devdrv10)

## Umfang
- Original: Device/Driver/FreeVario.cpp 402 Zeilen, FreeVario.hpp 6 Zeilen.
- Rust: device_drivers/src/free_vario.rs 264 Zeilen; Harness drv_devdrv10.rs 283, drv_devdrv10.cpp 154, gen_devdrv10.py 176 Zeilen.
- Uebersetzt: ParseNMEA, PFVParser (M/S, M/U, M/D, B/S, Q/S, F/S, F/C, S/S, A/S), POVParserAndForward, OnSensorUpdate, OnCalculatedUpdate, SendCmd, PutMacCready, PutBugs, PutQNH, Registrierung (Flags 0x180, vom Differenztest bestaetigt).

## Differenztest
`vergleich.sh devdrv10 2000`: 2364 Zeilen (parse, snsr, calc, pmc, pbug, pqnh, reg; Port mit Teilschreiben, Zeitgrenze, Schreibfehler an jeder Stelle der calc-Folge, Abbruch). SUMME Abweichungen: 0.
Der Generator deckt ab: Pruefsumme gueltig/falsch/fehlend/ungueltige Hexzeichen/Gross-Klein/fuehrende Null; zu wenige/zu viele/leere Felder; ungueltige Zahlen, Ueberlaeufe, fehlende Nachkommastellen; alle PFV- und POV-Typen; MC-, Bugs-, QNH-Pfade, Schwellen 5.0/0.0.

## Abdeckung (berichte/abdeckung_devdrv10.txt)
free_vario.rs: Regionen 378, verfehlt 8 (97,88 %); Zeilen 168, verfehlt 4 (97,62 %).
Rest: 4 leere Trait-Pflichtmethoden von NullEnv (sleep, set_progress_range, set_progress_position, set_error_message), Klasse B. Das Original ruft ueber FullWrite nur IsCancelled auf (Operation.hpp, NullOperationEnvironment). Kein Fall im Treiber erreichbar, kein unreachable!, kein coverage(off).

## Gegenversuche (vergleich.sh devdrv10 300)
| Mutation | Abweichungen |
|---|---|
| M1 min-Grenze 5.0 -> 5.1 | 10 |
| M2 max-Grenze 0.0 -> 0.1 | 9 |
| M3 Bugs 100 -> 99 | 37 |
| M4 MCE-Praezision 2 -> 3 | 86 |
| M5 TAS-Umrechnung /1000 -> /1001 | 150 |
| M6 GRS,-1 -> GRS,0 | 79 |
| M7 MOD,C -> MOD,S | 60 |
| M8 QNH senden +1 hPa | 16 |
| M9 M,U Schritt 0.1 -> 0.2 | 24 |
| M10 POV Puffer 4 -> 5 | 12 |
| M11 Bugs senden (1-b) -> b | 15 |
| M12 PFV,B,S Gueltig-Flag entfernt | 24 |
Alle rot; nach Zurueckbauen `vergleich.sh devdrv10 2000`: 0.

## Skysight-Pruefprotokoll
`grep -il skysight`, jeweils 0 Treffer: FreeVario.cpp/.hpp, Device/Util/NMEAWriter.hpp/.cpp, NMEA/InputLine.hpp/.cpp, NMEA/Checksum.hpp/.cpp, Device/Driver.hpp/.cpp, io/CSVLine.hpp/.cpp; zusaetzlich alle 120 Header der Include-Kette von drv_devdrv10.cpp (per clang++ -MM ermittelt). Nicht eingebunden und nie geoeffnet: Interface.hpp, CalculationThread.hpp, Protection.hpp, Input/InputEvents.hpp, Message.hpp, LogFile.hpp; im C++-Harness ersetzt durch leere Stubs in ref/fv_stub (nur Kommentar, kein Code). Kein Skysight-Fund.

## Dokumentierte Abweichungen
1. FREEVARIO_EVENT-Block (InputEvents/Message) nicht uebersetzt: Makro ist in keiner Build-Quelle definiert; POVParserAndForward liefert deshalb immer false. Stubs im C++-Harness entsprechen dem.
2. DerivedInfo als FreeVarioDerived (fuenf gelesene Felder); kein Trait-Impl, weil Senden PResult liefert.
3. printf("%f") mit Betrag >= 1e64 ueberlaeuft im Original den 80-Byte-Puffer (undefiniert); Rust gibt die volle Zahl aus. Generator bleibt unter 1e55.
4. Zeilen mit mehreren '*': macOS-NMEAChecksum und Android-Variante verhalten sich verschieden; Generator erzeugt nie mehr als ein '*'.
5. C++-Referenzbau in w8e mit Objekten aus w8d (OBJ_DIR), voller Referenzbau durch mac_gesamt.

## Schritt 6 (Senden/Deklarieren der Treiber aus w8d)
Nicht bearbeitet (Zeit).
