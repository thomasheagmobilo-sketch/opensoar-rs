// k23-Pruefhilfe: Analyse-Dialog wird nicht geprueft (nur Deklaration fuer die Quelle).
#pragma once
enum class AnalysisPage { CONTEST, BAROGRAPH };
struct K23Nothing { int GetFlightStats() const { return 0; } };
inline void dlgAnalysisShowModal(int, const Look &, int, K23Nothing &, const int *, const int *, AnalysisPage) {}
