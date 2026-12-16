package space.aster;

import android.animation.ValueAnimator;
import android.graphics.*;
import android.view.*;
import android.widget.FrameLayout;

/** Foreground inspection model. Draw at window resolution so render scaling never
 * changes hit boxes. World-space hands and the distant prop live in crew.rs. */
final class TabletFrame extends FrameLayout {
    static final int INK=0xff091e27, PAPER=0xfff5f4e6, EDGE=0xff263d44;
    static final int[] ACCENTS={0xff87f2cf,0xffffc477,0xffd8b4ff};
    private final Runnable stow;
    private final float[] projection=new float[9];
    private final Matrix face=new Matrix();
    private final float[] edge=new float[4];
    private final int slop;
    private final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path shape=new Path();
    private final RectF screen=new RectF(),shell=new RectF();
    private final float d;
    private LinearGradient metal;
    private int accent=ACCENTS[0],weather,minute;
    private boolean cheap,back,turning,night;
    private boolean still,pressHeader,dragging;
    private float downX,downY,pull,turn;
    private float lift;
    private ValueAnimator motion;
    TabletFrame(Main activity,boolean reduced,Runnable stow){
        super(activity);this.stow=stow;
        slop=ViewConfiguration.get(activity).getScaledTouchSlop();d=getResources().getDisplayMetrics().density;
        still=reduced;setWillNotDraw(false);setClipChildren(false);
    }
    void light(int hue,int sky,int time,boolean saving){
        boolean dark=time<360||time>1080;
        if(accent!=hue||weather!=sky||cheap!=saving||night!=dark||time/15!=minute/15){
            accent=hue;weather=sky;night=dark;minute=time;cheap=saving;invalidate();
        }
    }
    protected void onMeasure(int w,int h){
        int a=MeasureSpec.getSize(w),b=MeasureSpec.getSize(h);
        int spaceX=(int)Math.max(Math.min(a*.088f,64*d),(a-728*d)*.5f);
        int spaceY=(int)Math.max(Math.min(b*.091f,46*d),(b-672*d)*.5f);
        setPadding(spaceX,spaceY,spaceX,spaceY);super.onMeasure(w,h);
    }
    protected void onSizeChanged(int w,int h,int oldW,int oldH){
        screen.set(getPaddingLeft(),getPaddingTop(),w-getPaddingRight(),h-getPaddingBottom());
        shell.set(screen);
        shell.inset(-Math.min(26*d,screen.left*.64f),-Math.min(20*d,screen.top*.72f));
        metal=new LinearGradient(0,shell.top,w,shell.bottom,new int[]{0xfff6ebcf,0xffc9c3b3,0xff9a958a},null,Shader.TileMode.CLAMP);
        setPivotY(h*.85f);setPivotX(w*.5f);
    }
    private void cancel(){
        if(motion==null)return;
        // Cancelling during pause must not run an obsolete dismiss callback.
        motion.removeAllListeners();motion.removeAllUpdateListeners();
        motion.cancel();motion=null;
    }
    void reduce(boolean value){still=value;}
    private void play(float from,float to,int ms,ValueAnimator.AnimatorUpdateListener step,Runnable done){
        cancel();
        motion=ValueAnimator.ofFloat(from,to);
        motion.setInterpolator(null);
        motion.setDuration(Math.max(1,ms));
        motion.addUpdateListener(step);
        motion.addListener(new android.animation.AnimatorListenerAdapter(){
            @Override public void onAnimationEnd(android.animation.Animator a){
                motion=null;
                if(done!=null)done.run();
            }
        });
        motion.start();
    }
    void lift(boolean up,Runnable done){
        cancel();
        float end=up?1:0;
        if(still || lift==end){lift=end;invalidate();if(done!=null)done.run();return;}
        int ms=cheap?(up?220:155):(up?620:420);
        play(lift,end,Math.round(ms*Math.abs(end-lift)),a->{
            lift=(float)a.getAnimatedValue();invalidate();
        },done);
    }
    void stop(){cancel();}
    private void side(boolean reverse){
        if(reverse==back)return;
        back=reverse;getChildAt(0).setVisibility(back?INVISIBLE:VISIBLE);
        setContentDescription(back?"Back of Atlas. Tap to return to screen.":null);
        setClickable(back);
    }
    void flip(){
        if(turning || lift<1 || dragging)return;
        float end=back?0:1;
        if(still){turn=end;side(!back);invalidate();return;}
        turning=true;
        play(turn,end,cheap?245:490,a->{
            turn=TabletMotion.ease((float)a.getAnimatedValue());
            side(turn>=.5f);invalidate();
        },()->turning=false);
    }
    boolean reversed(){return back;}
    // The clock and empty space in the header have no touch target.
    // Watch the whole stream so a swipe can begin there or on a button.
    @Override public boolean dispatchTouchEvent(MotionEvent e){
        int action=e.getActionMasked();
        if(action==MotionEvent.ACTION_DOWN){
            downX=e.getX();downY=e.getY();
            pressHeader=!turning && !back && lift==1 && downY<screen.top+46*d;
        }
        if(e.getPointerCount()>1)pressHeader=false;
        if(pressHeader && !dragging && action==MotionEvent.ACTION_MOVE && e.getY()-downY>slop
                && e.getY()-downY>Math.abs(e.getX()-downX)){
            cancel();dragging=true;
        }
        if(dragging && !still){
            pull=Math.min(.45f,Math.max(0,e.getY()-downY)/Math.max(1,getHeight())*.85f);
            invalidate();
        }
        return super.dispatchTouchEvent(e);
    }
    @Override public boolean onInterceptTouchEvent(MotionEvent e){
        return turning || lift<1 || back || dragging;
    }
    public boolean onTouchEvent(MotionEvent e){
        if(turning || lift<1)return true;
        int action=e.getActionMasked();
        if(back){
            if(action==MotionEvent.ACTION_UP)performClick();
        }else if(dragging){
            float delta=Math.max(0,e.getY()-downY);
            if(action==MotionEvent.ACTION_UP || action==MotionEvent.ACTION_CANCEL){
                dragging=pressHeader=false;
                if(action==MotionEvent.ACTION_UP && delta>Math.min(84*d,getHeight()*.20f))stow.run();
                else if(pull>0)play(0,1,180,new ValueAnimator.AnimatorUpdateListener(){
                    final float start=pull;
                    public void onAnimationUpdate(ValueAnimator a){
                        pull=start*(1-TabletMotion.ease((float)a.getAnimatedValue()));invalidate();
                    }
                },null);
            }
        }
        return true;
    }
    public boolean performClick(){super.performClick();if(back)flip();return true;}
    private void round(Canvas c,float l,float t,float r,float b,float rim,int color){
        p.setColor(color);c.drawRoundRect(l,t,r,b,rim,rim,p);
    }
    private void poly(Canvas c,int color,float... pts){
        shape.rewind();shape.moveTo(pts[0],pts[1]);
        for(int i=2;i<pts.length;i+=2)shape.lineTo(pts[i],pts[i+1]);
        shape.close();p.setColor(color);c.drawPath(shape,p);
    }
    private void dot(Canvas c,float x,float y,float r,int color){p.setColor(color);c.drawCircle(x,y,r,p);}
    private void line(Canvas c,float x,float y,float a,float b,float stroke,int color){
        p.setColor(color);p.setStrokeWidth(stroke);c.drawLine(x,y,a,b,p);
    }
    private void shell(Canvas c){
        float l=shell.left,r=shell.right,t=shell.top,b=shell.bottom,x=shell.centerX(),y=shell.centerY();
        float rim=23*d;
        round(c,l-2*d,t-d,r+2*d,b+6*d,rim,0xff162930);
        round(c,l,t-2*d,r,b,rim,0xfff8f4da);
        p.setShader(metal);round(c,l,t,r,b,rim,PAPER);p.setShader(null);
        round(c,r-shell.width()*.32f,t-5*d,r-shell.width()*.20f,t,2*d,0xffeb9a33);
        for(int i=0;i<4;i++){
            c.save();c.translate(i%2==0?l:r,i<2?t:b);c.scale(i%2==0?d:-d,i<2?d:-d);
            round(c,-1,-1,40,38,16,0xff354c51);
            poly(c,0xff354c51,12,-1,53,-1,43,12,12,13);
            dot(c,12,9,4,0xff142329);dot(c,12,9,2.9f,0xff9a9b8f);
            line(c,10,7,14,11,1.6f,0xff37454a);
            c.restore();
        }
        for(int i=0;i<5;i++)line(c,l+shell.width()*.68f+i*4*d,b-7*d,l+shell.width()*.68f+i*4*d,b-4*d,d,0xff776c5f);
        if(back){
            round(c,l+24*d,t+24*d,r-24*d,b-24*d,16*d,0xff817f71);
            round(c,l+26*d,t+26*d,r-26*d,b-26*d,15*d,0xffcec8b7);
            poly(c,accent,l+26*d,y+8*d,r-26*d,t+30*d,r-26*d,t+64*d,l+26*d,y+42*d);
            round(c,l+33*d,t+34*d,l+107*d,t+79*d,10*d,EDGE);
            dot(c,l+57*d,t+56*d,17*d,INK);dot(c,l+57*d,t+56*d,12*d,0xff205169);
            dot(c,l+57*d,t+56*d,9*d,INK);dot(c,l+52*d,t+51*d,3*d,0xff95e4ef);
            dot(c,l+88*d,t+56*d,4*d,0xffffcd6b);
            round(c,x-26*d,t+21*d,x+26*d,b-21*d,6*d,0xff49352f);
            for(int s:new int[]{1,-1})line(c,x+21*s*d,t+27*d,x+21*s*d,b-27*d,2*d,0xffb38659);
            for(float a:new float[]{t+23*d,b-40*d})round(c,x-32*d,a,x+32*d,a+17*d,4*d,EDGE);
            c.save();c.rotate(45,x,y);
            round(c,x-22*d,y-22*d,x+22*d,y+22*d,6*d,0xffd2a35e);
            round(c,x-18*d,y-18*d,x+18*d,y+18*d,5*d,EDGE);
            round(c,x-8*d,y-8*d,x+8*d,y+8*d,1*d,accent);
            c.restore();
            p.setColor(INK);p.setTextSize(11*d);p.setTextAlign(Paint.Align.CENTER);
            p.setTextSize(11*d);p.setFakeBoldText(true);
            c.drawText("A T L A S",l+69*d,b-64*d,p);p.setFakeBoldText(false);
            p.setTextSize(9*d);c.drawText("F T    /    0 1",l+69*d,b-49*d,p);
            c.drawText("TAP TO RETURN",r-74*d,b-48*d,p);
            return;
        }
        round(c,screen.left-6*d,screen.top-6*d,screen.right+6*d,screen.bottom+6*d,19*d,0xff05141c);
        round(c,x-18*d,t+2*d,x+18*d,t+9*d,5*d,EDGE);
        dot(c,x-10*d,t+5.5f*d,2*d,accent);
        p.setColor(0xff304244);p.setTextSize(8*d);p.setTextAlign(Paint.Align.CENTER);
        c.drawText("A  S  T  E  R",x,b-2*d,p);
    }
    private void glove(Canvas c,boolean right){
        float release=(float)Math.sin(Math.PI*turn);
        float grasp=1-TabletMotion.ease((lift-(right?.38f:.51f))/.38f);
        float loose=cheap?0:grasp+(right?1.42f:0)*release;
        // One glove follows the hinge while the other releases and regrips.
        float inward=right?0:shell.width()*.5f*(1-Math.abs((float)Math.cos(Math.PI*turn)));
        c.save();c.translate((right?getWidth():inward)+(right?1:-1)*screen.left*loose*.65f,
                             getHeight()+loose*getHeight()*.29f);
        c.rotate((right?1:-1)*loose*12+release*16);
        float w=screen.left;
        c.scale((right?-1:1)*w/60,Math.min(getHeight()*.46f/180,w/55));
        poly(c,0xff948c7d,-4,-15,63,-16,105,170,-54,170);
        poly(c,0xff212f36,-4,8,-4,-139,12,-150,34,-135,50,-91,42,-48,68,10);
        poly(c,0xff55676b,-2,-130,13,-144,26,-123,16,-75,-2,-95);
        poly(c,0xff10212a,0,-111,24,-153,40,-184,53,-190,59,-183,56,-158,45,-131,42,-95,22,-73);
        poly(c,0xff42575d,10,-111,28,-148,47,-139,39,-97,22,-83);
        poly(c,night?0xff9ecbc3:0xffc1b9a3,28,-154,42,-182,52,-187,56,-181,53,-157,47,-145);
        poly(c,night?accent:0xffeee4c9,28,-154,42,-182,52,-187,43,-166,38,-150);
        line(c,26,-151,47,-142,3,0xff6b898a);
        poly(c,0xff948c7d,0,-62,42,-81,73,8,0,8);
        poly(c,0xffe5dac4,0,-52,44,-71,54,-45,0,-23);
        poly(c,accent,0,-76,42,-96,46,-82,0,-62);
        c.restore();
    }
    // Rotate the two faces about a common hinge and project the exposed
    // rail separately. The case keeps a visible edge even at exactly 90°.
    private void project(Canvas c,float pitch,float yaw,float thickness){
        // Pinhole projection of a rigid plane, yaw then pitch. Keep a
        // nonzero determinant at the edge so touch and Canvas inverses exist.
        double rx=Math.toRadians(pitch),ry=Math.toRadians(yaw);
        float sx=(float)Math.sin(rx),cx=(float)Math.cos(rx),sy=(float)Math.sin(ry);
        float focus=2600*d;
        projection[0]=Math.max(.0001f,(float)Math.cos(ry));
        projection[3]=sx*sy;projection[4]=cx;
        projection[6]=cx*sy/focus;projection[7]=-sx/focus;projection[8]=1;
        face.setValues(projection);
        float x=shell.centerX(),y=shell.centerY();
        face.preTranslate(-x,-y);face.postTranslate(x,y);
        if(thickness>0){
            float dir=back?-1:1;
            float left=back?shell.right:shell.left;
            edge[0]=edge[2]=left;edge[1]=shell.top;edge[3]=shell.bottom;
            face.mapPoints(edge);
            float a=edge[0]-dir*thickness*.5f,b=edge[0]+dir*thickness*.5f;
            c.save();c.translate(a,edge[1]);c.scale(dir,1);
            float h=edge[3]-edge[1];
            round(c,0,0,thickness+d,h,5*d,EDGE);
            round(c,thickness*.19f,17*d,thickness*.76f,h-17*d,2*d,0xffaaa592);
            round(c,thickness*.38f,h*.18f,thickness*.86f,h*.34f,2*d,0xffeea547);
            c.restore();face.postTranslate(b-edge[0],0);
        }
        c.concat(face);
    }
    @Override protected void dispatchDraw(Canvas c){
        if(lift==0)return;
        float rise=TabletMotion.ease((lift-.19f)/.61f);
        float settle=TabletMotion.ease((lift-.78f)/.22f);
        float travel=1-rise;
        float spring=cheap?0:rise*(1-settle);
        float flip=(float)Math.sin(Math.PI*turn);
        float arc=(float)Math.sin(Math.PI*rise);
        float depth=travel+pull;
        c.drawColor(((int)(64*rise*(1-pull)))<<24);
        c.save();
        if(lift<1 || flip>.0001f || pull>0){
            c.translate(getWidth()*(.12f*travel+.055f*arc),
                getHeight()*(1.18f*depth-.025f*spring+.028f*flip));
            float scale=1-.14f*travel-.11f*flip;
            c.scale(scale,scale,shell.centerX(),shell.centerY());
            c.rotate(11*depth-2.5f*arc-.9f*spring+3*flip,shell.centerX(),shell.centerY());
            c.save();
            float yaw=180*(back?turn-1:turn);
            project(c,cheap?0:36*depth-3*spring+6*flip,yaw+9*travel,flip*d*19);
        }else c.save();
        shell(c);
        drawPanel(c);
        c.restore();
        glove(c,false);glove(c,true);c.restore();
    }
    private void drawPanel(Canvas c){
        if(back)return;
        c.save();shape.rewind();shape.addRoundRect(screen,13*d,13*d,Path.Direction.CW);c.clipPath(shape);
        super.dispatchDraw(c);
        if(!cheap&&!back){
            float x=screen.left,y=screen.top,w=screen.width(),h=screen.height();
            if(!night){
                float a=x+(minute-360)/720f*w;
                poly(c,0x0efff9e1,a,y,a+w*.15f,y,a-0.25f*w,y+h,a-.4f*w,y+h);
            }
            for(int i=0;i<36;i++){
                float dx=x+(i*193%101)/101f*w,dy=y+(i*37%107)/107f*h;
                float r=d*(1+i%4);
                if(weather==3||weather==4||weather==12){
                    dot(c,dx,dy,r,0x44234054);dot(c,dx-r*.24f,dy-r*.28f,r*.4f,0x75e1f7ff);
                }else if(weather==7||weather==8){
                    float s=i%2==0?x:x+w;
                    line(c,s,dy,s+(i%2==0?1:-1)*r*3,dy+r*4,2*d,0x77c4f9ff);
                }else if(weather==9||weather==10)dot(c,dx,y+h-(i%8)*d,r*.75f,0x8ab78651);
            }
        }
        if(turn>0 && turn<.5f && !cheap){
            float x=screen.right-2*turn*screen.width();
            float l=screen.width()*.2f;
            poly(c,0x23eafafb,x,screen.top,x+l,screen.top,x,screen.bottom,x-l,screen.bottom);
        }
        if(lift<1){
            float wake=TabletMotion.ease((lift-.52f)/.42f);
            c.drawColor(((int)(255*(1-wake)))<<24 | 0x061822);
            if(!cheap && wake>0 && wake<1){
                float x=screen.left+screen.width()*wake;
                float l=screen.width()*.16f;
                poly(c,0x21ddfffa,x,screen.top,x+l,screen.top,x,screen.bottom,x-l,screen.bottom);
                line(c,screen.left,screen.top,x,screen.top,3*d,accent);
            }
        }
        c.restore();
    }
}
