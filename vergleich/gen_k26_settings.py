#!/usr/bin/env python3
# Generator k26_settings: SetDefaults der UI-/System-/Karten-/InfoBox-/Seiten-Einstellungen, PageLayout::MakeTitle, PageSettings::Compress.
# Aufruf: gen_k26_settings.py <n> [seed]
#  D p              Voreinstellungen (p = Fuellmuster des C++-Speichers vorher: 0 oder 1; der Rust-Treiber braucht es nicht)
#  T v m e a pn b c n nm   Seitentitel (Pufferlaengen 0..80 dicht um die Ueberlaufgrenzen, alle Haupt-/Unter-Varianten, Panel 0..10 inkl. ausserhalb)
#  C v0..v7         Zusammenschieben (0 leer, 1 Aux, 2 Horizont, 3 Querschnitt)
import random, sys

def main():
    n = int(sys.argv[1]); seed = int(sys.argv[2]) if len(sys.argv) > 2 else 26
    r = random.Random(seed)
    out = ["D 0", "D 1", "D 0"]
    # 1) systematisch: jede Titel-Variante mit jeder Puffergroesse 0..70 fuer einen festen Namensdreh
    sysT = []
    for e in (0, 1):
        for a in (0, 1):
            for pn in (0, 3, 7, 8, 10):
                for b in (0, 1, 2):
                    for c in (0, 1):
                        sysT.append((e, a, pn, b, c))
    r.shuffle(sysT)
    for v, m in ((0, 0), (1, 1), (1, 2), (1, 3)):
        for c in (0, 1):
            out.append("T %d %d 1 1 0 0 %d 80 0" % (v, m, c))
    k = 0
    while len(out) < n // 3 and k < len(sysT):
        e, a, pn, b, c = sysT[k]; k += 1
        nm = r.randint(0, 6)
        for sz in range(0, 71, 1):
            if len(out) >= n // 3: break
            out.append("T 1 0 %d %d %d %d %d %d %d" % (e, a, pn, b, c, sz, nm))
    while len(out) < n:
        k = r.randint(0, 99)
        if k < 3:
            out.append("D %d" % r.choice([0, 1]))
        elif k < 80:
            v = r.choice([1, 1, 1, 0]); m = r.choice([0, 0, 0, 1, 2, 3])
            e = r.randint(0, 1); a = r.randint(0, 1); pn = r.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 100])
            b = r.randint(0, 2); c = r.randint(0, 1); nm = r.randint(0, 6)
            sz = r.choice([r.randint(0, 80), r.randint(0, 30), r.randint(15, 60)])
            out.append("T %d %d %d %d %d %d %d %d %d" % (v, m, e, a, pn, b, c, sz, nm))
        else:
            vs = [r.choice([0, 1, 2, 3]) if r.random() < 0.7 else 0 for _ in range(8)]
            if r.random() < 0.05: vs = [r.choice([0, 3])] * 8
            out.append("C " + " ".join(map(str, vs)))
    print("\n".join(out[:n]))

main()
