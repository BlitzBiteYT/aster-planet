"""Build short offline mono loops with a half-second crossfade at the seam."""
from array import array
from math import exp, pi, sin, tanh
from pathlib import Path
from random import Random
import sys
import wave

RATE, LENGTH = 16000, 10
n, fade = RATE * LENGTH, RATE // 2
out = Path(sys.argv[1])
rng = Random(734)
names = ["surf", "falls", "grove", "bells", "rain", "wind"]
tracks = [array('f') for _ in names]
lo = mid = hi = 0.
for i in range(n + fade):
    t = i / RATE
    noise = rng.uniform(-1., 1.)
    lo += .029*(noise-lo)
    mid += .18*(noise-mid)
    hi += .45*(noise-hi)
    swell = (.51+.45*sin(1.24*t+.47*sin(.81*t)))**2
    surf = (lo*2.85+mid*.62+hi*.21)*(.28+.84*swell)
    falls = (.76+.18*sin(3.9*t))*(mid*.82+hi*.28+lo*1.4)
    rustle = (mid-lo)*(.55+.25*sin(2.8*t)+.12*sin(5.3*t))
    for start, pitch in [(2.3,1210),(2.53,1540),(7.2,1860)]:
        u = t-start
        if 0 < u < .17:
            rustle += .097*sin(2*pi*(pitch+830*u)*u)*sin(pi*u/.17)**2
    bells = 0.
    for start, pitch in [(1.15,587.33),(2.06,880),(5.7,440),(6.25,659.25)]:
        u = t-start
        if u >= 0:
            bells += .29*min(1,u*45)*exp(-1.92*u)*(sin(2*pi*pitch*u)+.3*sin(2*pi*pitch*2.011*u))
    rain = (noise*.12+hi*.28+mid*.34)*(.88+.12*sin(t*1.87))
    breeze = lo*.87 + (.068*sin(2*pi*110*t)+.049*sin(2*pi*165*t))*(.68+.29*sin(1.885*t))
    for track, sample in zip(tracks, [surf,falls,rustle,bells,rain,breeze]):
        track.append(sample)
for name, track in zip(names,tracks):
    pcm = array('h')
    for i in range(n):
        a = min(1,i/fade)
        signal = track[i] if i>=fade else a*track[i]+(1-a)*track[i+n]
        pcm.append(round(23500*tanh(signal)))
    if sys.byteorder == 'big':
        pcm.byteswap()
    with wave.open(str(out/(name+".wav")), "wb") as sound:
        sound.setparams((1,2,RATE,0,"NONE","not compressed"))
        sound.writeframes(pcm.tobytes())

# Overlapping fifths and ninths with a slow attack for sunrise and orbit.
# All notes are generated locally and terminate at the loop boundary.
def write_clip(name, values):
    pcm = array('h', (round(28000*tanh(v)) for v in values))
    if sys.byteorder == 'big':
        pcm.byteswap()
    with wave.open(str(out/(name+'.wav')), 'wb') as sound:
        sound.setparams((1,2,RATE,0,'NONE','not compressed'))
        sound.writeframes(pcm.tobytes())

def pad(t):
    return sum(.14*sin(pi*u/8)**2*(sin(2*pi*f*u)+.21*sin(2*pi*(f*2+.37)*u))
               for i,f in enumerate((146.83,220.,329.63,440.,196.,293.66,369.99,493.88))
               for u in [(t-i*2.5)%20] if u<8)

write_clip('score',(pad(i/RATE) for i in range(RATE*20)))
def step(roughness,pitch):
    smooth=0.
    for i in range(RATE//3):
        t=i/RATE
        smooth+=roughness*(rng.uniform(-1,1)-smooth)
        crunch=.8*exp(-19*t)+.44*exp(-33*abs(t-.089))
        yield min(1,t*430)*(.4*exp(-36*t)*sin(2*pi*pitch*t)+crunch*smooth)

for name,amount,pitch in [('grass',.17,91),('snow',.72,119),('sand',.39,68),('rock',.08,171)]:
    write_clip(name,step(amount,pitch))

# A short two-note latch for the field tablet. The close cue plays at a lower rate.
def latch(t):
    return sum(.32*min(1,260*u)*exp(-24*u)*sin(2*pi*f*u)
               for start,f in ((0,659.25),(.052,987.77)) for u in [max(0,t-start)])
write_clip('tablet',(latch(i/RATE) for i in range(RATE//3)))
