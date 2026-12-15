"""Repeat a short route and report current and peak process RSS on Linux."""
from pathlib import Path
import csv
import resource
import sys
from egl_context import Context

ctx = Context(sys.argv[1])
out = csv.writer(sys.stdout)
out.writerow(["lap", "action", "peak_rss_kib", "rss_kib"])
for lap in range(1, 6):
    for action in (6, 13, 6, 24, 6, 5):
        ctx.frame(action)
        for _ in range(12):
            ctx.frame(ms=17, x=.012 if action == 13 else 0)
            ctx.gl.glFinish()
            assert ctx.gl.glGetError() == 0
        status = Path("/proc/self/status").read_text().splitlines()
        rss = next(int(line.split()[1]) for line in status if line.startswith("VmRSS:"))
        out.writerow([lap, action, resource.getrusage(resource.RUSAGE_SELF).ru_maxrss, rss])
        sys.stdout.flush()
