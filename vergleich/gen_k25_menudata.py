#!/usr/bin/env python3
# Generator k25_menudata: Menu/MenuData.cpp (Menu::Add/FindByEvent/Clear, MenuItem::IsDynamic). Aufruf: gen_k25_menudata.py <n> [seed]
import random, sys
LABELS = ["N", "-", "41", "24 28 41 29".replace(" ", ""), "2428", "24", "2824", "6124286263", "61246263", "24282429", "c3a4 24 28".replace(" ", ""), "41 24 28 42 29".replace(" ", ""), "24 24 28".replace(" ", "")]
r = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 25)
for _ in range(int(sys.argv[1])):
    cmds = []
    used = []
    for _ in range(r.randint(1, 40)):
        k = r.random()
        if k < 0.55:
            loc = r.choice([0, 1, 2, 62, 63, 64, 65, 100, 4294967295, r.randint(0, 70)])
            ev = r.choice([0, 1, 2, 3, 5, 7, 4294967295, r.randint(0, 10)])
            cmds.append("a:%s:%d:%d" % (r.choice(LABELS), loc, ev)); used.append(loc)
        elif k < 0.7: cmds.append("f:%d" % r.choice([0, 1, 2, 3, 5, 7, 4294967295, r.randint(0, 10)]))
        elif k < 0.8: cmds.append("c")
        elif k < 0.9: cmds.append("l:%d" % r.randint(0, 63))
        else: cmds.append("d:%d" % r.randint(0, 63))
    print(" ".join(cmds))
