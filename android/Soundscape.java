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
    private static final String[] NAMES={"surf","falls","grove","bells","rain","wind","score","thunder","grass","snow","sand","rock","tablet"};
    private static final int SCORE=6,THUNDER=7,STEP=8;
    private int lastStep;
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

    synchronized void tablet(boolean open,int volume){
        int i=NAMES.length-1;
        if(!resumed || !focused || closed || !loaded[i] || volume==0)return;
        float gain=volume*.005f*focusGain;
        pool.play(ids[i],gain,gain,1,0,open?1f:.68f);
    }
    private static float channel(long mix,int i){return ((mix>>>(8*i))&255)/255f;}
    synchronized void update(long now,long mix,long cues,boolean thunder,int[] settings){
        if(!resumed || !focused || closed)return;
        float weather=settings[11]*.01f*focusGain;
        boolean silent=weather==0 || settings[8]!=0 || (settings[9]!=0 && settings[9]!=4 && settings[9]!=10);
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
        int step=(int)cues&255,material=(int)(cues>>>8)&3;
        int kind=(int)(cues>>>32)&255,temp=(int)(cues>>>48)&255;
        float canopy=channel(cues,3),night=channel(cues,5);
        if(step!=lastStep){
            lastStep=step;
            float gain=.006f*settings[10]*focusGain;
            if(gain>0 && loaded[STEP+material])
                pool.play(ids[STEP+material],gain,gain,1,0,.96f+.016f*(step%5));
        }
        for(int i=0;i<THUNDER;i++){
            if(!loaded[i])continue;
            float volume=i==4 ? weather : settings[10]*.01f*focusGain;
            float level=channel(mix,i);
            float pitch=1;
            if(i==SCORE)level=settings[16]==0?channel(cues,2):0;
            if(i==2){level*=1-.82f*night;pitch=temp<3?.81f:temp==4?1.26f:1;}
            if(i==3)level=Math.min(1,level+.28f*night*canopy);
            if(i==4){
                level*=1-.56f*canopy;
                pitch=1-.32f*canopy;
                if(kind>=7 && kind<=10)level*=.14f;
            }
            if(i==5){
                level=Math.min(1,level+.66f*channel(cues,7));
                if(kind>=7 && kind<=10)level=Math.max(level,channel(mix,4)*.86f);
                pitch=.91f+.36f*channel(cues,7);
            }
            float gain=level*volume*duck;
            float pan=i<2 ? channel(mix,6+i) : .5f;
            float rate=volume==0 ? 1f : now<duckUntil ? .76f : .21f;
            left[i]+=rate*(gain*(1f-pan*.74f)-left[i]);
            right[i]+=rate*(gain*(.26f+pan*.74f)-right[i]);
            if(Math.max(left[i],right[i])<.003f){
                if(streams[i]!=0)pool.stop(streams[i]);
                streams[i]=0;
            }else if(streams[i]==0){
                streams[i]=pool.play(ids[i],left[i],right[i],1,-1,pitch);
            }else{
                pool.setVolume(streams[i],left[i],right[i]);
                pool.setRate(streams[i],pitch);
            }
        }
    }
}
