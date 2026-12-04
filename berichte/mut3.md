# mut3: Mutationstest device_drivers (devdrv2-10) und vlimi (vl_*, imi_*, decl)

Verfahren: vergleich/mutation/mut3.py + einzel3.sh (Kopie von mut.py/einzel.sh, Einzel-Binary-Build je Mutant, eigenes TMPDIR). Mutationsarten: Vergleichsoperatoren, Konstanten +-1 (auch Hex/Bytekonstanten, Start-/Trennbytes), Pruefsummenpruefung -> true, Zweig negieren, Anweisung loeschen (`/* del */`), Rueckgabewert. Je Mutant eigener cargo build und bitgenauer cmp Referenz gegen Rust-Treiber. Rot = Abweichung > 0 oder Absturz/Hang. Roh = im Lauf erkannt/kompiliert; bereinigt = (erkannt + belegt aequivalent)/kompiliert. vlimi: Screening mit Teilbestand, Ueberlebende gegen die volle Eingabe nachgeprueft.

| Gruppe | kompiliert | erkannt im Lauf | nachtraeglich rot | aequivalent (belegt) | roh | bereinigt |
|---|---|---|---|---|---|---|
| devdrv2-10 (67) | 67 | 59 | 3 (atr833:87, ar62xx:174, cai302:565) | 5 | 88 % | 67/67 |
| vlimi (62) | 62 | 46 | 10 (9 volle Eingabe, vlconv:382 neu) | 6 | 74 % | 62/62 |
| gesamt | 129 | 105 | 13 | 11 | 81 % | 129/129 |

Je Modul (kompiliert/erkannt im Lauf): devdrv10 6/6, devdrv2 12/11, devdrv3 8/6, devdrv4 5/5, devdrv5 5/4, devdrv6 5/5, devdrv7 5/4, devdrv8 6/6, devdrv9 15/12, vlimi 62/46.

## Ueberlebende des Laufs (24) und Behandlung
Testfaelle ergaenzt (Mutant rot, echter Code 0 Abweichungen):
- atr833.rs:87 (`s += 1` geloescht): gen_devdrv3.py, arx-Rahmen mit gueltiger XOR-Pruefsumme == STX (2100 Zeilen).
- ar62xx.rs:174 (`rec_buf_len = 0` geloescht): gen_devdrv5.py, Rahmen mit falschem 2. Kopfbyte und gueltiger CRC, danach af/sf (Frequenz wird erst beim Senden sichtbar).
- cai302.rs:565 (put_ballast 100 -> 101 ms): gen_devdrv9.py, ws 1:101 / 1:100 / 1:102 / 2:50 vor mc/bugs/ballast.
- vl_vlconv.rs:382 (`p + 2 >= end` -> false): Treiberargument c_vlconv 2/3 = Fuellbyte 0xff wie read_bulk im Betrieb (drv_vlimi.rs und drv_vlimi.cpp), gen_vlimi.py Praefixe mit Pad ff. Referenz neu gebaut.
- vl_dbbconv.rs:45/50/77/141/144 (144 = Endlosschleife), vl_vlapi2.rs:271/274/277/290: gegen die volle Eingabe rot (ohne Aenderung).

Aequivalent mit Beleg (Port Datei:Zeile / Original):
- decl.rs:103 month 0->1: flarm_logger.rs:20-32, 205-209; cai302.rs:872-878; Datum bei Fehlschlag nie gelesen (Original-Struct RecordedFlight.hpp nicht belegt).
- atr833.rs:59 `<`->`<=`: atr833.rs:137 (len>=3); Original ATR833/Protocol.hpp:40, Device.cpp:50.
- cailnav.rs:87 100->101: Satz max ca. 26 Zeichen (cailnav.rs:39-46; CaiLNav.cpp:65-78, :131).
- cai302.rs:344 `>=0`->`>=1`: einziger Aufrufer cai302.rs:1083 `n != this_block`, this_block>=1; Manage.cpp:104-106, Protocol.cpp:316-317.
- cai302.rs:194 Ok(-1)->Ok(-2): Aufrufer testen >0/==SIZE/>=0 (cai302.rs:283, 310-327, 343); Protocol.cpp:92-93.
- imi_protocol.rs:178: toter Zweig, flash_read liefert nur Ok(true)/Err (imi_communication.rs:172-205; Communication.cpp:160-178).
- vl_protocol.rs:191 `dle_r = true`: tote Zuweisung nach `ende = true` (Volkslogger/Protocol.cpp:236-237).
- vl_vlconv.rs:183, :186: IGCFILE_VERSION=424 (Zeile 48) setzt fdt bei version>=422 immer auf [0;3] (Zeile 180), Klammerungen tot.
- vl_vlconv.rs:389: abgeschnittener POS-Satz hat l>=9 (Zeile 46), danach p += l, Schleifenkopf p>=end -> return 0.
- vl_vlconv.rs:276 `&&`->`||`: nur unter UB-Vorbedingung unterscheidbar (Flug ohne HDR-Satz, IGCHEADER.A[10] im Original unitialisiert, vlconv.cpp:273-294, vom Generator ausgespart). Schwaechste Aequivalenz.

## Hinweise
- Treiber-Aenderung drv_vlimi.rs ist nur der Testtreiber (Argument 2), Port-Bibliothek unveraendert (git diff auf device_drivers/src/*.rs ohne bin leer).
- Beobachtung: vlconv-Eingaben ohne Rueckgabe-Fuellung 0xff verdeckten bisher Grenzpruefungen; Nachtest mit Pad ff ist jetzt im Bestand.
