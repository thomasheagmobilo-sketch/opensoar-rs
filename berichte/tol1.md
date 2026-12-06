# tol1: Toleranz-Vergleicher (06.12.2026)

Commit 97909f6 (Baum opensoar_rs_tol1). Kein Modul gelockert, keine toleranz/*.tsv eingecheckt.

Selbsttests: vergleich/toleranz_test.py, 37 Tests gruen; Rot-Nachweis: 25 absichtliche Logikfehler in Kopien von toleranz.py, jeder macht die Suite rot.

Abnahme (SUMME ohne tsv, 2000 Eingaben): karte1_proj 0/0, math 0/0, engine_glide 0/0 (vorher per git stash = nachher).
k1_wind: NICHT gemessen, Referenztreiber ref/drv_k1_wind links nicht (Referenzbibliothek ohne Computer-Objekte; Neubau im Baum nicht durchgelaufen). Der Weg ohne tsv ist aber derselbe awk-Zweig wie bei den drei anderen.
Probe exakt-tsv (karte1_proj): SUMME 0, TOLERIERT 0.
Probe Mutant breitenklemme (karte1_proj) mit ulp-4-tsv (alle Felder bzw. nur proj 3): SUMME 290, bleibt rot; abstand.py: Faktor 2.3e18 bzw. 2.5e14 fuer die ulp-Regel, exakte Felder inf; mutant_messung.sh zeigt "inf ok". Temporaere tsv entfernt.

Offen: k1_wind-Abnahme; Hash-Ausgaben und Invarianten rust-seitig; Pflicht-Mutant-Erzeugung je gelockertem Feld; gegenversuch.yml nicht per YAML-Parser validiert.
