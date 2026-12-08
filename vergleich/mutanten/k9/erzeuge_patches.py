#!/usr/bin/env python3
# Erzeugt die k9-Mutanten-Patches (Stand: Arbeitsbaum sauber; die Dateien werden nicht veraendert, nur Diffs geschrieben).
import difflib, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M_ = "ueberwachung/src/monitor.rs"
O_ = "ueberwachung/src/operation.rs"
MON, OPR = "k9_monitor", "k9_operation"
UI = '        // un-blank the display, play a sound\n        w.events.push(MonEvent::ResetUserIdle);\n        w.events.push(MonEvent::PlaySound("IDR_WAV_BEEPBWEEP"));\n    }'
M = [  # name, datei, alt, neu, modul
 ("sperre_30s_grenze", M_, "check_update_at(w.now_ns, 30 * SECOND_NS)", "check_update_at(w.now_ns, 30 * SECOND_NS - 1)", MON),
 ("sperre_30s_zu_lang", M_, "check_update_at(w.now_ns, 30 * SECOND_NS)", "check_update_at(w.now_ns, 30 * SECOND_NS + 1)", MON),
 ("sperre_nach_verlassen_nicht_zurueck", M_, "} else {\n            self.max_start_speed_clock.reset();", "} else {\n            ;", MON),
 ("begrenzer_periode_kleiner_gleich", M_, "elapsed >= 0 && elapsed < self.period", "elapsed >= 0 && elapsed <= self.period", MON, "gleich bei elapsed == period ist schedule += period - elapsed = 0, also derselbe Zeitpunkt wie im else-Zweig (RateLimiter.cpp Trigger)"),
 ("begrenzer_erster_aufruf", M_, "elapsed >= 0 && elapsed < self.period", "elapsed > 0 && elapsed < self.period", MON),
 ("begrenzer_verzoegerung_nicht_abgezogen", M_, "period: period - delay,", "period,", MON),
 ("timer_faellig_kleiner", M_, "due_ns <= target", "due_ns < target", MON),
 ("wind_aenderung_statt_modified", M_, "if w.calculated.wind_available.modified(&w.wind.manual_wind_available)", "if w.calculated.wind_available.is_valid()", MON),
 ("advance_nur_neuer_zustand", M_, "(!self.last_need_to_arm || active_index != self.last_active_index)", "(!self.last_need_to_arm)", MON),
 ("advance_index_groesser", M_, "active_index != self.last_active_index", "active_index > self.last_active_index", MON),
 ("advance_arm_taste", M_, "if i == 0 {\n            w.tm.set_task_advance()", "if i == 1 {\n            w.tm.set_task_advance()", MON),
 ("constraints_startindex", M_, "&& c.ordered_task_stats.active_index == 0", "&& c.ordered_task_stats.active_index <= 1", MON),
 ("constraints_gueltige_geschwindigkeit", M_, "if w.basic.ground_speed_available.is_valid()\n                && !settings", "if !settings", MON),
 ("mat_radius", "engine_task/src/observation_zones/cylinder_zone.rs", "pub const MAT_RADIUS: f64 = 1609.344;", "pub const MAT_RADIUS: f64 = 1700.0;", MON),
 ("mat_radius_in_rasterung", "engine_task/src/observation_zones/cylinder_zone.rs", "pub const MAT_RADIUS: f64 = 1609.344;", "pub const MAT_RADIUS: f64 = 1580.0;", MON, "gleich Suchradius wird als ganzzahliger Flachbereich gerundet (Waypoints::GetNearestIf: ProjectRangeInteger, Original Waypoints.cpp:156); 1580 und 1609.344 ergeben denselben Bereich, gemessen: Zweiteilung der Abstandsgrenze liefert bei beiden dist=0.97094 (T)"),
 ("mat_endpunkt_aktiv", M_, "task.get_active_index().wrapping_add(1) == task.task_size()", "task.get_active_index().wrapping_add(2) == task.task_size()", MON),
 ("mat_gleicher_punkt_erneut", M_, "if !w.has_widget(Owner::Mat) && wp.id != self.last_id {", "if !w.has_widget(Owner::Mat) {", MON),
 ("luftraum_ohne_aenderung_pruefen", M_, "if !w.has_widget(Owner::Air) && latest == self.last {", "if latest == self.last {", MON),
 ("luftraum_inside_vertauscht", M_, "fmt255(if state == WarningState::Inside {", "fmt255(if state != WarningState::Inside {", MON),
 ("luftraum_ack_ohne_wiederkehr", M_, "MonEvent::AckWarning(idx) });\n                self.schedule();", "MonEvent::AckWarning(idx) });", MON),
 ("luftraum_inaktive_warnung", M_, "Some(t) if t.active => t.clone(),", "Some(t) => t.clone(),", MON),
 ("ereignisreihenfolge_ton_zuerst", M_, UI, UI.replace("        w.events.push(MonEvent::ResetUserIdle);\n        w.events.push(MonEvent::PlaySound(\"IDR_WAV_BEEPBWEEP\"));", "        w.events.push(MonEvent::PlaySound(\"IDR_WAV_BEEPBWEEP\"));\n        w.events.push(MonEvent::ResetUserIdle);"), MON),
 ("sub_skalierung_erst_teilen", O_, "position.wrapping_mul(self.parent_range) / self.range", "(position / self.range).wrapping_mul(self.parent_range)", OPR),
 ("sub_bereich_saettigend", O_, "end.wrapping_sub(start)", "end.saturating_sub(start)", OPR),
 ("sub_skalierung_gerundet", O_, "position.wrapping_mul(self.parent_range) / self.range", "(position.wrapping_mul(self.parent_range) + self.range / 2) / self.range", OPR),
 ("nocancel_abbruch_durchgereicht", O_, "for NoCancelOperationEnvironment<'_> {\n    fn is_cancelled(&self) -> bool {\n        false", "for NoCancelOperationEnvironment<'_> {\n    fn is_cancelled(&self) -> bool {\n        self.proxy.is_cancelled()", OPR),
 ("nachricht_trenner", O_, 'const SEPARATOR: &str = "; ";', 'const SEPARATOR: &str = ";";', OPR),
 ("schlafzeit_millisekunden", O_, "(duration / 1_000_000) as u32", "(duration / 1_000_001) as u32", OPR),
]
exp = ["# k9-Gegenversuche (N=2000): Monitor, Operation"]
for ent in M:
    name, f, old, new, mod = ent[:5]; erw = ent[5] if len(ent) > 5 else "rot"
    s = open(f).read()
    assert s.count(old) == 1, (name, s.count(old))
    t = s.replace(old, new)
    d = "".join(difflib.unified_diff(s.splitlines(True), t.splitlines(True), "a/" + f, "b/" + f, n=3))
    d = f"diff --git a/{f} b/{f}\n" + d
    open(f"vergleich/mutanten/k9/{name}.patch", "w").write(d)
    exp.append(f"{name} {mod} {erw}")
open("vergleich/mutanten/k9/erwartung.txt", "w").write("\n".join(exp) + "\n")
