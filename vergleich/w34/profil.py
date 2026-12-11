#!/usr/bin/env python3
"""w34: Anteil Rechenteil gegen Ein-/Ausgabe je Treiber mit `sample` (macOS).
Aufruf: profil.py <treiber> <eingabe> [-s SEKUNDEN] [-t TOP]
Die Eingabe laeuft einmal durch; `sample` zaehlt je Funktion die Eigenzeit (oberstes Stapelelement).
Jede Funktion wird einer Klasse zugeordnet:
  ea   = Zahlen/Text lesen oder schreiben, Datei-E/A (Treiber)
  mem  = Speicherverwaltung und Kopieren (nicht zuordenbar: Treiber oder Kern)
  kern = alles uebrige (Rechnen samt libm)."""
import argparse, collections, os, re, subprocess, tempfile, time

EA = re.compile(r"std::__1::(basic_|num_get|num_put|istream|ostream|__num|ctype|locale|__scan|stoi|stod|stol)|basic_(istream|ostream|string)|"
                r"strto[dfl]|__vfprintf|printf|__sfvwrite|__sflush|__srefill|__ultoa|__dtoa|__hdtoa|gdtoa|_Bfree|_Balloc|__multadd|__mult_D2A|__lshift_D2A|quorem|__d2b|"
                r"dec2flt|flt2dec|core::fmt|core::num::|alloc::fmt|std::io::|<std::io|<alloc::string|core::str::|SplitWhitespace|char_searcher|"
                r"read_line|BufRead|from_str|Display>::fmt|LowerHex|UpperHex|Debug>::fmt|"
                r"__read_nocancel|__write_nocancel|\bread\b|\bwrite\b|getc|ungetc|putc|fwrite|fread|flockfile|funlockfile|pthread_mutex|__isctype|__maskrune|_NSCurrent|localeconv|___l?runetype")
MEM = re.compile(r"malloc|free|memmove|memcpy|memset|bzero|realloc|nanov2|tiny_|szone|small_|_platform_|RawVec|raw_vec|operator new|operator delete|__rdl|__rust_(alloc|dealloc)|xzm|mach_vm|madvise|memcmp|memchr|strlen")


def klasse(name):
    if EA.search(name):
        return "ea"
    if MEM.search(name):
        return "mem"
    return "kern"


def main():
    a = argparse.ArgumentParser()
    a.add_argument("treiber")
    a.add_argument("eingabe")
    a.add_argument("-s", type=int, default=120)
    a.add_argument("-t", type=int, default=0)
    o = a.parse_args()
    d = tempfile.mkdtemp(prefix="w34prof.", dir=os.environ.get("TMPDIR"))
    aus = os.path.join(d, "s.txt")
    with open(o.eingabe, "rb") as i:
        p = subprocess.Popen([o.treiber], stdin=i, stdout=subprocess.DEVNULL, env=dict(os.environ, TMPDIR=d))
        # sample endet mit dem Prozess
        subprocess.run(["sample", str(p.pid), str(o.s), "1", "-mayDie", "-file", aus], capture_output=True)
        p.wait()
    t = open(aus, errors="replace").read()
    teil = t.split("Sort by top of stack, same collapsed")[1].split("Binary Images")[0]
    w = collections.Counter()
    for z in teil.splitlines():
        m = re.match(r"\s+(.*?)\s+\(in (.*?)\)\s+(\d+)\s*$", z)
        if m:
            w[m.group(1)] += int(m.group(3))
    ges = sum(w.values())
    kl = collections.Counter()
    for n, c in w.items():
        kl[klasse(n)] += c
    print(f"{os.path.basename(o.treiber)}\tproben={ges}\t" + "\t".join(f"{k}={100.0 * kl[k] / ges:.1f}%" for k in ("kern", "ea", "mem")))
    for n, c in w.most_common(o.t):
        print(f"   {100.0 * c / ges:5.1f}% {klasse(n):4} {n[:170]}")
    os.remove(aus)
    os.rmdir(d)


if __name__ == "__main__":
    main()
