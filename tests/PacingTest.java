package space.aster;
public final class PacingTest {
    public static void main(String[] args){
        Pacing policy=new Pacing();
        assert policy.update(0,3,false)==25;
        assert policy.update(5000000000L,0,false)==25;
        assert policy.update(10000000000L,0,false)==0;
        assert policy.update(11000000000L,0,true)==12;
        assert Pacing.slow(0,true,0,0);
        assert Pacing.slow(2,false,2000000000L,0);
        assert !Pacing.slow(2,false,1,0);
        assert Pacing.slow(0,false,0,12);
        FrameStats stats=new FrameStats();
        for(int i=0;i<100;i++)stats.add(i+1);
        assert stats.summary().contains("95.0") && stats.summary().contains("99.0");
        System.out.println("Thermal cooldown, idle pacing and frame tails passed");
    }
}
