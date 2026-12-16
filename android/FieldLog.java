package space.aster;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.util.AtomicFile;
import java.io.*;
import java.util.*;
import java.util.concurrent.Executor;

/** Optional per-address data stays outside the expedition's CRC envelope.
 * Deleting the image cache cannot remove notes, viewpoints or expedition saves. */
final class FieldLog {
    final SharedPreferences prefs;
    private final File cache;
    private final Executor disk;
    private final Main host;
    FieldLog(Main h,Executor worker){
        host=h;disk=worker;cache=h.getCacheDir();
        prefs=h.getSharedPreferences("field-atlas-734",Context.MODE_PRIVATE);
    }
    String key(long id){return Long.toHexString(id)+".";}
    void visit(long id){
        String at=key(id)+"first";
        if(!prefs.contains(at))prefs.edit().putLong(at,System.currentTimeMillis()).apply();
    }
    String date(long id){
        long time=prefs.getLong(key(id)+"first",0);
        return time==0?"Earlier visit":java.text.DateFormat.getDateInstance(java.text.DateFormat.MEDIUM).format(new Date(time));
    }
    synchronized void record(long id,int kind){
        if(kind<0||kind>=Field.KINDS.length)return;
        String name=key(id)+"found";
        prefs.edit().putInt(name,prefs.getInt(name,0)|(1<<kind)).apply();
    }
    int known(long id){return prefs.getInt(key(id)+"found",0);}
    Field.Pin pin(long id){
        String k=key(id);
        String name=prefs.getString(k+"pin",null);
        return name==null?null:new Field.Pin(id,prefs.getFloat(k+"x",0),prefs.getFloat(k+"z",0),name);
    }
    void pin(long id,Field.Pin next){
        String k=key(id);
        SharedPreferences.Editor e=prefs.edit();
        if(next==null)e.remove(k+"pin");
        else e.putString(k+"pin",next.label).putFloat(k+"x",next.x).putFloat(k+"z",next.z);
        e.apply();
    }
    boolean globe(){return prefs.getBoolean("globe",false);}
    boolean reduced(){return prefs.getBoolean("reduce",false);}
    int color(long id,int crest){return prefs.getInt(key(id)+"color",-1)<0?crest:prefs.getInt(key(id)+"color",0);}
    // All file operations run in serial order. A user export is never the cache.
    private boolean write(String key,Bitmap source,int edge){
        int a=source.getWidth(),b=source.getHeight();
        float k=Math.min(1,edge/(float)Math.max(a,b));
        AtomicFile file=new AtomicFile(new File(cache,key));
        FileOutputStream out=null;
        try{
            Bitmap card=Bitmap.createScaledBitmap(source,Math.max(1,Math.round(a*k)),Math.max(1,Math.round(b*k)),true);
            out=file.startWrite();
            if(!card.compress(Bitmap.CompressFormat.JPEG,88,out))throw new IOException();
            file.finishWrite(out);return true;
        }catch(IOException | RuntimeException | OutOfMemoryError err){if(out!=null)file.failWrite(out);return false;}
    }
    void postcard(long id,Bitmap map){
        String card="planet."+key(id)+"jpg";
        disk.execute(()->{if(!new File(cache,card).isFile())write(card,map,224);});
    }
    // Called by the export worker only after the user's document closes successfully.
    void photo(long id,Bitmap image){
        int slot=prefs.getInt("shutter",0)%12;
        if(!write("exposure."+slot,image,540))return;
        prefs.edit().putLong("body."+slot,id).putInt("shutter",slot+1).apply();
    }
    interface Ready {void show(Bitmap b);}
    void load(String key,Ready ready){
        disk.execute(()->{
            File f=new File(cache,key);
            if(!f.isFile())return;
            Bitmap bitmap;
            try{bitmap=BitmapFactory.decodeFile(f.getPath());}
            catch(RuntimeException | OutOfMemoryError badCache){return;}
            if(bitmap!=null)host.runOnUiThread(()->{if(!host.isDestroyed())ready.show(bitmap);});
        });
    }
}
