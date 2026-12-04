# Versuch Cpp2Rust (regelbasierter C++->Rust-Übersetzer ohne KI), 01.12.2026

Werkzeug: github.com/Cpp2Rust/cpp2rust (MIT, PLDI 2026), Stand 1d7141d, gebaut mit Homebrew llvm@23 in /Volumes/Arbeit/bau/cpp2rust_versuch.
Bau: lief nach einer Korrektur (rpath auf librustc_driver der nightly-2026-11-11 am rule-preprocessor).

## Einzeldateien (1–2 s je Datei)
- Engine/Route/RoutePolar.cpp: übersetzt (1633 Zeilen mit Headern), 1x unsupported ==.
- Geo/Math.cpp, Engine/Route/FlatTriangleFanTree.cpp: rc=1, unsupported CXXOperatorCallExpr ==, <=, >=, > (C++20-Vergleichsoperatoren von Angle u. a.).
- RoutePolar allein als Crate gegen libcc2rs: 120 Fehler, erwartbar mangels anderer Übersetzungseinheiten.
- Stil: jedes Objekt Rc<RefCell<..>>, jeder Zeiger Ptr<T>, Methoden über Traits auf Ptr<Self>, Namen mit Nummern (SolveTask_2, NATIVE_TO_INT_20). Kein idiomatisches Rust.

## Ganzes Programm (drv_route.cpp + 367 Quellen aus ref/engine_task_srcs.txt)
- Abbruch nach 7 s, rc=134, keine Ausgabe: "LLVM ERROR: pointers to member functions are not supported", dazu unsupported +=.

## Bewertung
Für OpenSoar derzeit nicht nutzbar: bricht beim ganzen Programm ab; Vergleichsoperatoren auf Angle (zentral in Geo/Engine) fehlen; Ergebnis wäre auch bei Erfolg kein brauchbarer Port (Rc/RefCell überall, Laufzeitkosten, unlesbar). Als Rohentwurf für Agenten kaum hilfreich, weil die Struktur komplett umgebaut werden müsste. Beobachten: das Projekt ist sehr aktiv (Commit am 01.12.2026); in einigen Monaten erneut prüfen.
