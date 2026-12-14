package space.aster;

/** Render-thread pinch smoothing in logarithmic zoom units. */
final class Zoom {
    private double target, current;
    void sync(float zoom){ target=current=Math.log(Math.max(1,Math.min(512,zoom))); }
    void cancel(){ target=current; }

    float step(float pinch, float ms, int action) {
        if(action==1 || (action>=6 && action<=15)){
            target=current=Math.log(action==1?1:action==7?112:action==15?59:512);
            return 1;
        }
        if(pinch>0 && !Float.isInfinite(pinch))
            target=Math.min(Math.log(512),Math.max(0,target+Math.log(pinch)));
        double dt=Math.min(32,Math.max(1,ms));
        double delta=target-current;
        double move=Math.abs(delta)<.001 ? delta : delta*(1-Math.exp(-dt/48));
        move=Math.max(-.0037*dt,Math.min(.0037*dt,move));
        current+=move;
        return (float)Math.exp(move);
    }
}
