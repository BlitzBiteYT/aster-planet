"""Replay camera changes and reproject skyline pixels between two headings."""
from pathlib import Path
from projection import turn_pixel
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def skyline(frame,x):
    # Start on the lower slope. The first blue sky above it separates
    # the continuous mountain from the three suspended islands.
    for j in range(200,h):
        if frame[4*(j*w+x)+2]>174:
            return j-1
    raise AssertionError(x)

def drift(a,b,yaw):
    errors=[]
    # Limit the mountain test to unobstructed rock. Blue waterfalls can
    # otherwise register as sky. river.py reprojects those ribbons separately.
    for x in range(280,862):
        if 351 <= x <= 383 or 713 <= x <= 800:
            continue
        y=skyline(a,x)
        u,v=turn_pixel(x,y,yaw,w,h)
        xx,yy=int(u),v-.5
        if 0<=xx<w:
            errors.append(abs(skyline(b,xx)-yy))
    assert len(errors)>450
    return sum(errors)/len(errors),sorted(errors)[int(.95*len(errors))]

a=capture('steady',action=6)
turn=drift(a,capture('turned',x=-.22/3.5),.22)
print("Rotation error in pixels, mean and p95",turn)
# Check solid sand between the tufts and the foam, away from the rocks.
s=bytes(a[4*(w*j+i)+1] for j in range(79,90) for i in range(266,354))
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
# Compare both geometry settings at the same raster size. Upscale the
# full-detail reference with the same linear filter as the reduced frame.
rw,rh=round(w*.55),round(h*.55)
assert A.Java_space_aster_Main_frame(None,None,rw,rh,F(0),F(0),F(1),F(16),6)==100
texture,fb=I(),I()
G.glActiveTexture(0x84c7)
G.glGenTextures(1,c.byref(texture))
G.glBindTexture(0x0de1,texture)
source=c.create_string_buffer(rw*rh*4)
G.glReadPixels(0,0,rw,rh,0x1908,0x1401,source)
G.glTexImage2D(0x0de1,0,0x8058,rw,rh,0,0x1908,0x1401,source)
G.glGenFramebuffers(1,c.byref(fb))
G.glBindFramebuffer(0x8ca8,fb)
G.glFramebufferTexture2D(0x8ca8,0x8ce0,0x0de1,texture,0)
G.glBlitFramebuffer(0,0,rw,rh,0,0,w,h,0x4000,0x2601)
G.glBindFramebuffer(0x8ca8,0)
reference=c.create_string_buffer(w*h*4)
G.glReadPixels(0,0,w,h,0x1908,0x1401,reference)
assert G.glGetError()==0
for i in range(300):
    A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(35),1)
fallback=capture('fallback',action=6)
lod=drift(reference.raw,fallback,0)
assert drift(a,fallback,0)[1] <= 2.5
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
