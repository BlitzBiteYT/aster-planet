"""Wide-screen capture and daylight regression. Run from a scratch directory."""
from pathlib import Path
base=Path(__file__).with_name("render.py").read_text().split('def draw(')[0]
exec(base.replace("640,800","1088,500"))
def capture(name,x=0,y=0,z=1,action=0):
    A.Java_space_aster_Main_frame(None,None,w,h,F(x),F(y),F(z),F(16.67),action)
    buf=c.create_string_buffer(w*h*4)
    G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
    assert G.glGetError()==0
    Path(name+'.rgba').write_bytes(buf.raw)
    return buf.raw
capture('start',action=1)
day=capture('bay',z=512)
def mean(data):
    return sum(data[1::4])/(w*h)
sunset=capture('sunset',action=3)
dusk=capture('dusk',action=4)
night=capture('night',action=5)
print("Day / sunset / dusk / night",*[round(mean(a),2) for a in (day,sunset,dusk,night)])
assert mean(day)>mean(dusk)>mean(night)*1.5
assert mean(night)<42 and max(night[2::4])>145
assert day!=sunset
assert A.Java_space_aster_Main_clearance(None,None)==2
capture('noon',action=2)
capture('lagoon',z=.32)
capture('high',z=.39)
capture('aerial',z=.3)
capture('islands',z=.75)
capture('back',action=1)
assert capture('again',z=512)==day
print("Solar phases and repeatable island landing passed")
# Frame the summit with blue sky above and keep the beach out of the sky.
def rgb(i,j):
    start=4*(w*j+i)
    return day[start:start+3]
assert all(rgb(i,h-5)[2]>rgb(i,h-5)[0] for i in range(w//3,2*w//3))
assert sum(day[0::4].count(v) for v in range(253,256)) < w*h*.035
assert capture('beach',action=6)!=night
assert A.Java_space_aster_Main_clearance(None,None)==2
capture('lookout',action=7)
assert 30 < A.Java_space_aster_Main_clearance(None,None) < 400
capture('afterglow',action=4)
capture('stars',action=5)

# Turn inland and walk into the grove, then replay the exact same path.
def inland():
    capture('strand',action=6)
    capture('west',x=.31)
    capture('inland',x=.58)
    return capture('grove',y=.75)

grove=inland()
assert inland()==grove
# Look for green silhouettes against the upper sky, dark rock on the beach
# and wind moving individual blades while the camera remains stationary.
def pixel(frame,x,y):
    i=4*(y*w+x)
    return frame[i:i+3]
assert sum(g>r*1.25 and g>b for x in range(930,w) for y in range(310,h)
           for r,g,b in [pixel(grove,x,y)])>5000
assert sum(max(pixel(day,x,y))<145 for x in range(205,245) for y in range(78,96))>30
for _ in range(8):
    A.Java_space_aster_Main_frame(None,None,w,h,F(0),F(0),F(1),F(16.67),0)
wind=capture('breeze')
assert sum(abs(a-b)>20 for a,b in zip(grove[1:w*4*85:4],wind[1:w*4*85:4]))>2500
print("Grove replay, canopy, beach rock and moving grass passed")

# Simulate sustained slow frames on an actual wide render and compare the
# reflection against its source. The central dark summit should sit between
# brighter reflected slopes at both mesh settings.
def lake_profile(frame):
    def sample(x):
        a=[frame[4*(y*w+i)+1] for y in range(95,145) for i in range(x-22,x+22)]
        return sum(a)/len(a)
    return [round(sample(x)) for x in (300,500,690)]
print('Lagoon reflection', lake_profile(Path('lagoon.rgba').read_bytes()))
for i in range(400):
    percent=A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(35),1)
assert percent==55
capture('budget_bay',action=6)
cheap=capture('budget_lagoon',z=.32)
print('Reduced reflection', lake_profile(cheap))
for frame in (Path('lagoon.rgba').read_bytes(),cheap):
    left,center,right=lake_profile(frame)
    assert center+5 < (left+right)/2
# Budget changes should preserve camera framing, even with coarser meshes.
full=Path('beach.rgba').read_bytes()
reduced=Path('budget_bay.rgba').read_bytes()
assert sum(abs(a-b) for a,b in zip(full[1::4],reduced[1::4]))/(w*h)<12
print("Reduced reflection and framing passed")
