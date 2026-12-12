"""Replay quality changes at 49 m with a fixed window, including reflections."""
from pathlib import Path
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def draw(ms, action=0, zoom=1):
    return A.Java_space_aster_Main_frame(None,None,w,h,F(0),F(0),F(zoom),F(ms),action)

draw(16,6)
draw(16,0,(2/49)**.4114)
assert A.Java_space_aster_Main_clearance(None,None)==49
elapsed=2
for ms,steps in [(34,[85,70,55]),(16,[65,75,85,95,100])]:
    for expected in steps:
        for i in range(89-elapsed):
            # Only read back the transition. Restrict intervening fragment work.
            G.glEnable(0x0c11)
            G.glScissor(0,0,8,8)
            draw(ms)
            G.glDisable(0x0c11)
        elapsed=0
        G.glClearColor(F(1),F(0),F(1),F(1))
        G.glClear(0x4000)
        q=draw(ms)
        assert q==expected,(q,expected)
        vp=(I*4)()
        G.glGetIntegerv(0x0ba2,vp)
        assert tuple(vp)==(0,0,round(w*q/100),round(h*q/100)),(q,list(vp))
        buf=c.create_string_buffer(w*h*4)
        G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
        assert G.glGetError()==0
        pixels=buf.raw
        assert b'\xff\x00\xff\xff' not in pixels
        for j in (0,h-1):
            for i in (0,w-1):
                k=4*(j*w+i)
                assert max(pixels[k:k+3])>20
        print('Full frame at',q)
