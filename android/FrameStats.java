package space.aster;

import java.util.Arrays;
import java.util.Locale;

/** Rolling frame intervals include missed display deadlines, unlike GPU timings. */
final class FrameStats {
    private final float[] samples=new float[240], sorted=new float[240];
    private int next, count;
    void clear(){next=count=0;}
    void add(float ms){
        samples[next]=ms;
        next=(next+1)%samples.length;
        count=Math.min(count+1,samples.length);
    }
    String summary(){
        if(count==0)return "";
        System.arraycopy(samples,0,sorted,0,count);
        Arrays.sort(sorted,0,count);
        return String.format(Locale.US,"p95 %.1f · p99 %.1f ms",sorted[(count*95-1)/100],sorted[(count*99-1)/100]);
    }
}
