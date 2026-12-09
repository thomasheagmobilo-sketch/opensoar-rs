# Gemeinsamer Erzeuger der k27b-Eingaben: je Zeile ein Ereignis mit zufaelligem Ausgangszustand. Fester Startwert,
# keine Abhaengigkeit von Uhr oder Rechner.
import random

TT = ['terrain toggle', 'topography toggle', 'topology toggle', 'terrain on', 'terrain off', 'topography on',
      'topography off', 'topology on', 'topology off', 'show', 'toggle']
OR = ['northup', 'trackup', 'headingup', 'targetup', 'windup']
MISC = {
    'ArmAdvance': ['on', 'off', 'toggle', 'show', 'show'],
    'MacCready': ['up', 'down', 'auto toggle', 'auto on', 'auto off', 'auto show', 'show'],
    'AdjustWaypoint': ['next', 'nextwrap', 'previous', 'previouswrap', 'nextarm', 'previousarm'],
    'AbortTask': ['abort', 'resume', 'show', 'toggle', 'toggle', ''],
    'TaskLoad': ['a.tsk', 'dir/b c.tsk'], 'TaskSave': ['a.tsk', 'dir/b c.tsk'],
    'TaskTransition': ['start', 'start', 'next', 'finish'],
    'Sounds': ['toggle', 'on', 'off', 'quieter', 'louder', 'louder', 'show'],
    'SnailTrail': ['toggle', 'off', 'long', 'short', 'full', 'show'],
    'TerrainTopology': TT, 'TerrainTopography': TT,
    'AudioDeadband': ['+', '-'],
    'Bugs': ['up', 'down', 'max', 'min', 'show'], 'Ballast': ['up', 'down', 'max', 'min', 'show'],
    'ProfileLoad': ['p.prf', 'x y.prf'], 'ProfileSave': ['p.prf', 'x y.prf'],
    'AdjustForecastTemperature': ['+', '-', 'show'],
    'DeclutterLabels': ['toggle', 'show', 'all', 'task+landables', 'task', 'none', 'task+airfields'],
    'AirspaceDisplayMode': ['all', 'clip', 'auto', 'below', 'off'],
    'OrientationCruise': OR, 'OrientationCircling': OR,
    'AirSpace': ['toggle', 'off', 'on', 'show', 'list'],
}


def lauf(events, n):
    r = random.Random(0x27B + len(events))
    b = lambda: r.randrange(2)
    fl = lambda grenz, a, z: repr(float(r.choice(grenz))) if r.random() < 0.6 else repr(r.uniform(a, z))
    for k in range(n):
        ev = events[k % len(events)]
        name = ev[5:] if ev.startswith('event') else ev
        w = r.random()
        misc = r.choice(MISC.get(name, [''])) if w < 0.85 else r.choice(['', 'x', 'Toggle', 'on ', 'show', 'toggle', '+'])
        f = [
            int(r.random() < 0.9), r.randrange(6), r.randrange(4), b(), b(), b(), b(), int(r.random() < 0.8),
            fl([0, -5, 1234.5], -100, 9000), fl([0, 33.3], 0, 90), fl([0, 43200], 0, 86400),
            r.choice([0, 3600, -7200]), fl([0, 0.5, 1, 1.0000000001, 0.9999999999, -1], -2, 6), fl([0.1, 0.5, 1], 0, 5),
            b(), r.randrange(3), b(), r.choice([0, 0, 3, 20, 25, 28, 29, 30, 31, 40, 90]),
            b(), r.choice([0, 1, 2, 3, 49, 50, 51, 99, 100, 127, 128, 129, 178, 200, 255, r.randrange(256)]),
            r.choice([0, 1, 2, 39, 40, 41, 255, r.randrange(45)]),
            r.randrange(4), b(), b(), r.randrange(5), r.randrange(6), r.randrange(5), r.randrange(5), b(), b(),
            fl([0.5, 0.55, 0.6, 0.9, 0.95, 1, 1.05, 0.4], 0.3, 1.2), fl([0, 0.05, 0.1, 0.12, 0.12, 0.13, 0.14, 0.14, 0.9, 0.95, 1, -0.1], -0.2, 1.2),
            fl([0, 273.15, 300, 1e120], 200, 330),
        ]
        h = misc.encode().hex() or '-'
        print('event' + name, h, *f)
