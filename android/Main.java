package space.aster;

import android.app.Activity;
import android.os.Bundle;
import android.opengl.GLSurfaceView;
import android.view.*;
import android.widget.TextView;
import android.widget.FrameLayout;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;
import java.util.Locale;

public final class Main extends Activity implements GLSurfaceView.Renderer {
    static { System.loadLibrary("aster"); }
    private static native int init();
    private static native int clearance();
    private static native int thunder();
    private static native void configure(int preset,int distance,int resolution,int foliage,
        int reflections,int shadows,int clouds,int slow,int noFlash,int weather);
    private Options options;
    private volatile int[] settings;
    private int[] applied;
    private static native long soundscape();
    private Soundscape audio;
    private long soundTick;
    private long nextFrame;
    private final Choreographer.FrameCallback scheduler=new Choreographer.FrameCallback(){
        public void doFrame(long now){
            long period=settings[7]==0 ? 16666667L : 33333333L;
            if(now+750000L>=nextFrame){
                view.requestRender();
                if(nextFrame==0 || now-nextFrame>period) nextFrame=now;
                nextFrame+=period;
            }
            Choreographer.getInstance().postFrameCallback(this);
        }
    };
    void applySettings(int[] snapshot){settings=snapshot; nextFrame=0;}
    void visitRiver(int stop){
        synchronized(input){reset=stop; dx=dy=0; scale=1;}
        nextLight=3;
        nextView=6;
    }
    private static native int frame(int w,int h,float dx,float dy,float scale,float ms,int reset);
    private GLSurfaceView view;
    private final Zoom zoom = new Zoom();
    private TextView stats;
    private static final String[] STOPS={
        "Palm Strand", "Western Caldera", "Pine Valley", "Golden Savanna",
        "Red Mesa", "Glacier Lake", "Ember Basin"
    };
    private final Object input = new Object();
    private float dx, dy, scale=1, lastX, lastY;
    private int reset=6, width, height, quality=100, frames;
    private long last, start;
    private int nextLight=3, nextView=7;
    private long twoDown;
    private boolean showStats;
    private String latest="";

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        audio=new Soundscape(this);
        view=new GLSurfaceView(this);
        view.setEGLContextClientVersion(3);
        view.setEGLConfigChooser(8,8,8,0,16,0);
        view.setPreserveEGLContextOnPause(true);
        view.setRenderer(this);
        view.setRenderMode(GLSurfaceView.RENDERMODE_WHEN_DIRTY);
        TextView weather=new TextView(this);
        options=new Options(this,weather);
        setContentView(view);
        stats=new TextView(this);
        stats.setTextSize(11);
        stats.setLetterSpacing(0.09f);
        stats.setShadowLayer(5,0,1,0xff000000);
        stats.setText("Tap for light  ·  Hold for next biome  ·  Double tap for orbit\nDrag to explore  ·  Pinch to zoom  ·  Two-finger tap for FPS");
        stats.setTextColor(0xffffffff);
        stats.postDelayed(()->{ if(!showStats) stats.animate().alpha(0f).setDuration(600); },5800);
        stats.setGravity(Gravity.CENTER);
        FrameLayout.LayoutParams params=new FrameLayout.LayoutParams(-1,-2,Gravity.BOTTOM);
        params.bottomMargin=(int)(48*getResources().getDisplayMetrics().density);
        addContentView(stats,params);
        TextView place=new TextView(this);
        place.setTextSize(15);
        place.setGravity(Gravity.CENTER);
        place.setLetterSpacing(.11f);
        place.setTextColor(0xffffffff);
        place.setShadowLayer(6,0,2,0xcc000000);
        place.setAlpha(0);
        FrameLayout.LayoutParams label=new FrameLayout.LayoutParams(-1,-2,Gravity.TOP);
        label.topMargin=(int)(28*getResources().getDisplayMetrics().density);
        addContentView(place,label);
        float dp=getResources().getDisplayMetrics().density;
        weather.setGravity(Gravity.CENTER);
        weather.setTextSize(12);
        weather.setLetterSpacing(.045f);
        weather.setTextColor(0xffffffff);
        android.graphics.drawable.GradientDrawable panel=new android.graphics.drawable.GradientDrawable();
        panel.setColor(0x99203b53);
        panel.setCornerRadius(24*dp);
        weather.setBackground(panel);
        TextView menu=new TextView(this);
        menu.setGravity(Gravity.CENTER);
        menu.setTextSize(13);
        menu.setTextColor(0xffffffff);
        menu.setText("Settings");
        menu.setBackground(panel.getConstantState().newDrawable().mutate());
        menu.setOnClickListener(v->options.show());
        FrameLayout.LayoutParams startButton=new FrameLayout.LayoutParams((int)(92*dp),(int)(48*dp),Gravity.TOP|Gravity.START);
        startButton.topMargin=(int)(12*dp);
        startButton.setMarginStart((int)(12*dp));
        addContentView(menu,startButton);
        FrameLayout.LayoutParams control=new FrameLayout.LayoutParams((int)(104*dp),(int)(48*dp),Gravity.TOP|Gravity.END);
        control.topMargin=(int)(12*dp);
        control.setMarginEnd((int)(12*dp));
        addContentView(weather,control);
        ScaleGestureDetector pinch=new ScaleGestureDetector(this,new ScaleGestureDetector.SimpleOnScaleGestureListener(){
            public boolean onScale(ScaleGestureDetector d){
                synchronized(input){ scale*=(float)Math.pow(d.getScaleFactor(),1.45); }
                return true;
            }
        });
        pinch.setQuickScaleEnabled(false);
        GestureDetector taps=new GestureDetector(this,new GestureDetector.SimpleOnGestureListener(){
            public boolean onDown(MotionEvent e){return true;}
            public boolean onDoubleTap(MotionEvent e){
                synchronized(input){reset=1;}
                place.animate().cancel();
                place.setAlpha(0);
                nextView=6;
                nextLight=3;
                return true;
            }
            public void onLongPress(MotionEvent e){
                synchronized(input){reset=nextView;}
                place.animate().cancel();
                place.setText(STOPS[nextView-6]);
                place.setAlpha(1);
                place.animate().alpha(0).setStartDelay(1550).setDuration(500).start();
                nextLight=(nextView==7 || nextView==12)?4:3;
                nextView=6+(nextView-5)%STOPS.length;
            }
            public boolean onSingleTapConfirmed(MotionEvent e){
                synchronized(input){reset=nextLight;}
                nextLight=nextLight==5?2:nextLight+1;
                return true;
            }
        });
        view.setOnTouchListener((v,e)->{
            int event=e.getActionMasked();
            if(event==MotionEvent.ACTION_POINTER_DOWN)
                twoDown=e.getPointerCount()==2?e.getEventTime():0;
            if(pinch.isInProgress()) twoDown=0;
            if(event==MotionEvent.ACTION_POINTER_UP && twoDown!=0 && e.getEventTime()-twoDown<230){
                showStats=!showStats;
                stats.animate().cancel();
                stats.setText(latest);
                stats.setAlpha(showStats?1f:0f);
            }
            pinch.onTouchEvent(e);
            taps.onTouchEvent(e);
            int index=e.getActionMasked()==MotionEvent.ACTION_POINTER_UP && e.getActionIndex()==0?1:0;
            float x=e.getX(index), y=e.getY(index);
            if(e.getPointerCount()==1 && e.getActionMasked()==MotionEvent.ACTION_MOVE){
                float unit=Math.max(1,Math.min(v.getWidth(),v.getHeight()));
                synchronized(input){dx+=(x-lastX)/unit; dy+=(y-lastY)/unit;}
            }
            lastX=x; lastY=y;
            return true;
        });
    }

    @Override public void onConfigurationChanged(android.content.res.Configuration cfg){
        super.onConfigurationChanged(cfg);
        options.dismiss();
    }
    public void onSurfaceCreated(GL10 gl,EGLConfig cfg){
        if(init()!=1)throw new IllegalStateException("Aster needs OpenGL ES 3.0");
        last=start=0; applied=null;
    }
    public void onSurfaceChanged(GL10 gl,int w,int h){ width=w; height=h; }
    public void onDrawFrame(GL10 gl){
        int[] values=settings;
        if(values!=applied){
            configure(values[0],values[1],values[2],values[3],values[4],values[5],values[6],values[7],values[8],values[9]);
            applied=values;
        }
        long now=System.nanoTime();
        float ms=last==0?16.67f:(now-last)/1e6f;
        last=now;
        float x,y,s;
        int r;
        synchronized(input){
            x=dx; y=dy; s=scale; r=reset;
            dx=dy=0; scale=1; reset=0;
        }
        quality=frame(width,height,x,y,zoom.step(s,ms,r),ms,r);
        boolean roll=thunder()!=0;
        if(roll || now-soundTick>=95000000L){
            audio.update(now,soundscape(),roll,values);
            soundTick=now;
        }
        if(start==0){ start=now; frames=0; }
        frames++;
        if(now-start>1000000000L){
            int metres=clearance();
            String mode=metres==0?"ORBIT":metres+" m AGL";
            final String message=String.format(Locale.US,"%s    ·    %.1f FPS    ·    %d × %d",mode,frames*1e9/(now-start),Math.max(1,(width*quality+50)/100),Math.max(1,(height*quality+50)/100));
            stats.post(()->{latest=message; if(showStats)stats.setText(message);});
            start=now; frames=0;
        }
    }

    protected void onPause(){
        Choreographer.getInstance().removeFrameCallback(scheduler);
        view.onPause();
        audio.pause();
        super.onPause();
    }
    protected void onDestroy(){options.dismiss();audio.release();super.onDestroy();}
    protected void onResume(){
        super.onResume();
        nextFrame=0;
        audio.resume();
        view.onResume();
        Choreographer.getInstance().postFrameCallback(scheduler);
    }
}
