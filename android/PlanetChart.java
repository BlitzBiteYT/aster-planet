package space.aster;

import android.animation.ValueAnimator;
import android.graphics.*;
import android.view.*;
import java.util.*;

/** The terrain raster, markers and finger coordinates share the same projection.
 * Rebuild the small globe only on rotation, never in the gameplay frame loop. */
final class PlanetChart extends View {
    interface Listener {void select(Field.Pin pin);}
    private final Main host;
    private final Journal.Visit visit;
    private final Listener listener;
    private final Bitmap region,globe;
    private Bitmap inset;
    private final Paint p=new Paint(3);
    private final RectF rect=new RectF();
    private final int[] map,pixels;
    private final int size;
    private final float d;
    private final boolean wallpaper,local;
    private float x,z,zoom=1,radius,startX,startY,lastX,lastY;
    private final ScaleGestureDetector pinch;
    private boolean drag,dirty=true;
    private ValueAnimator travel,route;
    private float traced=1;
    private final DashPathEffect dash;
    private int minute;
    private Field.Pin selected;
    private final List<Field.Pin> marks;
    PlanetChart(Main h,Journal.Visit v,Bitmap world,Bitmap region,boolean local,
                boolean wallpaper,List<Field.Pin> marks,Field.Pin selected,Listener listener){
        super(h);host=h;visit=v;this.local=local;this.wallpaper=wallpaper;this.region=region;
        this.listener=listener;this.marks=marks;this.selected=selected;minute=h.currentMinute();
        d=h.getResources().getDisplayMetrics().density;
        dash=new DashPathEffect(new float[]{7*d,4*d},0);
        x=v.camera[0];z=v.camera[1];
        if(local){x=clamp(x,.12288f);z=clamp(z,.06144f);zoom=4;
            if(selected!=null){
                double range=Field.distance(x,z,selected.x,selected.z);
                zoom=(float)Math.max(4,Math.min(54,4000/Math.max(1,range)));
            }}
        size=local?0:h.lowPower()?104:208;
        if(local){pixels=map=null;globe=null;}
        else{
            pixels=new int[size*size];map=new int[256*128];
            globe=Bitmap.createBitmap(size,size,Bitmap.Config.ARGB_8888);
            world.getPixels(map,0,256,0,0,256,128);
        }
        setContentDescription(local?"Landing map. Drag to move or tap to mark a destination.":"Planet globe. Drag to rotate or pinch to zoom.");
        pinch=new ScaleGestureDetector(h,new ScaleGestureDetector.SimpleOnScaleGestureListener(){
            public boolean onScale(ScaleGestureDetector g){
                pinchAt(g.getFocusX(),g.getFocusY(),g.getScaleFactor());
                drag=true;return true;
            }
        });
        if(!wallpaper){
            setClickable(true);
            if(selected!=null)trace();
        }
    }
    private static float clamp(float n,float limit){return Math.max(-limit,Math.min(n,limit));}
    void detail(Bitmap tile){inset=tile;invalidate();}
    private float bounded(float value){return Math.max(1,Math.min(local?64:5,value));}
    private void move(float lon,float lat,float scale){
        if(!local && (lon!=x || lat!=z))dirty=true;
        x=local?clamp(lon,.12288f):(float)Field.wrap(lon);
        z=clamp(lat,local?.06144f:1.57079f);
        radius*=scale/zoom;zoom=scale;invalidate();
    }
    void pinchAt(float a,float b,float amount){
        float next=bounded(zoom*amount);
        if(radius<=0 || next==zoom)return;
        float u=(a-getWidth()/2f)/radius,v=(b-getHeight()/2f)/radius;
        float ratio=zoom/next;
        if(local){
            move(x+.12288f*u*(1-ratio),z-.12288f*v*(1-ratio),next);
        }else{
            float[] center=Field.anchor(u,v,ratio,x,z);
            move(center[0],center[1],next);
        }
    }
    private void glide(float lon,float lat,float scale,int ms){
        if(travel!=null)travel.cancel();
        if(!TabletMotion.enabled(host)){move(lon,lat,scale);return;}
        float fromX=x,fromZ=z,fromZoom=zoom;
        float dx=local?lon-x:(float)Field.wrap(lon-x);
        travel=ValueAnimator.ofFloat(0,1);travel.setDuration(ms);
        travel.setInterpolator(new android.view.animation.DecelerateInterpolator(1.5f));
        travel.addUpdateListener(a->{
            float t=(float)a.getAnimatedValue();
            move(fromX+t*dx,fromZ+t*(lat-fromZ),fromZoom+t*(scale-fromZoom));
        });
        travel.start();
    }
    void scale(float amount){glide(x,z,bounded(zoom*amount),190);}
    void center(){glide(visit.camera[0],visit.camera[1],local?4:1,345);}
    private void trace(){
        if(route!=null)route.cancel();
        if(!TabletMotion.enabled(host)){traced=1;return;}
        traced=0;
        route=ValueAnimator.ofFloat(0,1);route.setDuration(620);route.setInterpolator(null);
        route.addUpdateListener(a->{traced=(float)a.getAnimatedValue();invalidate();});
        route.start();
    }
    @Override protected void onDetachedFromWindow(){
        if(travel!=null)travel.cancel();
        if(route!=null)route.cancel();
        super.onDetachedFromWindow();
    }
    void time(int m){
        if(wallpaper && minute/10!=m/10){
            minute=m;dirty=true;invalidate();
        }
    }
    private void sphere(){
        double cz=Math.cos(z),sz=Math.sin(z),sun=(minute-720)*Math.PI/720;
        double sx=Math.sin(sun)*.9,sy=-.32,szLight=Math.cos(sun)*.9;
        double t=minute/1440.;
        for(int j=0;j<size;j++)for(int i=0;i<size;i++){
            double u=(i+.5)*2/size-1,v=(j+.5)*2/size-1,w=1-u*u-v*v;
            if(w<0)continue;
            w=Math.sqrt(w);
            double lon=x+(wallpaper?t*.35:0)+Math.atan2(u,w*cz+v*sz),lat=Math.asin(Math.max(-1,Math.min(1,w*sz-v*cz)));
            int a=((int)Math.floor(128+lon*128/Math.PI))&255;
            int b=Math.min(127,(int)(64-lat*128/Math.PI));
            int c=map[a+256*b];
            double light=wallpaper?.31+.87*Math.max(0,.32+sx*u+sy*v+szLight*w):.67+.42*w-.17*u-.14*v;
            double rim=(1-w)*(1-w)*(1-w);
            double cloud=0;
            if(wallpaper){
                double wind=lon*6+t*30;
                cloud=Math.max(0,Math.sin(wind+3*Math.sin(lat*7))+Math.sin(lat*23+wind*.31)+
                        Math.sin(3*wind+lat*16)*.32-1.14)*.45;
            }
            pixels[i+j*size]=Color.rgb(channel(Color.red(c),cloud,light,rim*75),
                    channel(Color.green(c),cloud,light,rim*178),channel(Color.blue(c),cloud,light,rim*238));
        }
        globe.setPixels(pixels,0,size,0,0,size,size);dirty=false;
    }
    private static int channel(int base,double cloud,double light,double rim){
        return Math.min(255,(int)((base+(255-base)*cloud)*light+rim));
    }
    private float[] point(float lon,float lat){
        float[] uv=local?new float[]{(lon-x)/.12288f,(z-lat)/.12288f}:Field.project(lon,lat,x,z);
        return uv==null?null:new float[]{getWidth()*.5f+uv[0]*radius,getHeight()*.5f+uv[1]*radius};
    }
    protected void onDraw(Canvas c){
        int w=getWidth(),h=getHeight();
        if(w<=0 || h<=0)return;
        c.drawColor(0xff0c2834);
        float cx=w*.5f,cy=h*.5f;
        radius=local?Math.min(cx,2*cy)*zoom:Math.min(cx,cy)*.92f*zoom;
        if(local){
            p.setColor(Color.WHITE);
            rect.set(cx-radius*(1+x/.12288f),cy-radius*(.5f-z/.12288f),
                cx+radius*(1-x/.12288f),cy+radius*(.5f+z/.12288f));
            c.drawBitmap(region,null,rect,p);
            if(inset!=null && zoom>6){
                float[] at=point(visit.camera[0],visit.camera[1]);
                float extent=radius/16;
                rect.set(at[0]-extent,at[1]-extent/2,at[0]+extent,at[1]+extent/2);
                p.setAlpha((int)(255*Math.min(1,(zoom-6)/6)));
                c.drawBitmap(inset,null,rect,p);
            }
            p.setColor(0x32edffff);p.setStrokeWidth(d);
            for(int i=1;i<8;i++)c.drawLine(i*w/8f,0,i*w/8f,h,p);
            for(int i=1;i<4;i++)c.drawLine(0,i*h/4f,w,i*h/4f,p);
            float metresPerPixel=12288/radius;
            int scale=1;
            while(scale<100000 && scale*10<=65*d*metresPerPixel)scale*=10;
            if(scale*5<=65*d*metresPerPixel)scale*=5;
            else if(scale*2<=65*d*metresPerPixel)scale*=2;
            float bar=scale/metresPerPixel;
            p.setColor(0xd5091e27);
            c.drawRoundRect(6*d,h-34*d,Math.max(66*d,26*d+bar),h-6*d,5*d,5*d,p);
            p.setColor(Color.WHITE);p.setTextSize(11*d);p.setStrokeWidth(d*2);
            c.drawText(scale>=1000?scale/1000+" km":scale+" m",14*d,h-19*d,p);
            c.drawLine(14*d,h-12*d,14*d+bar,h-12*d,p);
        }else{
            if(dirty)sphere();
            for(int i=0;i<95;i++){
                p.setColor(i%4==0?0xc0ffefcd:0x5acde8ff);
                c.drawCircle(((i*829)%251)/251f*w,((i*239)%233)/233f*h,d*(.45f+i%3*.21f),p);
            }
            if(wallpaper){cx=w*.78f;cy=h*.56f;radius=Math.min(w*.39f,h*.67f);}
            p.setColor(0x2a71d6ee);c.drawCircle(cx,cy,radius+3*d,p);
            rect.set(cx-radius,cy-radius,cx+radius,cy+radius);p.setColor(Color.WHITE);
            c.drawBitmap(globe,null,rect,p);
            if(wallpaper)return;
        }
        float[] here=point(visit.camera[0],visit.camera[1]);
        for(Field.Pin mark:marks){
            float[] a=point(mark.x,mark.z);
            if(a!=null)pin(c,a,0xffffc470,4);
        }
        if(visit.founded){
            float[] hall=point(visit.hallX,visit.hallZ);
            if(hall!=null)pin(c,hall,0xff83f2d5,7);
        }
        if(selected!=null){
            float[] b=point(selected.x,selected.z);
            if(b!=null){
                if(here!=null){
                    p.setColor(0xffffd37f);p.setStrokeWidth(2*d);
                    float length=TabletMotion.ease(traced/.6f);
                    float px=here[0]+(b[0]-here[0])*length;
                    float py=here[1]+(b[1]-here[1])*length;
                    p.setPathEffect(dash);
                    c.drawLine(here[0],here[1],px,py,p);p.setPathEffect(null);
                    if(length<1)c.drawCircle(px,py,3*d,p);
                }
                float settle=TabletMotion.ease((traced-.48f)/.52f);
                pin(c,b,0xffffc36b,8);
                if(settle<1){
                    p.setStyle(Paint.Style.STROKE);p.setStrokeWidth(1.75f*d);
                    p.setAlpha((int)(220*(1-settle)));
                    c.drawCircle(b[0],b[1],d*(12+14*settle),p);p.setStyle(Paint.Style.FILL);
                }
            }
        }
        if(here!=null){
            c.save();c.translate(here[0],here[1]);c.rotate((float)Math.toDegrees(visit.camera[2]));
            p.setColor(TabletFrame.INK);c.drawCircle(0,0,10*d,p);p.setColor(0xff9cfce0);p.setStrokeWidth(d*2);
            c.drawLine(-5*d,4*d,0,-6*d,p);c.drawLine(5*d,4*d,0,-6*d,p);c.restore();
        }
    }
    private void pin(Canvas c,float[] a,int col,int r){
        p.setColor(TabletFrame.INK);c.drawCircle(a[0],a[1],d*(r+2),p);
        p.setColor(col);c.drawCircle(a[0],a[1],d*r,p);
    }
    public boolean onTouchEvent(MotionEvent e){
        if(wallpaper)return false;
        pinch.onTouchEvent(e);
        float a=e.getX(),b=e.getY();
        switch(e.getActionMasked()){
            case MotionEvent.ACTION_DOWN:
                getParent().requestDisallowInterceptTouchEvent(true);
                if(travel!=null)travel.cancel();
                drag=false;startX=lastX=a;startY=lastY=b;break;
            case MotionEvent.ACTION_POINTER_DOWN:drag=true;break;
            case MotionEvent.ACTION_POINTER_UP:
                // Follow the remaining finger instead of the one that just left.
                int remaining=e.getActionIndex()==0?1:0;
                lastX=e.getX(remaining);lastY=e.getY(remaining);break;
            case MotionEvent.ACTION_MOVE:
                if(Math.hypot(a-startX,b-startY)>6*d)drag=true;
                if(drag && e.getPointerCount()==1 && !pinch.isInProgress()){
                    float k=(local?.12288f:1f)/Math.max(1,radius);
                    move(x-k*(a-lastX),z+k*(b-lastY),zoom);
                }
                lastX=a;lastY=b;break;
            case MotionEvent.ACTION_UP:
                if(!drag)performClick();
                getParent().requestDisallowInterceptTouchEvent(false);break;
            case MotionEvent.ACTION_CANCEL:getParent().requestDisallowInterceptTouchEvent(false);break;
        }
        return true;
    }
    public boolean performClick(){
        super.performClick();if(radius<=0||listener==null)return false;
        float u=(startX-getWidth()*.5f)/radius,v=(startY-getHeight()*.5f)/radius;
        float[] pt=local?new float[]{x+u*.12288f,z-v*.12288f}:Field.unproject(u,v,x,z);
        if(pt==null || local && (Math.abs(pt[0])>.12288f||Math.abs(pt[1])>.06144f))return false;
        selected=new Field.Pin(visit.recipe.id(),pt[0],pt[1],"Waypoint");
        double best=14*d;
        for(Field.Pin item:marks){
            float[] a=point(item.x,item.z);if(a==null)continue;
            double delta=Math.hypot(a[0]-startX,a[1]-startY);
            if(delta<best){best=delta;selected=item;}
        }
        listener.select(selected);trace();invalidate();return true;
    }
}
