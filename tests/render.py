"""Exercise the shipped native entry points with a real ES context."""
import ctypes as c, sys, os
os.environ.setdefault("EGL_PLATFORM","surfaceless")
E,G,A=map(c.CDLL,["libEGL.so.1","libGLESv2.so.2",sys.argv[1]])
P,I,F=c.c_void_p,c.c_int,c.c_float
def attrs(*args):
    return (I*(len(args)+1))(*args,0x3038)
for fn in (E.eglGetDisplay,E.eglCreatePbufferSurface,E.eglCreateContext):
    fn.restype=P
d=P(E.eglGetDisplay(None))
assert E.eglInitialize(d,None,None)
cfg,n=P(),I()
assert E.eglChooseConfig(d,attrs(0x3033,1,0x3025,16,0x3040,64,0x3024,8,0x3023,8,0x3022,8),c.byref(cfg),1,c.byref(n)) and n.value
w,h=640,800
s=P(E.eglCreatePbufferSurface(d,cfg,attrs(0x3057,w,0x3056,h)))
ctx=P(E.eglCreateContext(d,cfg,None,attrs(0x3098,3)))
assert E.eglMakeCurrent(d,s,s,ctx)
assert A.Java_space_aster_Main_init(None,None)==1
def draw(name,x,zoom,reset):
    q=A.Java_space_aster_Main_frame(None,None,w,h,F(x),F(0),F(zoom),F(16.67),reset)
    assert q==100
    buf=c.create_string_buffer(w*h*4)
    G.glReadPixels(0,0,w,h,0x1908,0x1401,buf)
    assert G.glGetError()==0
    pixels=buf.raw
    assert max(pixels[::4])>140 and len(set(pixels[1::4]))>100
    with open(name+".rgba","wb") as f: f.write(pixels)
    return pixels
a=draw("orbit",0,1,1)
b=draw("region",0,5,0)
assert sum(b[1::4])>sum(a[1::4])
assert draw("rotate",0.4,1,0)!=b
assert draw("reset",0,1,1)==a
print("EGL render, zoom, drag and reset passed")

def contrast(pixels, stride):
    # Mean absolute green-channel difference on the central mountain.
    samples=[abs(pixels[i]-pixels[i+4*stride])
             for y in range(240,560) for x in range(160,480)
             for i in [4*(y*w+x)+1]]
    return sum(samples)/len(samples)

close=draw("summit",0,12,0)
draw("home",0,1,1)
assert draw("repeat",0,12,0)==close
fine,medium=contrast(close,1),contrast(close,6)
print("12x local contrast",fine,medium)
assert fine>0.65 and medium>3

depth=I()
G.glGetIntegerv(0x0D56,c.byref(depth))
assert depth.value>=16
entry=draw("entry",0,1.001,0)
assert sum(abs(a-b) for a,b in zip(close[1::4],entry[1::4]))/(w*h)<12
valley=draw("valley",0,8/1.001,0)
surface=draw("surface",0,512/96,0)
assert G.glIsEnabled(0x0B71)
assert len(set(surface[1::4]))>120 and surface!=valley
assert draw("turn",.35,1,0)!=surface
assert draw("return",0,1,1)==a
print("Descent, depth, surface turn and orbital reset passed")

# Same starting location, same eye height. Assess the foreground separately
# from sky and distant snow to catch missing detail and blown highlights.
# Match the four animation ticks elapsed during the initial descent.
for factor in (12,1.01,1):
    draw("animation_tick",0,factor,0)
assert draw("land_again",0,512,0)==surface
front=surface[1:4*w*220:4]
edge=sum(abs(v-u) for v,u in zip(front,front[1:]))/len(front)
span=sorted(front)
spread=span[-len(front)//10]-span[len(front)//10]
print("Foreground contrast and middle 80% range",edge,spread)
assert spread>18 and edge>0.25
assert sum(v>=253 or v<=2 for v in front)<len(front)*0.03
for i in range(200):
    q=A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(34),0)
assert q<=75 and G.glGetError()==0
print("Reduced mesh rendered")
