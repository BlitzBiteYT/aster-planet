"""Replay camera changes and reproject skyline pixels between two headings."""
from pathlib import Path
from math import sin, cos
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def skyline(frame,x):
    for j in range(h-1,0,-1):
        i=4*(j*w+x)
        r,g,b=frame[i:i+3]
        if b<118 or b-r<32:
            return j
    raise AssertionError(x)

def drift(a,b,yaw):
    t=-.11620367
    f=h/(2*.526)
    errors=[]
    for x in range(245,862):
        y=skyline(a,x)
        right=(x+.5-w/2)/f
        up=(y+.5-h/2)/f
        z=cos(t)+up*sin(t)
        vertical=up*cos(t)-sin(t)
        u=right*cos(yaw)-z*sin(yaw)
        v=right*sin(yaw)+z*cos(yaw)
        depth=v*cos(t)-vertical*sin(t)
        xx=int(w/2+u*f/depth)
        yy=h/2+(v*sin(t)+vertical*cos(t))*f/depth-.5
        if 0<=xx<w:
            errors.append(abs(skyline(b,xx)-yy))
    return sum(errors)/len(errors),sorted(errors)[int(.95*len(errors))]

a=capture('steady',action=6)
turn=drift(a,capture('turned',x=-.22/3.5),.22)
print("Rotation error in pixels, mean and p95",turn)
s=a[1:w*4*42:4]
grain=sum(abs(i-j) for i,j in zip(s,s[1:]))/len(s)
print("Beach adjacent variation",grain)
night=capture('moonlight',action=5)
sea=night[2:w*4*180:4]
print("Blue at night",sum(sea)/len(sea))
capture('map',action=1)
capture('darkmap',z=11,action=5)
down=capture('nightfall',z=19/11)
up=capture('ascent',z=11/19)
def light(x):
    return sum(x[1::4])/(w*h)
print("Night handover",light(up),light(down))
for i in range(300):
    A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(35),1)
lod=drift(a,capture('fallback',action=6),0)
print("Budget skyline error",lod)
assert turn[0]<.75 and turn[1]<1.75
assert lod[1]<.1
assert grain<.5
assert sum(sea)/len(sea)>22
assert abs(light(up)-light(down))<24

# In the fixed nadir view the north shore should move in proportion to zoom.
capture("reset",action=1)
prev=1
scales=[]
for zoom in (6,7,8,10,12):
    data=capture('rail'+str(zoom),z=zoom/prev)
    distances=[]
    for x in range(528,560):
        def blue(y):
            return data[4*(y*w+x)+2]-data[4*(y*w+x)+1]
        sea_start=next(j for j in range(252,h) if blue(j)>10)
        land_start=next(j for j in range(sea_start+1,h) if blue(j)<0)
        distances.append(land_start-h//2)
    scales.append(sorted(distances)[16]/zoom)
    prev=zoom
print('Shore distance per zoom',scales)
assert max(scales)/min(scales)<1.12
