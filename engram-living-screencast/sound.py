"""Engram living-screencast score + foley + voice -> mix.wav.
Two resolutions, per the style: hi-fi piano/bass/kit/glockenspiel (samples) is the world;
a square-wave pulse is Pip, the pixel mascot. Groove anchored to the title landing,
fills on chapter wipes, drums drop out for the taste beat, crash on Approve, held
pads under the local-first promise, piano reprise on the end card. All timing reads
events.json exported from film.js, so sound sits on the same frames as picture.
"""
import sys, os, json, numpy as np, soundfile as sf, soxr
LIB = os.environ.get('LIB', r'C:\Users\Eumer\lemo-opuscar')
if not os.path.isdir(LIB):
    LIB = '/c/Users/Eumer/lemo-opuscar'
sys.path.insert(0, LIB)
from core.audio.sfx import SR, bp, lp, hp, noise, add, compress, limit, click as sclick
from core.audio import sampler as S
HERE = os.path.dirname(os.path.abspath(__file__))
EVJ = json.load(open(os.path.join(HERE, 'events.json'))); E = EVJ['ev']; DUR = EVJ['dur']
rng = np.random.default_rng(11); S.seed(11)
NS = int((DUR + 1.5) * SR)
B = 60 / 104
def tt(d): return np.arange(int(round(d * SR))) / SR
def db(x): return 10 ** (x / 20)
def first(tp): return next(e['t'] for e in E if e['type'] == tp)
def all_(tp): return [e for e in E if e['type'] == tp]
def hz(n): return S.hz(n)

def pulse(f, d, duty=.25, vol=1., att=.003, rel=.05, slide=None):
    t = tt(d); fr = np.full(len(t), float(f)) if slide is None else f * (slide ** (t / d))
    ph = np.cumsum(fr) / SR; x = np.zeros(len(t))
    for k in range(1, 24):
        fk = fr * k; m = fk < 16000
        x += m * (np.sin(np.pi * k * duty) / k) * np.cos(2 * np.pi * k * (ph - duty / 2))
    e = np.minimum(1, t / att) * np.minimum(1, (d - t) / rel).clip(0)
    return (x * e * vol * .5).astype(np.float32)
def crush(x, bits=5): q = 2 ** bits; return (np.round(x * q) / q).astype(np.float32)
def nz(d, lo, hi, vol=1., tau=None):
    x = bp(rng.standard_normal(int(d * SR)), lo, hi) * vol
    if tau: x *= np.exp(-tt(d)[:len(x)] / tau)
    return x.astype(np.float32)

band = np.zeros((NS, 2), np.float32)
chip = np.zeros((NS, 2), np.float32)
T_HIT = first('hit')
T_APPROVE = first('pin')
T_OUT = VO_T = None
for e in E:
    if e['type'] == 'whoosh' and e.get('d') == 0: T_OUT = e['t']
T_SLEEP = first('sleep')
WIPES = [e['t'] for e in all_('wipe')]
PROG = [('C2', ['C3', 'E3', 'G3', 'B3']), ('A1', ['E3', 'G3', 'A3', 'C4']), ('F1', ['F3', 'A3', 'C4', 'E4']), ('G1', ['G3', 'B3', 'D4', 'F4'])]
def bar_of(t): return int(np.floor((t - T_HIT) / (4 * B) + 1e-6))
def chord_at(t): return PROG[bar_of(t) % 4]
EVN = []
def N(t, inst, p, d, v, pan=0.): EVN.append((t, inst, p, d, v, pan, 1.))

# intro: soft piano arpeggio until Pip lands on the wordmark
ARP = ['C4', 'E4', 'G4', 'B4', 'G4', 'E4']
t = 2.4; i = 0
while t < T_HIT - .01:
    fade = 1. if t < T_HIT - 1.4 else max(0., (T_HIT - .5 - t) / .9)   # clear air before the landing word
    N(t, 'piano', ARP[i % 6], .5, (.22 + .12 * min(1, max(0, (t - 3) / 2))) * fade, -.2); t += B / 2; i += 1
for tk in np.arange(T_HIT - 2.4, T_HIT - 1.0, B): N(tk, 'jazz_bass', 'C2', .5, .4, 0)

def groove(t0, t1, quiet=False):
    n0 = int(round(t0 / B)); n1 = int(round(t1 / B))
    for n in range(n0, n1):
        t = n * B; bi = (n - int(round(T_HIT / B))) % 4; root, ch = chord_at(t + 1e-3)
        tension = quiet and n % 8 < 6
        if not tension:
            if bi in (0, 2): N(t, 'drum_kit', 'kick_drum_left', .3, .5, 0)
            if bi in (1, 3): N(t, 'drum_kit', 'snare_2', .3, .14, .05)
        for h in (0, .5): N(t + h * B, 'drum_kit', 'hi_hat_closed', .1, (.3 if h == 0 else .18), .3)
        N(t, 'jazz_bass', root, .28, .65, 0); N(t + B / 2, 'jazz_bass', root if bi != 3 else S.name(S.midi(root) + 7), .22, .4, 0)
        if bi == 0: [N(t, 'piano', p, 1.6, .3, -.15) for p in ch]
        elif not tension: [N(t + B / 2, 'piano', p, .22, .2, -.15) for p in ch[1:]]

