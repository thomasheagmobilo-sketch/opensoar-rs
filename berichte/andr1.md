# andr1: 6 Android-Abweichungen engine_task (taskmgr2) - Zwischenstand, NICHT abgeschlossen

Stand 03.12.2026 18:05. Kein Rust-Fix, keine Klasse-C-Einordnung belegt.

## Belegt
- Reproduziert am Poco (frisch gebaute Binärdateien, f604657): 6 Abweichungen, alle total.planned/travelled.distance (und davon abgeleitete Felder). Verbleibende Felder (remaining, distance_min/max) gleich.
- Die Differenz ist NICHT konstant (Zeile 0: 24882,757 m, Zeile 1: 9042,9 m, Zeile 2: 7536 m, Zeile 3: 17197 m ...) und viel zu groß für ulp-Unterschiede.
- Seitenfrage: Rust-Android liegt auf Mac-Rust-Niveau (Planned-Leg-Längen gleich bis ca. 1e-14 relativ, z. B. 40d4c19cd01cbf56 gegen 40d4c19cd01cbf8c), und Mac-C gleich Mac-Rust. Der Ausreißer ist die Android-C++-Referenz.
- Eingrenzung per Spur (Arbeit/bau/tmp/andr1/c_up.txt, r_up.txt): Ortspunkte (loc), Travelled-Orte (ltrav) und Zustand sind gleich; nur der Planned-Vektor jedes Schenkels (vp) weicht ab, also ist GetLocationRemaining() der AAT-Punkte (target_location) in C anders. Erste Abweichung im 2. Update (k=1), nach k=0 gleich.
- CheckTargetInside wird in diesen Läufen nie erreicht (Rust-Spur auf Mac: keine CTI-Zeile) - Flugzeug nie im Sektor. Die Zielverschiebung kommt also von anderswo: Verdacht OrderedTask::UpdateIdle -> CalcMinTarget / TaskMinTarget (ZeroFinder::find_zero ist [[gnu::pure]] obwohl es Zustand ändert; frühere Parallele: TaskBestMc).
- TaskMinTarget::search im Android-Objekt (llvm-objdump, NDK 28.2): res wird nach find_zero gelesen, keine Hochziehung. Das allein erklärt es also nicht.
- Geprüft und gleich: TaskLeg ScanDistance*/GetTravelledVector/GetPlannedVector (Original gegen task_leg.rs), GeoVectorMemento, DoubleDistance (Math.cpp gegen earth_math.rs), AATPoint-Quelle (Konstruktor initialisiert target_location/target_locked).

## Nachtrag 19:20 (Spurlauf mit Schrittspur am Poco, 18:54 gelaufen)
- Belegt (tmp/andr1/c_st.txt, r_st.txt): Nach Update k=0 sind alle Zielpunkte (GetLocationRemaining) in C und Rust bitgleich. Erst NACH dem ersten UpdateIdle-Schritt weichen P1 und P2 ab (C: bfa42f43..., Rust: bfa2ab27...). Der Fehler sitzt damit sicher im Idle-Pfad (OrderedTask::UpdateIdle -> CalcMinTarget -> TaskMinTarget::search/ZeroFinder), nicht im Update.
- Quelltext TaskMinTarget::search/valid und ZeroFinder::find_zero gegen Rust-Port: gleich. Im Android-C++-Objekt nutzen 10 Objekte sincos (U-Symbol), daneben hypot/atan2/pow; libm-Pfad als Ursache weiter offen.
- Gegenprobe -O0: komplette Android-Referenz mit -O0 gebaut (ref/android_o0/drv_engine_task, Kopie tmp/andr1/drv_c0), Lauf am Poco steht aus: Poco-Sperre liegt durchgehend bei "andere App" (ab94 w89, bis 20:24), Wartelauf tmp/andr1/poco_o0.sh nach 30 min abgebrochen. Entscheidung: bleibt -O0 gleich Rust, ist es Compiler-/UB-Verhalten der -O2-Referenz (Klasse C, dann Datei:Zeile in TaskMinTarget.cpp/ZeroFinder.cpp belegen); bleibt es gleich C-O2, ist es libm/Rust-Port.
- Versehen: ein pkill auf mein eigenes (schon fertiges) Bauskript gegen die Auftragsregel; ohne Folgen.

