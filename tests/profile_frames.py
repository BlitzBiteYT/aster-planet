"""Repeatable synchronized frame and submission timings, outside gameplay."""
import argparse
import csv
import ctypes as c
import math
import resource
import statistics
import sys
import time
from egl_context import Context

parser = argparse.ArgumentParser()
parser.add_argument("library")
parser.add_argument("--frames", type=int, default=120)
parser.add_argument("--low", action="store_true")
args = parser.parse_args()
assert args.frames > 0
ctx = Context(args.library)
gl = ctx.gl
if args.low:
    # Match Auto at budget 55, including contact shadows. Zero-time scene
    # setup frames would otherwise trigger quality recovery partway through.
    ctx.app.Java_space_aster_Main_configure(None, None, 2, 2, 1, 2, 2, 1, 1, 0, 0, 0)

# GPU timestamps are optional. Discard disjoint samples. Never wait for GL
# in the app itself. Submission includes driver work and any queue stalls.
gl.glGetString.restype = c.c_char_p
timer = b"GL_EXT_disjoint_timer_query" in gl.glGetString(0x1F03).split()
if timer:
    ctx.egl.eglGetProcAddress.restype = c.c_void_p
    getter = ctx.egl.eglGetProcAddress(b"glGetQueryObjectui64vEXT")
    timer = bool(getter)
if timer:
    read_ns = c.CFUNCTYPE(None, c.c_uint, c.c_uint, c.POINTER(c.c_uint64))(
        getter)
    query, ns, disjoint = c.c_uint(), c.c_uint64(), c.c_int()
    gl.glGenQueries(1, c.byref(query))

def percentile(values, p):
    return round(sorted(values)[math.ceil(p*len(values))-1], 3) if values else ""

out = csv.writer(sys.stdout)
out.writerow("scene scale mean_fps slowest_1pct_fps median_ms p95_ms p99_ms max_ms submit_p95_ms gpu_p95_ms peak_rss_kib".split())
for scene, action in [("orbit",1), ("descent",1), ("beach",6), ("grove",6),
                      ("lagoon",6), ("river",13), ("storm",6), ("sunset",6), ("night",6)]:
    ctx.frame(21)
    ctx.frame(action)
    if scene == "grove":
        ctx.frame(x=.89)
        ctx.frame(y=.9)
    if scene == "lagoon":
        ctx.frame(zoom=(2/49)**.4114)
    ctx.frame({"storm":24, "night":5, "sunset":3}.get(scene,0))
    for _ in range(4):
        ctx.frame()
    gl.glFinish()
    full, submit, gpu = [], [], []
    zoom = 512**(1/args.frames) if scene == "descent" else 1
    for i in range(args.frames):
        if timer:
            gl.glBeginQuery(0x88BF, query)
        start = time.perf_counter()
        scale = ctx.frame(zoom=zoom, ms=17)
        submit.append(1000*(time.perf_counter()-start))
        assert scale == (55 if args.low else 100)
        if timer:
            gl.glEndQuery(0x88BF)
        gl.glFinish()
        full.append(1000*(time.perf_counter()-start))
        if timer:
            read_ns(query, 0x8866, c.byref(ns))
            gl.glGetIntegerv(0x8FBB, c.byref(disjoint))
            if not disjoint.value:
                gpu.append(ns.value/1e6)
        assert gl.glGetError() == 0
    tail = sorted(full)[-math.ceil(.01*len(full)):]
    out.writerow([scene,scale, round(1000/statistics.mean(full),2), round(1000/statistics.mean(tail),2),
                  *[percentile(full,p) for p in (.5,.95,.99,1)],percentile(submit,.95),
                  percentile(gpu,.95),resource.getrusage(resource.RUSAGE_SELF).ru_maxrss])
    sys.stdout.flush()