groove(T_HIT, T_APPROVE - .6, quiet=False)
# taste tension: drums drop from first wipe 03 to the approve
groove(WIPES[2], T_APPROVE - .6, quiet=True)
for w in WIPES:
    for k, tm in enumerate(['tom_1', 'tom_2', 'tom_3', 'tom_4']): N(w - B + k * B / 4, 'drum_kit', tm, .3, .45 + .1 * k, (k - 1.5) * .3)
    N(w, 'drum_kit', 'crash_left', 2.0, .5, -.2)
N(T_APPROVE, 'drum_kit', 'crash_right', 2.4, .65, .2); N(T_APPROVE, 'drum_kit', 'kick_drum_left', .4, .95, 0)
groove(T_APPROVE + .6, T_OUT - .6, quiet=False)
# ending pads
for k, (root, ch) in enumerate([PROG[0], PROG[2]]):
    t0 = T_OUT + k * 2.4; N(t0, 'jazz_bass', root, 2.2, .45, 0); [N(t0 + j * .04, 'piano', p, 2.4, .32, -.1) for j, p in enumerate(ch)]
T_FINAL = first('final')
N(T_FINAL, 'jazz_bass', 'C1', 3.2, .6, 0)
for j, p in enumerate(['C3', 'G3', 'E4', 'B4', 'D5', 'E5']): N(T_FINAL + j * .03, 'piano', p, 3.6, .45, -.15 + j * .06)
for j, p in enumerate(['C5', 'E5', 'G5', 'B5', 'E6']): N(T_FINAL + .15 + j * B / 4, 'glockenspiel', p, 1.4, .4, .35)
bandmix = S.render(EVN, dur=DUR + 1.5)
band[:len(bandmix)] += bandmix[:NS]

# Pip's square-wave voice: chirps on jumps handled in foley; theme at title land + approve + sleep
def chirp(t0, notes, vol=.3, pan=.15):
    for p, o, d in notes: add(chip, pulse(hz(p), d, .25, vol), t0 + o, 1, pan)
chirp(T_HIT + .05, [('C6', 0, .28), ('E6', .3, .28), ('G6', .6, .5)], .3)
chirp(T_APPROVE + .15, [('E6', 0, .25), ('G6', .25, .25), ('C7', .5, .55)], .32, .2)
chirp(T_SLEEP, [('G5', 0, .4), ('E5', .45, .4), ('C5', .9, .8)], .22, .1)
chirp(T_FINAL + .1, [('C6', 0, .3), ('G5', .3, .3), ('E6', .6, .5)], .25, .15)
# chiptune-led melody loop (Pip layer takes the lead; drops out in the taste tension)
MEL = [('C5', 0), ('E5', .5), ('G5', 1), ('B5', 1.5), ('A5', 2), ('G5', 3), ('E5', 3.5), ('F5', 4), ('A5', 5), ('C6', 5.5), ('B5', 6), ('G5', 7)]
def _tension(t): return WIPES[2] <= t < T_APPROVE
_t = T_HIT + .02
while _t < T_OUT - .6:
    for p, o in MEL:
        ts = _t + o * B
        if ts < T_OUT - .6 and not _tension(ts): add(chip, pulse(hz(p), .24, .25, .34), ts, 1, .12)
    _t += 8 * B
_bt = T_HIT
while _bt < T_OUT - .6:
    if not _tension(_bt):
        _root, _ch = chord_at(_bt + 1e-3)
        add(chip, pulse(hz(_root), .42, .25, .3), _bt, 1, -.08)
        add(chip, pulse(hz(_root), .2, .25, .2), _bt + 2 * B, 1, -.08)
    _bt += 4 * B
music = band + chip
music = S.room(music, size=.35, mix=.12)

fx = np.zeros((NS, 2), np.float32)
def key(v=.8, heavy=False):
    d = .09; t = tt(d); th = np.sin(2 * np.pi * (170 + rng.uniform(-20, 20)) * t) * np.exp(-t / .018) * .5
    ck = nz(d, 2500, 7000, .5, .006) + nz(d, 900, 2200, .3, .012)
    x = (th + ck[:len(th)]) * v * (1.5 if heavy else 1); return x.astype(np.float32)
