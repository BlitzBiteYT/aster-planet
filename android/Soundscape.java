package space.aster;

import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.media.AudioAttributes;
import android.media.AudioManager;
import android.media.SoundPool;
import android.util.Log;
import java.io.IOException;

/** One pooled voice for each ambience bed. Thunder takes the priority slot. */
final class Soundscape implements AudioManager.OnAudioFocusChangeListener {
    private static final String[] NAMES={"surf","falls","grove","bells","rain","wind","thunder"};
    private static final int THUNDER=6;
    private final SoundPool pool;
    private final AudioManager manager;
    private final int[] ids=new int[NAMES.length], streams=new int[NAMES.length];
    private final boolean[] loaded=new boolean[NAMES.length];
    private final float[] left=new float[THUNDER], right=new float[THUNDER];
    private boolean resumed, focused, closed;
    private float focusGain=1f;
    private long duckUntil;

    Soundscape(Context context){
        manager=(AudioManager)context.getSystemService(Context.AUDIO_SERVICE);
        AudioAttributes attrs=new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build();
        pool=new SoundPool.Builder().setAudioAttributes(attrs).setMaxStreams(NAMES.length).build();
        pool.setOnLoadCompleteListener((p,id,status)->{
            synchronized(this){
                for(int i=0;i<ids.length;i++) if(id==ids[i])loaded[i]=status==0;
            }
        });
        for(int i=0;i<ids.length;i++){
            try(AssetFileDescriptor wav=context.getAssets().openFd(NAMES[i]+".wav")){
                ids[i]=pool.load(wav,1);
            }catch(IOException ex){Log.w("Aster","Missing sound "+NAMES[i],ex);}
        }
    }

    @SuppressWarnings("deprecation")
    synchronized void resume(){
        resumed=true;
        focused=manager.requestAudioFocus(this,AudioManager.STREAM_MUSIC,
            AudioManager.AUDIOFOCUS_GAIN)==AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
        focusGain=1f;
        if(focused)pool.autoResume();
    }
    @SuppressWarnings("deprecation")
    synchronized void pause(){
        resumed=focused=false;
        pool.autoPause();
        manager.abandonAudioFocus(this);
    }
    @Override public synchronized void onAudioFocusChange(int change){
        if(!resumed || closed)return;
        focused=change==AudioManager.AUDIOFOCUS_GAIN || change==AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK;
        focusGain=change==AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK ? .2f:1f;
        if(focused)pool.autoResume();
        else pool.autoPause();
    }
    synchronized void release(){closed=true;pool.release();}

    private static float channel(long mix,int i){return ((mix>>>(8*i))&255)/255f;}
    synchronized void update(long now,long mix,boolean thunder,int[] settings){
        if(!resumed || !focused || closed)return;
        float weather=settings[11]*.01f*focusGain;
        boolean silent=weather==0 || settings[8]!=0 || (settings[9]!=0 && settings[9]!=4);
        if(silent && streams[THUNDER]!=0){
            pool.stop(streams[THUNDER]);
            streams[THUNDER]=0;
            duckUntil=0;
        }
        if(thunder && loaded[THUNDER] && !silent){
            streams[THUNDER]=pool.play(ids[THUNDER],weather,weather,2,0,1f);
            duckUntil=now+1600000000L;
        }
        float duck=now<duckUntil ? .31f : 1f;
        for(int i=0;i<THUNDER;i++){
            if(!loaded[i])continue;
            float volume=i==4 ? weather : settings[10]*.01f*focusGain;
            float gain=channel(mix,i)*volume*duck;
            float pan=i<2 ? channel(mix,6+i) : .5f;
            float rate=volume==0 ? 1f : now<duckUntil ? .76f : .21f;
            left[i]+=rate*(gain*(1f-pan*.74f)-left[i]);
            right[i]+=rate*(gain*(.26f+pan*.74f)-right[i]);
            if(Math.max(left[i],right[i])<.003f){
                if(streams[i]!=0)pool.stop(streams[i]);
                streams[i]=0;
            }else if(streams[i]==0){
                streams[i]=pool.play(ids[i],left[i],right[i],1,-1,1f);
            }else pool.setVolume(streams[i],left[i],right[i]);
        }
    }
}
