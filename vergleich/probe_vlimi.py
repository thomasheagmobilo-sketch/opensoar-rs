#!/usr/bin/env python3
"""cova15: Probelauf-Zaehler in einer KOPIE der C++-Referenz (Original bleibt unveraendert).
Aufruf: probe_vlimi.py <Zielordner>.  Kopiert die Quellen nach <Zielordner>/src, setzt fprintf(stderr, "PROBE name")
in die Zweige und gibt je Quelle die Compilerzeile aus (bau: probe_vlimi.sh)."""
import re, sys, os
S = "/Volumes/XCSoarCS/OpenSoar/src/Device/Driver/"
D = sys.argv[1]
os.makedirs(D + "/src", exist_ok=True)
P = lambda n: 'fprintf(stderr,"PROBE %s\\n");' % n
# (Datei, Muster (Regex mit Gruppe 1 = Einfuegestelle davor), Name, erwartete Trefferzahl)
# Einfuegen: Muster wird durch Muster+Probe ersetzt, "{" im Muster ist die Einfuegestelle
SPEC = {
 "IMI/Protocol/MessageParser.cpp": [
  (r"(if \(size < IMICOMM_MSG_HEADER_SIZE \+ IMICOMM_CRC_LEN\)\n)(    return false;)", "mp_size_lt_14", 1),
  (r"(msg->syncChar2 != IMICOMM_SYNC_CHAR2\)\n)(    return false;)", "mp_sync", 1),
  (r"(msg->payloadSize != size - IMICOMM_MSG_HEADER_SIZE - IMICOMM_CRC_LEN\)\n)(    return false;)", "mp_payload_size", 1),
  (r"(if \(buffer_pos < sizeof\(buffer\)\) // Just in case\n)(          buffer\[buffer_pos\+\+\] = byte;)", "mp_buffer_full", 1, "else"),
 ],
 "Volkslogger/Logger.cpp": [
  (r"(IsPlausible\(\)\)\n)(        return false;)", "lg_plausible", 1),
  (r"(if \(!ConvertDirectoryToRecordedFlightList\(directory, flight_list\)\)\n)(    return false;)", "lg_convert_list_false", 1),
 ],
 "Volkslogger/vlapi2.cpp": [
  (r"(VLAPI_DATA::DATABASE::CopyFrom\(const DBB &dbb\)\n\{\n)", "vlapi2_dsfirst_ffff", 1, "top"),
 ],
 "Volkslogger/vlconv.cpp": [
  (r"(if \(bfv > max_bfv\) \{\n)", "vc_bfv_gt", 2, "brace"),
  (r"(    default:\n      ende = 1;\n)(      break;)", "vc_pass1_default", 1),
  (r"(    if \(l == 0 && !ende\)\n)(      return 0;)", "vc_len0_guard_pass1", 1),
  (r"(    if \(l == 0 && !ende\)\n)(      break;)", "vc_len0_guard_pass2", 1),
  (r"(    if \(l == 0\)\n)(      return false;)", "vc_len0_guard_pass3", 1),
  (r"(      //abort function\n)(      return false;)", "vc_pass3_default", 1),
  (r"(    )(if \(hasdeclaration\) \{)", "vc_task_print_nodecl", 1, "nodecl"),
  (r"(      if \(FDT\[0\] > 31\)\n)(        FDT\[0\] = 31;)", "vc_fdt0", 1),
  (r"(      if \(FDT\[1\] > 12\)\n)(        FDT\[1\] = 12;)", "vc_fdt1", 1),
  (r"(      if \(FDT\[2\] > 99\)\n)(        FDT\[2\] = 99;)", "vc_fdt2", 1),
 ],
}
for f, specs in SPEC.items():
    s = open(S + f).read()
    assert "skysight" not in s.lower(), f
    for sp in specs:
        pat, name, n = sp[0], sp[1], sp[2]; mode = sp[3] if len(sp) > 3 else "ret"
        ms = list(re.finditer(pat, s))
        assert len(ms) == n, (f, name, len(ms))
        for k, m in reversed(list(enumerate(ms))):
            nm = name if n == 1 else "%s_%d" % (name, k)
            if mode == "ret":      # return-Zeile in Klammern setzen
                new = m.group(1) + "    { " + P(nm) + " " + m.group(2).strip() + " }"
            elif mode == "else":   # Einfuegen als else-Zweig (Gegenzweig der Ueberlaufpruefung)
                new = m.group(1) + m.group(2) + "\n        else { " + P(nm) + " }"
            elif mode == "top":
                new = m.group(1) + "  if (dbb.header[0].dsfirst == 0xffff || dbb.header[3].dsfirst == 0xffff || dbb.header[1].dsfirst == 0xffff) { " + P(nm) + " }\n"
            elif mode == "brace":
                new = m.group(1) + " " + P(nm)
            elif mode == "nodecl":
                new = m.group(1) + "if (!hasdeclaration) { " + P(nm) + " } " + m.group(2)
            s = s[:m.start()] + new + s[m.end():]
    s = "#include <cstdio>\n" + s
    open(D + "/src/" + f.replace("/", "_"), "w").write(s)
    print(f)