def tick(v=.5, f=2600): t = tt(.05); return (np.sin(2 * np.pi * f * t) * np.exp(-t / .008) * v + nz(.05, 3000, 8000, .15 * v, .004)[:len(t)]).astype(np.float32)
def pop(v=.6, f0=520, f1=980): t = tt(.12); f = f0 * (f1 / f0) ** np.minimum(1, t / .05); return (np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / .035) * v).astype(np.float32)
def swish(d=.35, v=.5, lo=400, hi=4000):
    x = rng.standard_normal(int(d * SR)); t = tt(d)[:len(x)]; e = np.sin(np.pi * t / d) ** 2
    return (bp(x, lo, hi) * e * v).astype(np.float32)
def boom(v=1., f0=90, d=.9): v *= .45; t = tt(d); f = f0 * np.exp(-t * 2.2) + 32; return (np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / .3) * v).astype(np.float32)
_durj = json.load(open(os.path.join(HERE, 'voices', 'dur.json')))
VO_RANGES = [(e['t'], e['t'] + _durj[e['id']]) for e in E if e['type'] == 'vo']
for e in E:
    t0, tp = e['t'], e['type']
    if tp == 'key': add(fx, key(e.get('v', .7) * .55, e.get('sp')), t0, .5, -.1 + rng.uniform(-.1, .1))
    elif tp == 'click': add(fx, sclick(1.1, .8), t0, .45, .1)
    elif tp == 'pop': add(fx, pop(.35), t0, 1, 0)
    elif tp == 'chip': add(fx, pop(.3, 700, 1300), t0, 1, 0)
    elif tp == 'ding': add(fx, S.note('glockenspiel', 'E6', .7, .5), t0, .55, .15); add(fx, tick(.2, 4200), t0 + .02, 1, .1)
    elif tp == 'pin':
        for k, p in enumerate(['C6', 'E6', 'G6']): add(fx, S.note('glockenspiel', p, .7, .45), t0 + k * .07, .55, -.1)
    elif tp == 'conf': add(fx, tick(.22 + e.get('v', .5) * .15, 3000 + int(e.get('v', .5) * 1200)), t0, 1, .25)
    elif tp in ('pane', 'whoosh', 'wipe'):
        if tp == 'whoosh' and any(s <= t0 <= en for s, en in VO_RANGES): continue   # swish would mask the word it lands on
        add(fx, swish(.38 if tp != 'whoosh' else .5, .26 if tp != 'whoosh' else .32, 300, 3500), t0 - .1, 1, (e.get('d', .5) or 0) * .4)
    elif tp == 'jump':
        if any(s <= t0 <= en for s, en in VO_RANGES): continue   # pitched sweep would mask a word onset
        d = min(.16, e.get('d', .3) * .4); add(fx, pulse(330, d, .25, .16, slide=2.4), t0, 1, .1)
    elif tp == 'land': add(fx, pulse(110, .06, .5, .2 * e.get('v', .6)), t0, 1, 0); add(fx, crush(nz(.05, 200, 2000, .22 * e.get('v', .6), .015)), t0, 1, 0)
    elif tp == 'step': add(fx, crush(nz(.02, 1500, 6000, .06, .005), 4), t0, 1, .1)
    elif tp == 'blip': add(fx, pulse(hz(['C5', 'E5', 'G5'][e['n']]), .06, .125, .18), t0, 1, -.2)
    elif tp == 'hit': add(fx, boom(.5, 100, .6), t0, 1, 0)
    elif tp == 'sleep': pass

vo = np.zeros((NS, 2), np.float32)
for e in all_('vo'):
    y, sr = sf.read(os.path.join(HERE, 'voices', e['id'] + '.wav'), dtype='float32')
    if y.ndim > 1: y = y.mean(1)
    y = soxr.resample(y, sr, SR).astype(np.float32); y = compress(y, .3, 3.0); add(vo, y, e['t'], 1.0, 0)
env = np.abs(vo[:, 0]); k = int(.12 * SR); env = np.convolve(env, np.ones(k) / k, 'same'); env = np.clip(env / (env.max() * .25), 0, 1)
music *= (1 - .62 * env)[:, None]
music = music / (np.abs(music).max() + 1e-9) * .5
fx = fx / (np.abs(fx).max() + 1e-9) * .42
vo = vo / (np.abs(vo).max() + 1e-9) * .9
G_MUS, G_FX = db(float(os.environ.get('GM', 0))), db(float(os.environ.get('GF', 3)))
mix = music * G_MUS + fx * G_FX + vo
fade = np.ones(NS); fo = int(1.2 * SR); end = int(DUR * SR); fade[end - fo:end] = np.linspace(1, 0, fo); fade[end:] = 0
mix = limit(mix * fade[:, None], .95)
sf.write(os.path.join(HERE, 'mix.wav'), mix[:int((DUR + .1) * SR)], SR)
print('mix.wav', round(DUR, 2), 's; notes', len(EVN))