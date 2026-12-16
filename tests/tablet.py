"""Read-only tablet survey, expedition and pose checks in the real renderer."""
import ctypes as c
from pathlib import Path
import sys
from egl_context import Context,F
from reference import save_png

reel="--reel" in sys.argv[2:]
ctx=Context(sys.argv[1],860,438) if reel else Context(sys.argv[1],900,600)
app=ctx.app
app.Java_space_aster_Main_survey.restype=c.c_int64
app.Java_space_aster_Main_conditions.restype=c.c_int64
app.Java_space_aster_Main_pose.restype=F
def call(name,*args):
    return getattr(app,'Java_space_aster_Main_'+name)(None,None,*args)
def play(op,a=0,b=0):
    return call('play',op,a,b)
def capture(moving=False):
    return [call('pose',i) for i in range(9) if not moving or i!=4], [play(31,i) for i in range(play(30)) if not moving or i!=10]
def wait(frames):
    for _ in range(frames):
        ctx.frame(ms=40,small=True)
def save(name):
    ctx.frame()
    image=ctx.pixels()
    save_png(Path('tablet-'+name+'.png'),ctx.width,ctx.height,image)
    return image

none=-(1<<63)
ctx.frame(1)
assert call('survey',8)==none and call('conditions',0)>>24==1
ctx.frame(6)
ctx.frame(20)
assert (call('conditions',0)&255)!=(call('conditions',45)&255)
for kind in range(1,13):
    ctx.frame(20+kind)
    call('conditions',30)
    if kind not in [4,6]:assert call('conditions',0)&255==kind
ctx.frame(21)
assert play(1)==0
wait(1)
before=capture()
tile=[call('chart',16384+i) for i in range(0,8192,61)]
assert len(set(tile))>3 and tile!=[call('chart',8192+i) for i in range(0,8192,61)]
assert call('chart',24576)==0 and capture()==before
for mode in [8,9]:
    v=call('survey',mode)
    assert v!=none and 0<=v>>56<=120
    assert v==call('survey',mode)
for kind in range(1,8):
    v=call('survey',kind)
    assert capture()==before and play(0,19)==-1
    if kind==7:assert v>>56==12
    if v==none:continue
    assert play(6,kind)==0 and play(0,19)==v>>56
    for axis in [0,1]:
        q=(v>>(28 if axis==0 else 0))&0xfffffff
        if q&0x8000000:q-=1<<28
        assert abs(play(0,42+axis)-q)<=1
    play(27)
assert play(29)==0
wait(40)
before=capture(True)
idle=save('idle')
assert play(37,1)==0
wait(6)
reach=save('reach')
wait(12)
reading=save('reading')
assert len({idle,reach,reading})==3 and capture(True)==before
assert play(37,0)==0
wait(16)
assert capture(True)==before
# An interrupted read and a reduced-motion open/close leave no saved pose.
assert play(37,1)==0
wait(4)
assert play(37,0)==0
wait(5)
for state in (1,0):
    assert play(37,state,1)==0
    ctx.frame()
    assert capture(True)==before

if reel:
    call("configure",3,0,0,0,0,0,0,0,0,0)
    for i in range(55):
        if i==5:assert play(37,1)==0
        if i==36:assert play(37,0)==0
        ctx.frame(ms=1000/30)
        save_png(Path(f"rig-{i:03d}.png"),ctx.width,ctx.height,ctx.pixels())
print("Tablet pose, signed coordinates, survey agreement, forecasts, preview and save isolation passed")
