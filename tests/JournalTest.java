package space.aster;

import java.io.*;

public final class JournalTest {
    private static void overwrite(File f,byte[] a)throws IOException{
        try(FileOutputStream out=new FileOutputStream(f)){out.write(a);}
    }
    public static void main(String[] args)throws Exception{
        File dir=new File(args[0]);
        assert dir.mkdirs();
        Journal j=Journal.load(dir);
        Journal.Recipe away=new Journal.Recipe(-1,2,3,1);
        assert away.id()==0xffffff00000203L;
        j.here().pins.put("Cove",j.here().camera.clone());
        Journal.Visit other=j.visit(away);
        other.camera[0]=1.123f;
        other.camera[5]=1;
        other.camera[6]=1.12f;
        other.pins.put("Auréa",other.camera.clone());
        for(int i=1;i<=4;i++)other.edits.put((long)i,new Journal.Edit(i,i,87,2,14,10,12,14,1.3f,22,42));
        Journal.commit(dir,j.encode());
        File live=new File(dir,"atlas-734.bin");
        overwrite(new File(dir,"atlas-734.tmp"),new byte[]{1,2,3});
        Journal copy=Journal.load(dir);
        assert copy.current==away.id() && copy.here().recipe.version==1;
        assert copy.here().pins.get("Auréa")[0]==1.123f && copy.here().camera[6]==1.12f;
        assert copy.here().edits.size()==4 && copy.here().edits.get(3L).endNorth==42;
        assert copy.visit(Journal.HOME).pins.containsKey("Cove");
        Journal.commit(dir,copy.encode());
        assert Journal.load(dir).current==0;
        try{Journal.commit(dir,new byte[42]);throw new AssertionError();}catch(IOException expected){}
        assert Journal.load(dir).current==0;
        byte[] broken=copy.encode();
        broken[7]^=1;
        overwrite(live,broken);
        Journal backup=Journal.load(dir);
        assert backup.recovered && backup.current==away.id();
        Journal.commit(dir,backup.encode());
        assert !Journal.load(dir).recovered;
        java.util.Random random=new java.util.Random(123);
        assert backup.launch(true,random)==null;
        Journal.Recipe first=backup.launch(false,random);
        assert first.version==2 && !backup.visits.containsKey(first.id());
        backup.visit(first).pins.put("Meadow",backup.here().camera.clone());
        Journal.commit(dir,backup.encode());
        Journal reopened=Journal.load(dir);
        assert reopened.current==first.id() && reopened.here().pins.containsKey("Meadow");
        assert reopened.visits.get(away.id()).recipe.version==1;
        assert reopened.visits.get(0L).recipe.version==1;
        assert reopened.fresh(new java.util.Random(123)).id()!=first.id();
        for(int i=0;i<512;i++){
            Journal.Recipe next=reopened.fresh(random);
            assert next.valid() && next.version==2 && !reopened.visits.containsKey(next.id());
            reopened.visit(next);
        }
        assert Journal.decode(reopened.encode()).visits.size()==515;
        for(int t=1;t<=6;t++){
            Journal.Recipe custom=Journal.design(t,new int[]{t,3,3,3,3,3,3});
            assert custom.version==(Journal.CUSTOM|0x7ff8|t);
            reopened.visit(custom);
            assert Journal.decode(reopened.encode()).here().recipe.version==custom.version;
        }
        assert !Journal.supported(3) && !Journal.supported(Journal.CUSTOM|7);
        // One-visit legacy journal, without the format 2 extension.
        byte[] sample=new Journal().encode();
        byte[] legacy=java.util.Arrays.copyOf(sample,sample.length-15);
        legacy[7]=1;
        java.util.zip.CRC32 oldCrc=new java.util.zip.CRC32();
        oldCrc.update(legacy,0,legacy.length-4);
        java.nio.ByteBuffer.wrap(legacy).putInt(legacy.length-4,(int)oldCrc.getValue());
        Journal migrated=Journal.decode(legacy);
        assert migrated.here().game.length==0 && migrated.here().recipe.version==1;
        migrated.visit(away).camp="Lumen Ridge";
        migrated.here().game=new int[]{1,2,3,4};
        migrated.here().founded=true;
        migrated.here().hallX=-.003f;
        Journal expedition=Journal.decode(migrated.encode());
        assert expedition.here().camp.equals("Lumen Ridge") && expedition.here().founded;
        assert expedition.here().hallX==-.003f && expedition.here().game[3]==4;
        assert expedition.launch(false,random)==null;
        assert expedition.visit(Journal.HOME).game.length==0;
        byte[] newer=backup.encode();
        newer[7]=3;
        java.util.zip.CRC32 crc=new java.util.zip.CRC32();
        crc.update(newer,0,newer.length-4);
        java.nio.ByteBuffer.wrap(newer).putInt(newer.length-4,(int)crc.getValue());
        overwrite(live,newer);
        assert Journal.load(dir).readOnly;
        try{Journal.commit(dir,copy.encode());throw new AssertionError();}catch(IOException expected){}
        assert Journal.load(dir).readOnly;
        assert Journal.load(dir).launch(false,random)==null;
        System.out.println("Body IDs, discoveries, saved views, edits, interruption, backup and version guards passed");
    }
}
