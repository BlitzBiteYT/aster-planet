package space.aster;

import android.animation.ValueAnimator;
import android.graphics.*;
import android.view.View;

/** A single bearing sweep that decelerates onto the measured signal. */
final class Radar extends View {
    private final Paint pen=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final int color;
    private final boolean found,searching;
    private final float angle,range,d;
    private final SweepGradient beam;
    private ValueAnimator sweep;
    private float phase=1;

    Radar(Main h,int accent,Field.Pin signal,float[] camera,int metres,boolean waiting){
        super(h);
        color=accent;found=signal!=null;searching=waiting;
        d=getResources().getDisplayMetrics().density;
        angle=found?Field.bearing(camera[0],camera[1],signal.x,signal.z)
            -(float)Math.toDegrees(camera[2]):0;
        range=found?Math.min(1,(float)Field.distance(camera[0],camera[1],signal.x,signal.z)/metres):0;
        beam=new SweepGradient(0,0,new int[]{0,0,color&0xffffff,0x772be6ca,0},
            new float[]{0,.45f,.76f,.999f,1});
        setContentDescription(found?"Bearing to "+signal.label:waiting?"Scanning":"Signal radar");
        if(TabletMotion.enabled(h) && (found||searching)){
            sweep=ValueAnimator.ofFloat(0,1);sweep.setInterpolator(null);
            sweep.setDuration(found?780:950);
            sweep.addUpdateListener(a->{phase=(float)a.getAnimatedValue();invalidate();});
            sweep.start();
        }
    }
    @Override protected void onDetachedFromWindow(){
        if(sweep!=null)sweep.cancel();
        super.onDetachedFromWindow();
    }
    @Override protected void onDraw(Canvas c){
        float r=Math.min(getWidth(),getHeight())*.415f;
        c.save();c.translate(getWidth()*.5f,getHeight()*.5f);
        pen.setColor(0xff0b303b);c.drawCircle(0,0,r,pen);
        pen.setStyle(Paint.Style.STROKE);pen.setStrokeWidth(d);pen.setColor(0x6098d4cc);
        for(int i=1;i<=3;i++)c.drawCircle(0,0,i*r/3,pen);
        for(int i=0;i<32;i++){
            c.drawLine(0,i%8==0?0:-r,0,-r-d*(i%4==0?4:1),pen);c.rotate(11.25f);
        }
        pen.setStyle(Paint.Style.FILL);
        float arrival=found?Math.min(1,phase/.58f):phase;
        float sweepAngle=angle-90-270*(1-arrival)*(1-arrival);
        c.save();c.rotate(sweepAngle);
        pen.setShader(beam);pen.setAlpha(found && phase>=.58f?(int)(255*(1-phase)/.42f):255);
        c.drawCircle(0,0,r,pen);pen.setShader(null);
        pen.setColor(color);pen.setAlpha(found && arrival==1?95:220);pen.setStrokeWidth(1.4f*d);
        c.drawLine(0,0,r,0,pen);c.restore();
        pen.setColor(color);c.drawCircle(0,0,3*d,pen);
        if(found && phase>=.52f){
            float k=TabletMotion.ease((phase-.52f)/.48f);
            c.rotate(angle);c.translate(0,-range*r);
            pen.setColor(0x42ffd788);c.drawCircle(0,0,8*d,pen);
            pen.setColor(0xffffd788);c.drawCircle(0,0,(4+2*(1-k))*d,pen);
            if(k<1){
                pen.setStyle(Paint.Style.STROKE);pen.setAlpha((int)(220*(1-k)));
                c.drawCircle(0,0,(6+11*k)*d,pen);pen.setStyle(Paint.Style.FILL);
            }
        }
        c.restore();
    }
}
