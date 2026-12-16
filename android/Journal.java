package space.aster;

import java.io.*;
import java.util.*;
import java.util.zip.CRC32;

/** The atlas stores discoveries and edits, never generated textures or chunks.
 * Coordinates are radians, headings clockwise from north. One file per universe.
 */
final class Journal {
    static final int VERSION=2, MAGIC=0x41535452, LIMIT=8*1024*1024;
    static final class Recipe {
        final int x,y,slot,version;
        Recipe(int x,int y,int slot,int version){
            this.x=x; this.y=y; this.slot=slot; this.version=version;
        }
        long id(){return ((x&0xffffffL)<<32)|((y&0xffffffL)<<8)|slot;}
        boolean valid(){
            return x>=-8388608 && x<8388608 && y>=-8388608 && y<8388608 && slot>=0 && slot<4;
        }
    }
    static final int CUSTOM=0x30000;
    static boolean supported(int v){
        return (v>=1 && v<=VERSION) || ((v&~0x7fff)==CUSTOM && (v&7)>0 && (v&7)<7);
    }
    static Recipe design(long seed,int[] choices){
        Random rng=new Random(seed);
        int temp=choices[0]==0?1+rng.nextInt(6):choices[0];
        int v=CUSTOM|temp;
        for(int i=1;i<=6;i++)v|=choices[i]<<(2*i+1);
        // Keep the address reproducible even when the temperature changes.
        rng.setSeed(seed);
        return new Recipe(rng.nextInt()>>8,rng.nextInt()>>8,rng.nextInt(4),v);
    }
    static final Recipe HOME=new Recipe(0,0,0,1);

    // Keep the complete signed address space. Never replace a known recipe
    // just because a future generator can also build its address.
    Recipe launch(boolean restoring,Random random){
        return restoring || readOnly || here().game.length!=0 ? null : fresh(random);
    }
    Recipe fresh(Random random){
        Recipe r;
        do{
            r=new Recipe(random.nextInt()>>8,random.nextInt()>>8,random.nextInt(4),VERSION);
        }while(visits.containsKey(r.id()));
        return r;
    }

