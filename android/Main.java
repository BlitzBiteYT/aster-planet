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
    private static native int frame(int w,int h,float dx,float dy,float scale,float ms,int reset);
    private GLSurfaceView view;
    private TextView stats;
    private final Object input = new Object();
    private float dx, dy, scale=1, lastX, lastY;
    private int reset, width, height, quality=100, frames;
    private volatile int requested=100;
    private long last, start;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        view=new GLSurfaceView(this);
        view.setEGLContextClientVersion(3);
        view.setEGLConfigChooser(8,8,8,0,16,0);
        view.setPreserveEGLContextOnPause(true);
        view.setRenderer(this);
        view.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->resize());
        setContentView(view);
        stats=new TextView(this);
        stats.setTextColor(0xffb6e7fa);
        stats.setTextSize(12);
        stats.setLetterSpacing(0.09f);
        stats.setShadowLayer(5,0,1,0xff000000);
        stats.setText("DRAG TO EXPLORE    ·    PINCH TO LAND    ·    DOUBLE TAP TO RESET");
        stats.setGravity(Gravity.CENTER);
        FrameLayout.LayoutParams params=new FrameLayout.LayoutParams(-1,-2,Gravity.BOTTOM);
        params.bottomMargin=(int)(48*getResources().getDisplayMetrics().density);
        addContentView(stats,params);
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
                return true;
            }
        });
        view.setOnTouchListener((v,e)->{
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

    private void resize(){
        int w=view.getWidth(), h=view.getHeight();
        if(w*h==0)return;
        float ratio=(float)Math.min(1,Math.sqrt(850000.0/w/h))*requested/100f;
        view.getHolder().setFixedSize(Math.max(1,Math.round(w*ratio)),Math.max(1,Math.round(h*ratio)));
    }
    public void onSurfaceCreated(GL10 gl,EGLConfig cfg){
        if(init()!=1)throw new IllegalStateException("Aster needs OpenGL ES 3.0");
        last=start=0;
    }
    public void onSurfaceChanged(GL10 gl,int w,int h){ width=w; height=h; }
    public void onDrawFrame(GL10 gl){
        long now=System.nanoTime();
        float ms=last==0?16.67f:(now-last)/1e6f;
        last=now;
        float x,y,s;
        int r;
        synchronized(input){
            x=dx; y=dy; s=scale; r=reset;
            dx=dy=0; scale=1; reset=0;
        }
        quality=frame(width,height,x,y,s,ms,r);
        if(quality!=requested){requested=quality;view.post(this::resize);}
        if(start==0){ start=now; frames=0; }
        frames++;
        if(now-start>1000000000L){
            int metres=clearance();
            String mode=metres==0?"ORBIT":metres+" m AGL";
            final String message=String.format(Locale.US,"%s    ·    %.1f FPS    ·    %d × %d",mode,frames*1e9/(now-start),width,height);
            if(now-boot>5500000000L) stats.post(()->stats.setText(message));
            start=now; frames=0;
        }
    }
    private final long boot=System.nanoTime();
    protected void onPause(){super.onPause();view.onPause();}
    protected void onResume(){super.onResume();view.onResume();}
}
