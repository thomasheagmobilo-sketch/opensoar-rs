#!/usr/bin/env python3
# Generator karte2_cv: Zufallsprogramme aus Canvas-Befehlen und TextInBox/LabelBlock (Befehle siehe drv_karte2_cv.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261207 + N)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def hx(s):
    return s.encode('utf-8').hex() if s else '-'

TEXTS = ['', 'A', 'Hallo', '123', 'Wind 12 kt', 'äöü', 'Straße €', '😀x', 'WWWWWWWW', 'a b c', 'Ü' * 7, 'x' * 40]
def txt():
    return hx(R.choice(TEXTS))

def col():
    c = R.random()
    if c < 0.1: return '%08X' % R.choice([0, 0xFFFFFFFF, 0x000000FF, 0xFFFFFF00, 0x808080A0])
    return '%08X' % R.getrandbits(32)

def n():
    c = R.random()
    if c < 0.06: return R.choice([-70000, 70000, 100000, -32769, 32768])
    if c < 0.25: return R.randint(-30, 10)
    return R.randint(0, 400)

def rc():
    l = n(); t = n()
    if R.random() < 0.85:
        return '%d %d %d %d' % (l, t, l + R.randint(0, 300), t + R.randint(0, 200))
    return '%d %d %d %d' % (l, t, n(), n())

def pt():
    return '%d %d' % (n(), n())

def ang():
    return h(R.choice([0.0, math.pi, -math.pi / 2, R.uniform(-7, 7), R.uniform(-1e3, 1e3)]))

def pts():
    k = R.choice([0, 1, 2, 3, 4, 7, 12])
    return '%d ' % k + ' '.join('%d %d' % (n(), n()) for _ in range(k))

LAST = ''

