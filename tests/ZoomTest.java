package space.aster;

public final class ZoomTest {
    public static void main(String[] args) {
        for (int hz : new int[]{30,60,90}) {
            Zoom zoom = new Zoom();
            float at=1;
            for(int i=0;i<hz*2;i++){
                float factor=zoom.step(i==0?512:1,1000f/hz,0);
                assert factor>=1 && factor<=1.13;
                at*=factor;
            }
            System.out.println(hz+" Hz "+at);
            assert Math.abs(at-512)<.01f;
            assert zoom.step(.6f,16,0)<1;
            zoom.cancel();
            assert zoom.step(1,16,0)==1;
            zoom.sync(49);
            assert zoom.step(1,16,0)==1;
            assert zoom.step(1.1f,16,0)>1;
            assert zoom.step(1,16,1)==1;
            assert zoom.step(1,16,0)==1;
            assert zoom.step(1,16,6)==1;
            assert zoom.step(2,16,0)==1;
            for(int stop=8;stop<=14;stop++){
                assert zoom.step(1,16,stop)==1;
                assert zoom.step(2,16,0)==1;
                assert zoom.step(.9f,16,0)<1;
            }
            assert zoom.step(1,16,15)==1;
            float fromValley=59;
            for(int i=0;i<hz*2;i++) fromValley*=zoom.step(i==0?12:1,1000f/hz,0);
            assert Math.abs(fromValley-512)<.01f;
            assert zoom.step(1,16,7)==1;
            assert zoom.step(2,16,0)>1;
        }
        System.out.println("Pinch convergence, step bounds and reset passed");
    }
}
