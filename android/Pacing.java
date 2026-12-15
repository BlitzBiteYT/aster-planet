package space.aster;

/** UI-thread policy. Never interpret intentional 30 Hz intervals as GPU overload. */
final class Pacing {
    private int pressure;
    private long lastHot;
    int update(long now,int thermal,boolean saver){
        int target=thermal>=3?25:thermal>=2 || saver?12:0;
        if(target>=pressure){pressure=target;lastHot=now;}
        else if(now-lastHot>=10000000000L){pressure=target;lastHot=now;}
        return pressure;
    }
    static boolean slow(int fps,boolean covered,long idle,int heat){
        return fps==1 || covered || heat>=12 || (fps==2 && idle>1500000000L);
    }
}
