"""Write a 14 second, 24 fps bottom-up RGBA tour of the native renderer."""
from pathlib import Path
from math import cos, pi
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

buf=c.create_string_buffer(w*h*4)
for action,turn in [(6,.24),(7,.28),(8,-.46),(9,.38),(10,-.33),(11,.58),(12,-.26)]:
    for i in range(48):
        angle=0 if i==0 else .5*turn*(cos(pi*(i-1)/47)-cos(pi*i/47))
        A.Java_space_aster_Main_frame(None,None,w,h,F(-angle/3.5),F(0),F(1),F(16.67),action if i==0 else 0)
        G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
        assert G.glGetError()==0
        sys.stdout.buffer.write(buf.raw)
