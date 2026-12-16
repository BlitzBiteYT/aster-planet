package space.aster;

import android.animation.ValueAnimator;
import android.content.res.ColorStateList;
import android.graphics.*;
import android.graphics.drawable.*;
import android.view.View;
import android.widget.LinearLayout;

/** One-shot feedback only. No animation clock runs while a page is idle. */
final class TabletMotion {
    static float ease(float v){
        float x=Math.max(0,Math.min(1,v));return x*x*(3-2*x);
    }
    static boolean enabled(Main h){
        return !h.lowPower() && !h.reducedMotion();
    }
    static void feedback(View v,float radius){
        GradientDrawable mask=new GradientDrawable();
        mask.setColor(Color.WHITE);mask.setCornerRadius(radius);
        v.setForeground(new RippleDrawable(ColorStateList.valueOf(0x36ddfff6),null,mask));
    }
    static final class Dock extends LinearLayout {
        private final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
        private final float d;
        private float position=-1,stretch;
        private int tint;
        private ValueAnimator slide;
        Dock(Main h){super(h);d=getResources().getDisplayMetrics().density;setWillNotDraw(false);}
        void select(int index,int color,boolean animate){
            tint=color;
            if(slide!=null)slide.cancel();
            if(!animate || position<0 || position==index){
                position=index;stretch=0;invalidate();return;
            }
            float start=position;
            slide=ValueAnimator.ofFloat(0,1);slide.setDuration(230);
            slide.addUpdateListener(a->{
                float t=(float)a.getAnimatedValue();
                position=start+(index-start)*t;stretch=4*t*(1-t);invalidate();
            });
            slide.start();
        }
        @Override protected void onDraw(Canvas c){
            if(position<0)return;
            float cell=getWidth()/5f;
            float x=cell*(getLayoutDirection()==LAYOUT_DIRECTION_RTL?4.5f-position:position+.5f);
            float h=getHeight(),line=cell*(.19f+.16f*stretch);
            paint.setColor((tint&0xffffff)|0x18000000);
            c.drawRoundRect(x-cell*.48f,0,x+cell*.48f,h,12*d,12*d,paint);
            paint.setColor(tint);c.drawRoundRect(x-line,h-3*d,x+line,h,2*d,2*d,paint);
        }
        @Override protected void onDetachedFromWindow(){
            if(slide!=null)slide.cancel();
            super.onDetachedFromWindow();
        }
    }
}
