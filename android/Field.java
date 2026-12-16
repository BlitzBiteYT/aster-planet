package space.aster;

import java.util.Locale;

/** Angles are radians, clockwise from north. The pack format mirrors tablet.rs. */
final class Field {
    static final long NONE=Long.MIN_VALUE;
    static final int[] DAYS={360,900,1800,3600};
    static final String[] KINDS={"Tree","Rock","Berry bush","Iron","Crystal","Herbs","Ore",
            "Crystal cave","Ruins","Lost village","Grazers","Dry plot","Supply cache"};
    static final String[] NOTES={
            "Harvest for wood. Watch the same roots grow back after 210 seconds.",
            "Stone outcrop with iron. Regrowth takes 420 seconds.",
            "Berries supply food and herbs. The bush grows back after 75 seconds.",
            "Used in upgrades.","Used in a survey lens.","Cook three food from one herb.","Used at the spaceport.",
            "A finite deposit of crystals, ore and iron.","Salvage wood, stone, iron, crystals and rare ore.",
            "An abandoned settlement with recoverable building supplies.",
            "A grazing herd. Survey it up close once per expedition.",
            "A potential footprint. Check the actual blueprint before placing it.",
            "An emergency reserve close to the landing region."};
    static float x(long bits){return (bits<<8>>36)/1e7f;}
    static float z(long bits){return (bits<<36>>36)/1e7f;}
    static int kind(long bits){return (int)(bits>>>56);}
    static double wrap(double a){return a-2*Math.PI*Math.floor((a+Math.PI)/(2*Math.PI));}
    static double distance(double lon,double lat,double x,double z){
        double a=Math.sin((lat-z)*.5),b=Math.sin((lon-x)*.5);
        return 200000*Math.asin(Math.sqrt(Math.max(0,Math.min(1,a*a+b*b*Math.cos(z)*Math.cos(lat)))));
    }
    static int bearing(double lon,double lat,double x,double z){
        double a=Math.sin(x-lon)*Math.cos(z);
        double b=Math.cos(lat)*Math.sin(z)-Math.sin(lat)*Math.cos(z)*Math.cos(x-lon);
        return ((int)Math.round(Math.toDegrees(Math.atan2(a,b)))+360)%360;
    }
    static String range(float x,float z,float tx,float tz){
        double d=distance(x,z,tx,tz);
        return (d<1000?Math.round(d)+" m":String.format(Locale.US,"%.1f km",d/1000))+"  ·  "+bearing(x,z,tx,tz)+"°";
    }
    static String clock(int minute){return String.format(Locale.US,"%02d:%02d",minute/60,minute%60);}
    static int until(int minute,int event,int v){
        int day=DAYS[v>=Journal.CUSTOM?(v>>11)&3:0];
        return Math.round(((event-minute+1440)%1440)*day/1440f);
    }
    static String countdown(int minute,int v){
        boolean day=minute>=360 && minute<1080;
        int t=until(minute,day?1080:360,v);
        return (day?"Sunset":"Sunrise")+" in "+(t<60?"":t/60+"m ")+t%60+"s";
    }
    static final class Pin {
        final long body;
        final float x,z;
        final String label;
        Pin(long id,float x,float z,String label){body=id;this.x=x;this.z=z;this.label=label;}
        String guide(float lon,float lat,float heading){
            double d=distance(lon,lat,x,z);
            if(d<4)return label+"  ·  Arrived   ×";
            int a=(int)Math.round((bearing(lon,lat,x,z)-Math.toDegrees(heading))/45);
            return "↑↗→↘↓↙←↖".charAt(a&7)+"  "+label+"  ·  "+range(lon,lat,x,z)+"   ×";
        }
    }
    // Orthographic globe. The chart and its hit tests share a tangent basis.
    static float[] project(double lon,double lat,double cx,double cz){
        double dx=lon-cx;
        double back=Math.cos(lat)*Math.cos(dx);
        if(back*Math.cos(cz)+Math.sin(lat)*Math.sin(cz)<0)return null;
        return new float[]{(float)(Math.cos(lat)*Math.sin(dx)),(float)(back*Math.sin(cz)-Math.sin(lat)*Math.cos(cz))};
    }
    // Keep the point under the fingers fixed as an orthographic globe scales.
    // Invert latitude first, then recover the longitude of the new centre.
    static float[] anchor(double u,double v,double ratio,double cx,double cz){
        float[] target=unproject(u,v,cx,cz);
        u*=ratio;v*=ratio;
        double w2=1-u*u-v*v;
        if(target==null || w2<=0)return new float[]{(float)cx,(float)cz};
        double w=Math.sqrt(w2),k=Math.sin(target[1])/Math.sqrt(1-u*u);
        if(Math.abs(k)>1)return new float[]{(float)cx,(float)cz};
        double offset=Math.atan2(v,w),lat=Math.asin(k);
        double a=lat+offset,b=wrap(Math.PI-lat+offset);
        double z=Math.abs(b-cz)<Math.abs(a-cz)?b:a;
        if(Math.abs(z)>Math.PI/2)return new float[]{(float)cx,(float)cz};
        double x=target[0]-Math.atan2(u,w*Math.cos(z)+v*Math.sin(z));
        return new float[]{(float)wrap(x),(float)z};
    }
    static float[] unproject(double u,double v,double cx,double cz){
        double r=1-u*u-v*v;if(r<0)return null;
        double w=Math.sqrt(r);
        return new float[]{(float)wrap(cx+Math.atan2(u,w*Math.cos(cz)+v*Math.sin(cz))),
            (float)Math.asin(Math.max(-1,Math.min(1,w*Math.sin(cz)-v*Math.cos(cz))))};
    }
}
