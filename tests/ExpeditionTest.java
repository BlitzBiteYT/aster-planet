package space.aster;

public final class ExpeditionTest {
    public static void main(String[] args){
        Expedition.Snapshot s=new Expedition.Snapshot();
        s.f[13]=0; // First preview, before any turns or height adjustments.
        String label=s.buildStatus();
        assert label.contains("Founding hall") && label.contains("Ready");
        assert label.endsWith(" 0°");
        s.f[13]=1;
        s.f[14]=13;
        s.f[16]=2;
        s.quarterTurns=3;
        label=s.buildStatus();
        assert label.contains("House") && label.contains("Occupied plot");
        assert label.contains("+50 cm") && label.endsWith("270°");
        System.out.println("Blueprint placement status passed");
    }
}
