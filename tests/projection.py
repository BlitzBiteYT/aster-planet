"""Reproject a bottom-up pixel center at Palm Strand after turning in place."""
from math import cos, sin


def turn_pixel(x, y, yaw, w, h):
    tilt = -.11620367
    f = h / (2 * .526)
    right, up = (x + .5 - w/2) / f, (y + .5 - h/2) / f
    forward = cos(tilt) + up * sin(tilt)
    vertical = up * cos(tilt) - sin(tilt)
    u = right * cos(yaw) - forward * sin(yaw)
    v = right * sin(yaw) + forward * cos(yaw)
    scale = f / (v * cos(tilt) - vertical * sin(tilt))
    return w/2 + scale * u, h/2 + scale * (v * sin(tilt) + vertical * cos(tilt))
