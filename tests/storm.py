"""Ten-second weather reel. Output is bottom-up 1088x500 RGBA at 30 fps."""
from pathlib import Path
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])
buf=c.create_string_buffer(w*h*4)
for i in range(600):
    action={0:6,1:22,120:23,240:24,480:25}.get(i,0)
    A.Java_space_aster_Main_frame(None,None,w,h,F(0),F(0),F(1),F(16.6667),action)
    if i%2:
        G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
        assert G.glGetError()==0
        sys.stdout.buffer.write(buf.raw)