def cmd():
    ops = ['font', 'pen', 'pen1', 'brush', 'hollow', 'nullpen', 'wpen', 'wpenw', 'bpen', 'bpenw', 'wbrush', 'bbrush',
           'tcol', 'bkcol', 'bko', 'bkt', 'invrect', 'frect', 'fbrect', 'rect', 'orect', 'orectc', 'orectgl', 'fade',
           'fadeall', 'rrect', 'clear', 'clearc', 'clearb', 'clearw', 'polyline', 'segs', 'poly', 'fan', 'hline', 'line',
           'xline', 'piece', 'two', 'twox', 'circle', 'seg', 'annulus', 'keyhole', 'arc', 'focus', 'text', 'ttext',
           'otext', 'ctextr', 'ctextw', 'ctexts', 'autoclip', 'ftext', 'calc', 'lbreset', 'lbcheck', 'shadow', 'layout',
           'tib', 'tib', 'tib', 'tibs', 'tibrep', 'tibrep', 'glscissor', 'glenable', 'gldisable', 'glbfunc', 'glbcolor']
    o = R.choice(ops)
    if o == 'font': return 'font %d %d %d' % (R.choice([0, 1, 7, 8, 10, 12, 16, 24, 40]), R.randint(0, 1), R.randint(0, 1))
    if o == 'pen': return 'pen %d %s %d' % (R.choice([0, 1, 2, 5, 255, 256, 300]), col(), R.randint(0, 3))
    if o == 'pen1': return 'pen1 %d %s' % (R.choice([0, 1, 3, 255, 257]), col())
    if o in ('brush', 'tcol', 'bkcol', 'clearc', 'clearb'): return '%s %s' % (o, col())
    if o in ('hollow', 'nullpen', 'wpen', 'bpen', 'wbrush', 'bbrush', 'bko', 'bkt', 'clear', 'clearw', 'lbreset'): return o
    if o in ('wpenw', 'bpenw'): return '%s %d' % (o, R.choice([0, 1, 2, 7, 300]))
    if o in ('invrect', 'rect', 'orect', 'orectgl', 'focus'): return '%s %s' % (o, rc())
    if o in ('frect', 'fbrect', 'orectc'): return '%s %s %s' % (o, rc(), col())
    if o == 'fade': return 'fade %s %d' % (rc(), R.choice([0, 1, 128, 255, 256, 300]))
    if o == 'fadeall': return 'fadeall %d' % R.choice([0, 7, 255, 257])
    if o == 'rrect': return 'rrect %s %d %d' % (rc(), R.randint(0, 20), R.randint(0, 20))
    if o in ('polyline', 'segs', 'poly', 'fan'): return '%s %s' % (o, pts())
    if o == 'hline': return 'hline %d %d %d %s' % (n(), n(), n(), col())
    if o in ('line', 'xline', 'piece'): return '%s %s %s' % (o, pt(), pt())
    if o in ('two', 'twox'): return '%s %s %s %s' % (o, pt(), pt(), pt())
    if o == 'circle': return 'circle %s %d' % (pt(), R.choice([0, 1, 5, 50, 300]))
    if o == 'seg': return 'seg %s %d %s %s %d' % (pt(), R.randint(0, 99), ang(), ang(), R.randint(0, 1))
    if o in ('annulus', 'keyhole'): return '%s %s %d %d %s %s' % (o, pt(), R.randint(0, 40), R.randint(0, 99), ang(), ang())
    if o == 'arc': return 'arc %s %d %s %s' % (pt(), R.randint(0, 99), ang(), ang())
    if o in ('text', 'ttext', 'autoclip'): return '%s %s %s' % (o, pt(), txt())
    if o in ('otext', 'ctextr'): return '%s %s %s %s' % (o, pt(), rc(), txt())
    if o == 'ctextw': return 'ctextw %s %d %s' % (pt(), R.choice([0, 1, 30, 100, 4000]), txt())
    if o == 'ctexts': return 'ctexts %s %d %d %s' % (pt(), R.choice([0, 30, 100]), R.choice([0, 16, 100]), txt())
    if o == 'ftext': return 'ftext %s %d %s' % (rc(), R.choice([0, 1, 2, 5, 17]), txt())
    if o == 'calc': return 'calc %s' % txt()
    if o == 'lbcheck': return 'lbcheck %s' % rc()
    if o == 'shadow': return 'shadow %s %d %s' % (pt(), R.randint(0, 1), txt())
    if o == 'layout': return 'layout %d %d %d' % (R.choice([1024, 512, 2048, 0]), R.choice([1024, 512, 2048, 0]), R.choice([2, 0, 1, 7]))
    if o == 'glscissor': return 'glscissor %d %d %d %d' % (n(), n(), n(), n())
    if o in ('glenable', 'gldisable'): return '%s %04x' % (o, R.choice([0xBE2, 0xC11, 0xB71]))
    if o == 'glbfunc': return 'glbfunc %04x %04x' % (R.choice([0x302, 0x8003, 1]), R.choice([0x303, 0x8004, 0]))
    if o == 'glbcolor': return 'glbcolor ' + ' '.join('%08x' % struct.unpack('>I', struct.pack('>f', R.choice([0.0, 1.0, R.random(), -0.5])))[0] for _ in range(4))
    global LAST
    if o == 'tibrep' and LAST:
        return LAST
    # tib / tibs
    o = 'tib' if o == 'tibrep' else o
    LAST = '%s %s %s %d %d %d %d %d %s' % (o, pt(), rc(), R.randint(0, 5), R.randint(0, 2), R.randint(0, 2),
                                           R.randint(0, 1), R.choice([1, 1, 1, 0]), txt())
    return LAST

def bulk():
    # 70 nebeneinanderliegende Kaesten im selben Eimer (Kapazitaet 64) + Wiederholung
    cs = ['lbreset', 'font 10 0 0']
    for i in range(70):
        cs.append('lbcheck %d 10 %d 20' % (i * 3, i * 3 + 1))
    for i in list(range(0, 70, 7)) + [63, 64, 65, 69]:
        cs.append('lbcheck %d 10 %d 20' % (i * 3, i * 3 + 1))
    cs.append('tib 5 5 0 0 640 480 0 0 0 0 1 %s' % hx('x'))
    return cs

def one():
    k = R.random()
    if k < 0.03:
        cs = bulk()
    else:
        cs = ['font %d %d 0' % (R.choice([8, 10, 12, 16, 20]), R.randint(0, 1))] if R.random() < 0.9 else []
        for _ in range(R.randint(1, 14)):
            cs.append(cmd())
    return ' | '.join(['cv %d %d' % (R.choice([0, 1, 100, 640, 800, 1024]), R.choice([0, 1, 100, 480, 600]))] + cs)

for _ in range(N):
    print(one())
