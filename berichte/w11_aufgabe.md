# Aufgabe w11: Reward-Routenplaner (Neuentwurf, ohne C++-Vorlage)

Quelle dieser Beschreibung: nur die öffentlichen Kopfkommentare des Planers (Zweck, Parameter, Schalter). Keine Logik, kein SkySight-Bezug.

## Zweck
Punkt-zu-Punkt-Routenplaner für Segelflug: sucht den Weg mit MINIMALER ZEIT von einem Start zu einem festen Ziel über ein „Reward-Feld“ (Steigwerte).
- Höhe ist eine Ressource: Der Flieger gleitet (verliert Höhe) auf Gleitkanten und gewinnt Höhe zurück auf Steigkanten, wo das Reward-Feld nutzbares Steigen meldet.
- A* bevorzugt Wege durch starkes Steigen, weil starkes Steigen das Wiederaufbauen der Höhe billig macht (Zeit = Höhenstufe / Steigrate).

## Ausbaustufen (jede einzeln schaltbar und testbar)
- A: A* über das Reward-Feld, Kosten = Zeit.
- B: zulässige Luftlinien-Heuristik (nie größer als die wahre Restzeit).
- C: Höhen-Dominanz (Pareto-Etiketten je Ort: Höhe, Kosten) plus harte Außenlande-Reserve (jeder Zustand muss ein landbares Ziel erreichen können).
- D: Zeit als dritte Dimension plus Warte-Kanten (optional).

## Eingaben (Schnittstellen als Traits, keine festen Datenquellen)
- Gleitpolare (beste Gleitzahl, Sinken), konstanter Wind, Gleiteinstellungen.
- RewardField: liefert nutzbare Steigrate (m/s) an Ort und Zeit. Quelle beliebig (Test: synthetisches Feld).
- Optional: LandableField (landbare Orte), TerrainField (Gelände für Bodenabstand und Steigdecke), HazardField (zeitabhängig gesperrte Punkte: Luftraum, Absprung, Gewitter), ConfidenceField (0..1, dämpft die Steigrate).

## Parameter (Größen, die der Entwurf festlegen und dokumentieren muss)
Höhenstufe (m), Mindeststeigrate für Steigkante (m/s), horizontales Gitter (m), absolute Steigdecke (m MSL), Knotenobergrenze (Abbruch ohne Lösung), Zeitstufe (s), Zeithorizont, Zentrierverlust je Steigphase (s), Mindestankunftshöhe am Endziel (0 = beliebig), geforderter Bodenabstand je Gleitstrecke.

## Zusatzmodelle
- Risikomodell: höhenabhängiger Zeitzuschlag für niedrige Flüge, Stärke und Auslaufband einstellbar, optional nach Restdistanz/Gleitreichweite skaliert.
- Perkolationsschwelle: Mindestzahl erwarteter nutzbarer Thermiken bei angenommenem Thermikabstand.
- Winddrift im Kreisen (Steigphase versetzt den Ort mit dem Wind).
- Uhr-Versatz (Tagesbeginn) für zeitabhängige Felder; Abbruchmarke (kooperativ).
- Zwischenspeicher einzelner Teilstrecken (Schlüssel: gerasterte Start/Ziel-Punkte, Stunde, Randbedingungen); bei geänderten Randbedingungen leeren.

## Ergebnis
Pfadpunkte (Ort + Höhe), Uhrzeit je Knoten, Gesamtzeit (keine Lösung = Höchstwert), Zahl expandierter Knoten, Abbruchkennzeichen bei Knotengrenze.
Zusätzlich Varianten für Rundflug/Freie Strecke mit Wendepunkten (Ringkandidaten, Verdichtungsrunden) – nur wenn Zeit bleibt, zweiter Schritt.

## Prüfung (eigene Tests, kein C++-Vergleich möglich)
Selbstprüfend: Optimalität gegen vollständige Suche auf kleinen Gittern, Heuristik zulässig, Dominanz ändert das Ergebnis nicht (nur Tempo), Gleiten ohne Feld = Luftlinie mit Wind, Außenlande-Reserve respektiert, Hazard/Bodenabstand lehnen ab, Zwischenspeicher liefert dasselbe wie Neurechnen, Gegenversuche (Mutanten) müssen rot werden.
