"""Write a scripted 1088x500 bottom-up RGBA stream at 24 fps to stdout."""
from pathlib import Path
from math import cos, pi
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def frame(action=0,zoom=1,turn=0,save=True):
    A.Java_space_aster_Main_frame(None,None,w,h,F(-turn/3.5),F(0),F(zoom),F(16.666),action)
    if save:
        buf=c.create_string_buffer(w*h*4)
        G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
        assert G.glGetError()==0
        sys.stdout.buffer.write(buf.raw)

def smooth(i,n):
    return .5-.5*cos(pi*i/n)

# Wide turn at the initial beach, then a continuous descent through the old seam.
frame(6,save=False)
for i in range(96):
    frame(turn=.86*(smooth(i+1,96)-smooth(i,96)))
frame(1,save=False)
prev=1
for start,end,n in [(4,17,90),(17,118,116),(118,512,60)]:
    for i in range(n):
        z=start*(end/start)**smooth(i+1,n)
        frame(zoom=z/prev)
        prev=z
# The same angle under the three lighting shortcuts.
for action in [7,4,5]:
    for i in range(48):
        frame(action=action if i==0 else 0)
