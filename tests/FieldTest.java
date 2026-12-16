package space.aster;

/** Host-side checks of the tablet protocol and gesture geometry. */
public final class FieldTest {
    private static void near(double actual,double expected,double tolerance){
        assert Math.abs(actual-expected)<tolerance : actual+" differs from "+expected;
    }
    public static void main(String[] args){
        long report=(10L<<56)|((-1337L&0xfffffff)<<28)|(-31009L&0xfffffff);
        assert Field.kind(report)==10 && report!=Field.NONE;
        near(Field.x(report),-.0001337,1e-8);
        near(Field.z(report),-.0031009,1e-8);
        near(Field.distance(0,0,0,.001),100,.001);
        near(Field.distance(Math.PI-.001,0,-Math.PI+.001,0),200,.001);
        assert Field.bearing(Math.PI-.001,0,-Math.PI+.001,0)==90;
        assert Field.bearing(0,0,0,-.2)==180;
        Field.Pin marker=new Field.Pin(2,0,.002f,"Hall");
        assert marker.guide(0,0,0).startsWith("↑");
        assert marker.guide(0,0,(float)Math.PI/2).startsWith("←");
        assert marker.guide(0,.00201f,0).contains("Arrived");
        assert Field.project(Math.PI,0,0,0)==null;
        assert Field.unproject(.9,.9,0,0)==null;
        for(double lat=-1.4;lat<1.5;lat+=.2){
            for(double lon=-3.1;lon<3.2;lon+=.2){
                double east=Field.wrap(lon+.25);
                float[] uv=Field.project(east,lat,lon,lat-.1);
                float[] pos=Field.unproject(uv[0],uv[1],lon,lat-.1);
                near(Field.wrap(pos[0]-east),0,.000002);
                near(pos[1],lat,.000002);
            }
        }
        for(double lon:new double[]{.15,3.12,-3.11}){
            for(double lat:new double[]{-.85,.4,1.1}){
                float[] before=Field.unproject(.23,.27,lon,lat);
                float[] center=Field.anchor(.23,.27,.55,lon,lat);
                float[] after=Field.project(before[0],before[1],center[0],center[1]);
                near(after[0],.23*.55,.000001);
                near(after[1],.27*.55,.000001);
            }
        }
        assert Field.clock(389).equals("06:29");
        assert Field.clock(1051).equals("17:31");
        assert Field.countdown(720,1).equals("Sunset in 1m 30s");
        assert Field.countdown(1026,1).equals("Sunset in 14s");
        assert Field.countdown(1380,2).equals("Sunrise in 1m 45s");
        for(int i=0;i<4;i++){
            int v=Journal.design(123,new int[]{1,0,0,0,0,i,0}).version;
            assert Field.until(1080,360,v)==Field.DAYS[i]/2;
        }
        System.out.println("Field coordinates, bearings, globe hit testing and local clock passed");
    }
}
