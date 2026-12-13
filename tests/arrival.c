// Measure the shipped renderer on a pbuffer without Android UI or a screen recorder.
// One process per quality. glFinish measures render cost, not display pacing.
#define _POSIX_C_SOURCE 200809L
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <time.h>

extern int Java_space_aster_Main_init(void *, void *);
extern int Java_space_aster_Main_frame(void *, void *, int, int, float, float, float, float, int);
extern int Java_space_aster_Main_clearance(void *, void *);
enum { WIDTH = 1088, HEIGHT = 500, SAMPLES = 60 };

static double now_ms(void) {
    struct timespec ts;
    assert(clock_gettime(CLOCK_MONOTONIC, &ts) == 0);
    return ts.tv_sec * 1000.0 + ts.tv_nsec / 1e6;
}

static int compare(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

static double draw(int quality, int action, float x, float y, float scale) {
    double start = now_ms();
    // 17 ms is inside the controller's hold band at either quality.
    int q = Java_space_aster_Main_frame(NULL, NULL, WIDTH, HEIGHT, x, y, scale, 17, action);
    glFinish();
    double duration = now_ms() - start;
    assert(q == quality && glGetError() == GL_NO_ERROR);
    return duration;
}

int main(int argc, char **argv) {
    assert(argc == 2);
    int quality = atoi(argv[1]);
    assert(quality == 100 || quality == 55);
    EGLDisplay display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
    assert(eglInitialize(display, NULL, NULL));
    EGLint attrs[] = {EGL_SURFACE_TYPE, EGL_PBUFFER_BIT, EGL_RENDERABLE_TYPE, 0x40,
                      EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8,
                      EGL_DEPTH_SIZE, 16, EGL_NONE};
    EGLConfig config;
    EGLint n;
    assert(eglChooseConfig(display, attrs, &config, 1, &n) && n);
    EGLint size[] = {EGL_WIDTH, WIDTH, EGL_HEIGHT, HEIGHT, EGL_NONE};
    EGLSurface surface = eglCreatePbufferSurface(display, config, size);
    EGLint version[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    EGLContext context = eglCreateContext(display, config, EGL_NO_CONTEXT, version);
    assert(eglMakeCurrent(display, surface, surface, context));
    printf("# %s | %s | %dx%d | Clear\n", glGetString(GL_RENDERER), glGetString(GL_VERSION),
           WIDTH, HEIGHT);
    assert(Java_space_aster_Main_init(NULL, NULL));
    if (quality == 55) {
        for (int i = 0; i < 270; ++i)
            Java_space_aster_Main_frame(NULL, NULL, 8, 8, 0, 0, 1, 35, 1);
    }
    draw(quality, 21, 0, 0, 1);
    const char *names[] = {"palm-strand", "western-caldera", "pine-valley", "golden-savanna",
                           "red-mesa", "glacier-lake", "ember-basin", "grove", "lagoon-49m"};
    puts("scene,percent,arrival_ms,warm_median_ms,warm_p95_ms,warm_max_ms,peak_rss_kib");
    for (int i = 0; i < 9; ++i) {
        if (i >= 7) {
            draw(quality, 6, 0, 0, 1);
            if (i == 7) {
                draw(quality, 0, .31f, 0, 1);
                draw(quality, 0, .58f, 0, 1);
            }
        }
        double first = draw(quality, i < 7 ? 6 + i : 0, 0, i == 7 ? .75f : 0,
                            i == 8 ? powf(2.f / 49.f, .4114f) : 1);
        if (i == 8) assert(Java_space_aster_Main_clearance(NULL, NULL) == 49);
        double times[SAMPLES];
        for (int j = 0; j < SAMPLES; ++j) times[j] = draw(quality, 0, 0, 0, 1);
        qsort(times, SAMPLES, sizeof(double), compare);
        struct rusage usage;
        assert(getrusage(RUSAGE_SELF, &usage) == 0);
        printf("%s,%d,%.2f,%.2f,%.2f,%.2f,%ld\n", names[i], quality, first,
               (times[29] + times[30]) / 2, times[56], times[59], usage.ru_maxrss);
        fflush(stdout);
    }
    return 0;
}
