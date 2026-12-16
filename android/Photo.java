package space.aster;

import android.graphics.Bitmap;
import android.opengl.GLES30;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.IntBuffer;

/** Read only on a shutter press. GL pixels are bottom up, in RGBA order. */
final class Photo {
    static Bitmap read(int w,int h,int ratio){
        int ox=0,oy=0;
        if(ratio>0){
            float aspect=Studio.ASPECT[ratio];
            int cw=Math.max(1,Math.min(w,(int)(h*aspect)));
            int ch=Math.max(1,Math.min(h,(int)(w/aspect)));
            ox=(w-cw)/2;oy=(h-ch)/2;w=cw;h=ch;
        }
        if(w<=0 || h<=0 || (long)w*h>10000000)throw new IllegalArgumentException();
        ByteBuffer data=ByteBuffer.allocateDirect(w*h*4).order(ByteOrder.nativeOrder());
        GLES30.glReadPixels(ox,oy,w,h,GLES30.GL_RGBA,GLES30.GL_UNSIGNED_BYTE,data);
        if(GLES30.glGetError()!=GLES30.GL_NO_ERROR)throw new IllegalStateException();
        IntBuffer pixels=data.asIntBuffer();
        Bitmap image=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
        int[] row=new int[w];
        for(int y=0;y<h;y++){
            pixels.get(row);
            for(int x=0;x<w;x++){
                int p=row[x];
                row[x]=0xff000000 | (p&255)<<16 | (p&0xff00) | ((p>>16)&255);
            }
            image.setPixels(row,0,w,0,h-1-y,w,1);
        }
        return image;
    }
}
