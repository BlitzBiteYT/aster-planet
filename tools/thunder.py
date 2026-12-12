"""Synthesize a short mono thunder roll for the offline Android package."""
import math, random, struct, sys, wave
rng=random.Random(734)
rate=22050
bass=mid=0.
with wave.open(sys.argv[1],"wb") as sound:
    sound.setparams((1,2,rate,0,"NONE","not compressed"))
    samples=bytearray()
    for i in range(rate*4):
        t=i/rate
        noise=rng.uniform(-1,1)
        mid+=.16*(noise-mid)
        bass+=.032*(mid-bass)
        roll=0.
        for start,volume in [(0,1),(.21,.48),(.56,.56),(1.12,.42),(1.76,.29)]:
            age=t-start
            if age>=0:
                roll+=volume*min(1,age*38)*math.exp(-2.4*age)
        signal=(bass*3.8+mid*.36+noise*.22*math.exp(-9*t))*roll
        samples.extend(struct.pack('<h',round(23000*math.tanh(signal)*min(1,4-t))))
    sound.writeframes(samples)
