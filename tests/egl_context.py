"""Surfaceless ES 3 context shared by the native renderer tests."""
import ctypes as c
import os

P, I, F = c.c_void_p, c.c_int, c.c_float


def attrs(*args):
    return (I * (len(args) + 1))(*args, 0x3038)


class Context:
    def __init__(self, library, width=1088, height=500):
        os.environ.setdefault("EGL_PLATFORM", "surfaceless")
        self.width, self.height = width, height
        self.egl, self.gl, self.app = map(c.CDLL, ["libEGL.so.1", "libGLESv2.so.2", library])
        egl = self.egl
        for fn in (egl.eglGetDisplay, egl.eglCreatePbufferSurface, egl.eglCreateContext):
            fn.restype = P
        display = P(egl.eglGetDisplay(None))
        assert egl.eglInitialize(display, None, None)
        cfg, count = P(), I()
        requirements = attrs(0x3033, 1, 0x3025, 16, 0x3040, 64, 0x3024, 8, 0x3023, 8, 0x3022, 8)
        assert egl.eglChooseConfig(display, requirements, c.byref(cfg), 1, c.byref(count)) and count.value
        size = attrs(0x3057, width, 0x3056, height)
        surface = P(egl.eglCreatePbufferSurface(display, cfg, size))
        ctx = P(egl.eglCreateContext(display, cfg, None, attrs(0x3098, 3)))
        assert egl.eglMakeCurrent(display, surface, surface, ctx)
        assert self.app.Java_space_aster_Main_init(None, None) == 1

    def frame(self, action=0, x=0, y=0, zoom=1, ms=0, small=False):
        w, h = (8, 8) if small else (self.width, self.height)
        return self.app.Java_space_aster_Main_frame(
            None, None, w, h, F(x), F(y), F(zoom), F(ms), action
        )

    def reduce_quality(self):
        # Leave three complete slow 90-frame windows even if we start mid-window.
        for _ in range(360):
            quality = self.frame(action=1, ms=35, small=True)
        assert quality == 55

    def pixels(self):
        buf = c.create_string_buffer(self.width * self.height * 4)
        self.gl.glReadPixels(0, 0, self.width, self.height, 0x1908, 0x1401, buf)
        assert self.gl.glGetError() == 0
        return buf.raw
