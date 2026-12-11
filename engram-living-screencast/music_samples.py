"""Music-only audition clips for the Engram film (24 s each). Variants:
current groove / chiptune-led / piano+strings minimal / bright pop groove."""
import sys, os, numpy as np, soundfile as sf
LIB = os.environ.get('LIB', r'C:\Users\Eumer\lemo-opuscar')
sys.path.insert(0, LIB)
from core.audio.sfx import SR, add
from core.audio import sampler as S
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'voices-alt'); os.makedirs(OUT, exist_ok=True)
S.seed(7)
def tt(d): return np.arange(int(round(d * SR))) / SR
def pulse(f, d, duty=.25, vol=1.):
    t = tt(d); ph = np.cumsum(f * t) / SR * 0 + np.cumsum(np.full(len(t), float(f))) / SR; x = np.zeros(len(t))
    for k in range(1, 24):
        if f * k >= 16000: continue
        x += (np.sin(np.pi * k * duty) / k) * np.cos(2 * np.pi * k * (ph - duty / 2))
    e = np.minimum(1, t / .003) * np.minimum(1, (d - t) / .05).clip(0)
    return (x * e * vol * .5).astype(np.float32)
def hz(n): return S.hz(n)
PROG = [('C2', ['C3','E3','G3','B3']), ('A1', ['E3','G3','A3','C4']), ('F1', ['F3','A3','C4','E4']), ('G1', ['G3','B3','D4','F4'])]
DUR = 24.0
def save(name, buf):
    buf = buf / (np.abs(buf).max() + 1e-9) * .6
    sf.write(os.path.join(OUT, name), buf[:int(DUR * SR)], SR)
    print(name, 'ok')

def groove(bpm, drums=True, piano_mode='chords', glock_hook=False, bright=False):
    B = 60 / bpm; notes = []
    def N(t, inst, p, d, v, pan=0.): notes.append((t, inst, p, d, v, pan, 1.))
    n = int(DUR / B)
    for i in range(n):
        t = i * B; bi = i % 4; root, ch = PROG[bi % 4]
        if drums:
            if bi in (0, 2): N(t, 'drum_kit', 'kick_drum_left', .3, .8, 0)
            if bi in (1, 3): N(t, 'claps', None, .3, .55 if bright else .45, .08); N(t, 'drum_kit', 'snare_2', .3, .3, .05)
            for h in (0, .5): N(t + h * B, 'drum_kit', 'hi_hat_closed', .1, .3 if h == 0 else .18, .3)
            if bright:
                for q in (.25, .75): N(t + q * B, 'shaker', None, .12, .3, -.3)
        N(t, 'jazz_bass', root, .28, .65, 0); N(t + B / 2, 'jazz_bass', root if bi != 3 else S.name(S.midi(root) + 7), .22, .42, 0)
        if piano_mode == 'chords':
            if bi == 0: [N(t, 'piano', p, 1.6, .4, -.15) for p in ch]
            else: [N(t + B / 2, 'piano', p, .22, .26, -.15) for p in ch[1:]]
        elif piano_mode == 'stabs':
            for q in (.5, .75): [N(t + q * B, 'piano', p, .18, .34, -.15) for p in ch]
        elif piano_mode == 'arp':
            for q in (0, .25, .5, .75): N(t + q * B, 'piano', ch[int(q * 4) % 4], .3, .26, -.15)
        if glock_hook and bi in (0, 2):
            base = ['C5','E5','G5','B5'] if bi == 0 else ['A4','C5','E5','G5']
            for j, p in enumerate(base): N(t + j * B / 2, 'glockenspiel', p, .3, .4, .3)
    return S.render(notes, dur=DUR)

# 1 current groove (reference)
m = groove(100)
save('music-current-groove.wav', S.room(m, size=.35, mix=.12) if False else m)
# 2 chiptune-led
B = 60 / 104; chip = np.zeros((int(DUR * SR), 2), np.float32)
melody = [('C5',0),('E5',.5),('G5',1),('B5',1.5),('A5',2),('G5',3),('E5',3.5),('F5',4),('A5',5),('C6',5.5),('B5',6),('G5',7)]
for rep in range(3):
    t0 = rep * 8 * B
    for p, o in melody: add(chip, pulse(hz(p), .22, .25, .5), t0 + o * B, 1, .15)
    for bar in range(8):
        t = t0 + bar * 4 * B; root, ch = PROG[(bar // 2) % 4] if False else PROG[bar % 4]
        add(chip, pulse(hz(root), .4, .25, .28), t, 1, -.1); add(chip, pulse(hz(root), .2, .25, .2), t + 2 * B, 1, -.1)
soft = groove(104, drums=False, piano_mode='chords')
m2 = S.room((soft[:len(chip)] * .5 + chip), size=.3, mix=.1)
save('music-chiptune-led.wav', m2)
# 3 piano + strings minimal
B = 60 / 84; notes = []
def N3(t, inst, p, d, v, pan=0.): notes.append((t, inst, p, d, v, pan, 1.))
for bar in range(int(DUR / (4 * B)) + 1):
    t = bar * 4 * B; root, ch = PROG[bar % 4]
    for j, p in enumerate(ch * 2): N3(t + j * B / 2, 'piano', p, .8, .3, -.2)
    for p in ch[:3]: N3(t, 'violins', p, 4 * B, .3, .25)
m3 = S.render(notes, dur=DUR)
save('music-piano-strings.wav', S.room(m3, size=.5, mix=.18))
# 4 bright pop groove
m4 = groove(112, drums=True, piano_mode='stabs', glock_hook=True, bright=True)
save('music-bright-pop.wav', S.room(m4, size=.3, mix=.1))
print('done')