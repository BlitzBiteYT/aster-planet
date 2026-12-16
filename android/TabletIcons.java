package space.aster;
import android.graphics.*;
import android.graphics.drawable.Drawable;

/** Vector dock glyphs, defined in a 24-unit square. */
final class TabletIcons extends Drawable {
    private static final float[][] PATHS={
        {3,10,12,2,21,10,21,21,15,21,15,14,9,14,9,21,3,21,3,10},
        {2,6,9,3,15,6,22,3,22,18,15,21,9,18,2,21,2,6,-1,9,3,9,18,-1,15,6,15,21},
        {3,8,3,3,8,3,-1,16,3,21,3,21,8,-1,3,16,3,21,8,21,-1,16,21,21,21,21,16,-1,1,12,23,12},
        {3,20,14,3,-1,21,20,10,3,-1,1,20,23,20,-1,8,20,12,13,16,20},
        {4,3,20,3,20,21,4,21,4,3,-1,8,3,8,21,-1,11,8,16,8,-1,11,12,14,12},
        {12,1,22,12,12,23,2,12,12,1,-1,8,15,12,7,16,15,12,13,8,15},
        {2,10,7,6,7,14,2,10,-1,22,14,17,10,17,18,22,14,-1,7,10,14,10,18,7,18,4,-1,17,14,10,14,6,17,6,20},
        {5,3,19,3,19,21,12,16,5,21,5,3},
        {1,12,5,12,-1,19,12,23,12,-1,12,1,12,5,-1,12,19,12,23}
    };
    private final Paint pen=new Paint(3);
    private final Path trace=new Path();
    TabletIcons(int k,int side,int color){
        setBounds(0,0,side,side);
        pen.setStyle(Paint.Style.STROKE);pen.setColor(color);pen.setStrokeWidth(1.75f);
        pen.setStrokeJoin(Paint.Join.ROUND);pen.setStrokeCap(Paint.Cap.ROUND);
        boolean start=true;
        float[] path=PATHS[k];
        for(int i=0;i<path.length;){
            float x=path[i++];if(x<0){start=true;continue;}
            float y=path[i++];
            if(start)trace.moveTo(x,y);else trace.lineTo(x,y);
            start=false;
        }
        if(k==8){
            trace.addCircle(12,12,7,Path.Direction.CW);
            trace.addCircle(12,12,2,Path.Direction.CW);
        }
        if(k==2)trace.addCircle(12,12,4,Path.Direction.CW);
    }
    public void draw(Canvas c){
        c.save();c.translate(getBounds().left,getBounds().top);
        c.scale(getBounds().width()/24f,getBounds().height()/24f);
        c.drawPath(trace,pen);c.restore();
    }
    public void setAlpha(int a){pen.setAlpha(a);}
    public void setColorFilter(ColorFilter filter){pen.setColorFilter(filter);}
    public int getOpacity(){return PixelFormat.TRANSLUCENT;}
}
