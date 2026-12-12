"""Synchronized host renderer timings. No claim about Android frame pacing."""
from pathlib import Path
from statistics import median
from time import perf_counter
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def frame(x=0,y=0,action=0):
    q=A.Java_space_aster_Main_frame(None,None,w,h,F(x),F(y),F(1),F(16.67),action)
    G.glFinish()
    assert G.glGetError()==0
    return q

for quality in (100,55):
    if quality==55:
        for i in range(360):
            A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(35),1)
    for scene in ('beach','inland','storm'):
        assert frame(action=6)==quality
        if scene=='storm': frame(action=24)
        if scene=='inland':
            frame(x=.89)
            frame(y=.9)
        times=[]
        for i in range(24):
            start=perf_counter()
            assert frame()==quality
            times.append((perf_counter()-start)*1000)
        print(scene,quality,round(median(times[4:]),2),'ms',flush=True)