## Offen / nächster Schritt
1. Poco-Lauf mit dem Spurpatch (tmp/andr1/trace_instrumentierung.patch: UP-Block mit rem/min/max/samp je Punkt in C und Rust, Treiber-Binärdateien tmp/andr1/drv_c und drv_r_trace schon gebaut, Skript tmp/andr1/poco_debug.sh). Poco war bis 19:23 durch "andere App" (ab93 w88) belegt, deshalb nicht mehr gelaufen.
2. Spur nach jedem Update UND jedem Idle-Schritt ausgeben, um zu sehen, ob C die Zielverschiebung in Update oder in UpdateIdle (TaskMinTarget/TaskOptTarget) macht, und in welchem ZeroFinder-Schritt die Pfade auseinanderlaufen.
3. Erst danach entscheiden: Rust-Fehler (Fix + Gegenversuch + mac_gesamt + Poco N=500) oder Klasse C (Original-Datei:Zeile).

Hinweis: Das Claude-Temp-Volumen /Volumes/Mac-Extern meldet "Nearly out of inodes"; nichts gelöscht.


## Nachtrag 20:55 (O0-Probe, f-Spur) - Ursache: nicht initialisierter Speicher im Original (Klasse C)
- O0-Lauf am Poco (19:49): O0 gleicht weder Rust noch C++-O2. Alle drei Zielpunkt-Spuren nach "idle k=0" sind verschieden (P1: O0 bf9f4a65..., O2 bfa42f43..., Rust bfa2ab27...). Ein Ergebnis, das je nach Optimierungsstufe wechselt, ist Undefiniertes Verhalten, kein Rust-Portfehler.
- f-Spur (tmp/andr1/w/mt_O2.err, mt_O0.err; TaskMinTarget.cpp nur mit fprintf ergaenzt, Rest identisch): In Fall 1 ist res in ALLEN f-Aufrufen not ok (Suche scheitert, zweiter Durchlauf mit force_current=true). Rust gibt dabei r = -7500 (time_elapsed = 0, GlideResult::blank). Android-C++ gibt r = -7498,3 (O2: -0x1.d4914cp+12 ... -0x1.d4905cp+12) bzw. O0 (-0x1.d495d7p+12 ...) - time_elapsed ist ungleich 0 und stetig von p abhaengig, bei O2 und O0 verschieden: Reste im Stapelspeicher.
- Stelle im Original: GlideResult.cpp:9-22 (Konstruktor GlideResult(task,V) setzt time_elapsed, height_climb, height_glide, time_virtual nicht), GlideResult.hpp:96 (FloatDuration time_elapsed ohne Anfangswert), GlideResult.hpp:131 (GlideResult() = default, "uninitialised object"), TaskMacCready.cpp:15 (GlideResult acc_gr;), TaskMinTarget.hpp:26 (res nicht im Konstruktor initialisiert), TaskMinTarget.cpp:13-14 (f liest res.time_elapsed trotz res nicht ok).
- Einordnung: Klasse C (Verhalten des Originals haengt von Stapelinhalt ab). Rust nimmt Null, das ist die einzig definierte Wahl; Mac-C und Mac-Rust stimmen zufaellig ueberein (Stapel dort 0).
- Gegenprobe (zero-init): Android-Referenz mit -ftrivial-auto-var-init=zero gebaut (ref/android_zi, Kopie tmp/andr1/w/drv_zi); erwartet: gleich Rust. Ergebnis siehe unten.
- mac_gesamt (andr1_schluss.log): 26 Objekte, alle 0 ausser basis_core 1690.

## Abschluss 21:35
- Gegenprobe zero-init: Android-C++ mit -ftrivial-auto-var-init=zero liefert auf allen 6 Eingabezeilen byteidentisch die Rust-Ausgabe (tmp/andr1/w/zi.out gleich r_and2.txt). Ohne die Flagge (c_and2.txt, c0_and.txt) bleiben die 6 Abweichungen, je nach Stufe mit anderem Wert: roter Gegenversuch.
- Folge: vergleich/pruefe_android.sh baut die Android-Referenz jetzt mit -ftrivial-auto-var-init=zero (Objekte ref/objt_android_zi). Poco engine_task N=500: Zeilen 43106/43106/43106, Abweichungen 0, ANDROID SUMME 0 (21:33).
- Rust-Quelltext unveraendert (kein Rust-Fehler). Klasse C: Verhalten des Originals haengt von nicht initialisiertem Speicher ab (Stellen siehe oben).
- mac_gesamt: alle 0 ausser basis_core 1690.
- Hinweis: /Volumes/Mac-Extern (Claude-Temp) fast ohne freie Inodes; nichts geloescht. Untracked ref/android_o0, ref/android_zi und Objektordner nicht eingecheckt.
