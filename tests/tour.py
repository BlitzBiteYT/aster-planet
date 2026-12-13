"""Write a native 24 fps RGBA tour. Add --river for three extra stops."""
import sys
from math import cos, pi
from egl_context import Context

ctx = Context(sys.argv[1])
route = [(6, .24), (7, .28), (8, -.46), (9, .38), (10, -.33), (11, .58), (12, -.26)]
if "--river" in sys.argv:
    route = [(6, .13), (13, -.20), (14, -.25), (15, .11), (7, .21),
             (8, -.28), (9, .29), (10, -.19), (11, .19), (12, -.22)]
    # Keep the recorded tour at full detail regardless of playback cadence.
    ctx.app.Java_space_aster_Main_configure(None, None, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0)

for action, turn in route:
    for i in range(48):
        angle = 0 if i == 0 else .5*turn*(cos(pi*(i-1)/47)-cos(pi*i/47))
        ctx.frame(action if i == 0 else 0, x=-angle/3.5,
                  ms=1000/24 if "--river" in sys.argv else 16.67)
        sys.stdout.buffer.write(ctx.pixels())