    // Stage 6 can apply these independent of any cached mesh or map.
    static final class Edit {
        static final int STRUCTURE=1, CLEARED=2, ROAD=3, CLAIM=4;
        final int type,level,revision;
        final long id,owner;
        final float east,north,altitude,heading,endEast,endNorth;
        Edit(int type,long id,long owner,int level,int revision,float east,float north,
             float altitude,float heading,float endEast,float endNorth){
            this.type=type;this.id=id;this.owner=owner;this.level=level;this.revision=revision;
            this.east=east;this.north=north;this.altitude=altitude;this.heading=heading;
            this.endEast=endEast;this.endNorth=endNorth;
        }
        void write(DataOutputStream out)throws IOException{
            out.writeInt(type);out.writeLong(id);out.writeLong(owner);
            out.writeInt(level);out.writeInt(revision);
            for(float v:new float[]{east,north,altitude,heading,endEast,endNorth})out.writeFloat(v);
        }
        static Edit read(DataInputStream in)throws IOException{
            Edit e=new Edit(in.readInt(),in.readLong(),in.readLong(),in.readInt(),in.readInt(),
                    in.readFloat(),in.readFloat(),in.readFloat(),in.readFloat(),in.readFloat(),in.readFloat());
            check(e.type>=STRUCTURE && e.type<=CLAIM && e.level>=0 && e.revision>=0);
            for(float v:new float[]{e.east,e.north,e.altitude,e.heading,e.endEast,e.endNorth})
                check(Math.abs(v)<1000000);
            return e;
        }
    }
    static final class Visit {
        final Recipe recipe;
        String camp="";
        int[] game=new int[0];
        float hallX,hallZ;
        boolean founded;
        float[] camera={0,0,0,512,0,0,0,0,0};
        final LinkedHashMap<String,float[]> pins=new LinkedHashMap<>();
        final LinkedHashMap<Long,Edit> edits=new LinkedHashMap<>();
        Visit(Recipe r){recipe=r;}
    }
    final LinkedHashMap<Long,Visit> visits=new LinkedHashMap<>();
    long current;
    boolean recovered,readOnly;
    Journal(){visits.put(0L,new Visit(HOME));}
    Visit here(){return visits.get(current);}
    Visit visit(Recipe r){
        Visit v=visits.get(r.id());
        if(v==null){v=new Visit(r);visits.put(r.id(),v);}
        current=r.id();
        return v;
    }
    private static void check(boolean ok)throws IOException{
        if(!ok)throw new IOException("Invalid atlas snapshot");
    }
    private static void pose(DataOutputStream out,float[] values)throws IOException{
        check(values.length==9);
        for(float v:values)out.writeFloat(v);
    }
    private static float[] pose(DataInputStream in)throws IOException{
        float[] p=new float[9];
        for(int i=0;i<p.length;i++)p[i]=in.readFloat();
        for(int j:new int[]{0,6})check(Math.abs(p[j])<3.142 && Math.abs(p[j+1])<1.571 && Math.abs(p[j+2])<6.284);
        check(p[3]>=1 && p[3]<=512 && p[4]>=0 && p[4]<=1 && (p[5]==0 || p[5]==1));
        return p;
    }
    byte[] encode()throws IOException{
        ByteArrayOutputStream data=new ByteArrayOutputStream();
        DataOutputStream out=new DataOutputStream(data);
        out.writeInt(MAGIC);out.writeInt(2);out.writeLong(734);
        out.writeLong(current);out.writeInt(visits.size());
        for(Visit v:visits.values()){
            Recipe r=v.recipe;
            out.writeInt(r.x);out.writeInt(r.y);out.writeInt(r.slot);out.writeInt(r.version);
            pose(out,v.camera);
            out.writeInt(v.pins.size());
            for(Map.Entry<String,float[]> pin:v.pins.entrySet()){
                out.writeUTF(pin.getKey());pose(out,pin.getValue());
            }
            out.writeInt(v.edits.size());
            for(Edit e:v.edits.values())e.write(out);
            out.writeUTF(v.camp);out.writeInt(v.game.length);
            for(int word:v.game)out.writeInt(word);
            out.writeBoolean(v.founded);out.writeFloat(v.hallX);out.writeFloat(v.hallZ);
        }
        CRC32 crc=new CRC32();crc.update(data.toByteArray());out.writeInt((int)crc.getValue());
        check(data.size()<=LIMIT);
        return data.toByteArray();
    }
    private static final class Unsupported extends IOException {private static final long serialVersionUID=1L;}
    private static int count(DataInputStream in,int limit)throws IOException{
        int n=in.readInt();check(n>=0 && n<=limit);return n;
    }
    static Journal decode(byte[] data)throws IOException{
        check(data.length>=32 && data.length<=LIMIT);
        CRC32 crc=new CRC32();crc.update(data,0,data.length-4);
        check((int)crc.getValue()==new DataInputStream(new ByteArrayInputStream(data,data.length-4,4)).readInt());
        DataInputStream in=new DataInputStream(new ByteArrayInputStream(data));
        check(in.readInt()==MAGIC);
        int format=in.readInt();
        if((format!=1 && format!=2) || in.readLong()!=734)throw new Unsupported();
        Journal j=new Journal();
        j.visits.clear();j.current=in.readLong();
        for(int i=count(in,65536);i>0;i--){
            Recipe r=new Recipe(in.readInt(),in.readInt(),in.readInt(),in.readInt());
            check(r.valid());
            if(!supported(r.version) || (r.id()==0 && r.version!=1))throw new Unsupported();
            Visit v=new Visit(r);
            check(j.visits.put(r.id(),v)==null);
            v.camera=pose(in);
            for(int k=count(in,512);k>0;k--){
                String name=in.readUTF();
                check(!name.trim().isEmpty() && name.length()<=48 && v.pins.put(name,pose(in))==null);
            }
            for(int k=count(in,100000);k>0;k--){
                Edit e=Edit.read(in);check(v.edits.put(e.id,e)==null);
            }
            if(format>=2){
                v.camp=in.readUTF();check(v.camp.length()<=28);
                v.game=new int[count(in,4096)];
                for(int k=0;k<v.game.length;k++)v.game[k]=in.readInt();
                if(v.game.length>0 && v.game[0]!=1)throw new Unsupported();
                v.founded=in.readBoolean();v.hallX=in.readFloat();v.hallZ=in.readFloat();
                check(Math.abs(v.hallX)<0.07 && Math.abs(v.hallZ)<0.07);
            }
        }
        check(j.visits.containsKey(0L) && j.here()!=null);
        check(in.readInt()==(int)crc.getValue() && in.available()==0);
        return j;
    }
    private static byte[] read(File f)throws IOException{
        long len=f.length();check(len>0 && len<=LIMIT);
        byte[] data=new byte[(int)len];
        try(DataInputStream in=new DataInputStream(new FileInputStream(f))){in.readFully(data);}
        return data;
    }
    private static File file(File dir,String suffix){return new File(dir,"atlas-734"+suffix);}
    static Journal load(File dir){
        Journal fresh=new Journal();
        for(String suffix:new String[]{".bin",".bak"}){
            File f=file(dir,suffix);
            if(!f.exists())continue;
            try{
                Journal valid=decode(read(f));valid.recovered=!suffix.equals(".bin");return valid;
            }catch(Unsupported newer){fresh.readOnly=true;return fresh;}
            catch(IOException damaged){fresh.readOnly=true;}
        }
        return fresh;
    }
    private static void stage(File temp,byte[] bytes)throws IOException{
        try(FileOutputStream out=new FileOutputStream(temp)){
            out.write(bytes);
            out.getFD().sync();
        }
        decode(read(temp));
    }
    // Android internal storage and Linux use atomic rename within one directory.
    // Never promote a damaged primary over a known-good backup.
    static synchronized void commit(File dir,byte[] bytes)throws IOException{
        File live=file(dir,".bin"), temp=file(dir,".tmp"), backup=file(dir,".bak");
        stage(temp,bytes);
        if(live.exists()){
            byte[] prior=null;
            try{byte[] data=read(live);decode(data);prior=data;}
            catch(Unsupported newer){throw newer;}
            catch(IOException damaged){decode(read(backup));}
            if(prior!=null){
                File copy=file(dir,".prior");
                stage(copy,prior);check(copy.renameTo(backup));
            }
        }
        check(temp.renameTo(live));
    }
}
