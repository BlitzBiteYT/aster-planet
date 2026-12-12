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
