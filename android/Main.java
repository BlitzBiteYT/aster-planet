package space.aster;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.opengl.GLSurfaceView;
import android.view.*;
import android.widget.*;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;
import java.util.Locale;
import java.io.*;
import java.util.concurrent.*;

public final class Main extends Activity implements GLSurfaceView.Renderer {
    static { System.loadLibrary("aster"); }
    private static native int init();
    private static native int clearance();
    private static native int thunder();
    private static native void configure(int preset,int distance,int resolution,int foliage,
        int reflections,int shadows,int clouds,int slow,int noFlash,int weather);
    private static native void lens(int fov,int azimuth,int tilt,int exposure,int warmth,int bloom,int focus,int grade,int ratio,int flags);
    private static native void clock(int minute);
    private static native void vista();
    private static native long survey(int filter);
    private static native long conditions(int seconds);
    private volatile boolean reading;
    private FieldLog log;
    private volatile Field.Pin route;
    private long photoBody;
    private long cachedBody=-1;
    private Bitmap cachedWorld,cachedRegion;
    @android.annotation.TargetApi(24)
    void snapshot(FieldLog.Ready ready){
        int w=view.getWidth(),h=view.getHeight();
        if(w==0 || h==0 || !view.getHolder().getSurface().isValid())return;
        float scale=Math.min(1f,720f/Math.max(w,h));
        try{
            Bitmap image=Bitmap.createBitmap(Math.max(1,Math.round(w*scale)),Math.max(1,Math.round(h*scale)),Bitmap.Config.ARGB_8888);
            PixelCopy.request(view,image,status->{
                if(status==PixelCopy.SUCCESS && !isDestroyed())ready.show(image);
            },new android.os.Handler(getMainLooper()));
        }catch(IllegalArgumentException | IllegalStateException | OutOfMemoryError unavailable){
            // The surface may resize or disappear while bringing up the tablet.
        }
    }
    boolean readingTablet(){return reading;}
    boolean lowPower(){return heat>0 || settings[0]==1 || settings[7]==3;}
    boolean reducedMotion(){
        return log.reduced() || (android.os.Build.VERSION.SDK_INT>=26 &&
            !android.animation.ValueAnimator.areAnimatorsEnabled());
    }
    // Release the physical grip as the overlay drops, but keep gameplay
    // input covered until the stow animation is finished.
    void tabletPose(boolean open){
        int snap=reducedMotion()?1:0;
        tasks.add(()->play(37,open?1:0,snap));
    }
    void tablet(boolean open){
        reading=open;
        hud.setVisibility(open||hidden?View.GONE:View.VISIBLE);
        audio.tablet(open,settings[10]);
        nextFrame=0;lastInteraction=System.nanoTime();
        tabletPose(open);
    }
    void track(long id,Field.Pin pin){
        log.pin(id,pin);route=pin;lastInteraction=System.nanoTime();
    }
    void localChart(long id,FieldLog.Ready ready){
        tasks.add(()->{
            if(!reading || destination!=null || currentBody()!=id)return;
            Bitmap tile=makeChart(16384);
            runOnUiThread(()->{if(!isDestroyed())ready.show(tile);});
        });
    }
    void search(long id,int filter,int serial){
        tasks.add(()->{
            if(!reading || destination!=null || currentBody()!=id)return;
            long data=survey(filter);
            runOnUiThread(()->atlas.result(id,filter,serial,data));
        });
    }
    void campPanel(int page,LinearLayout body){expedition.embed(page,body,atlas::dismiss);}
    void detachCamp(){expedition.detach();}
    void startCamp(){expedition.start();}
    void settingsPanel(){options.show();}
    private static native void photoMode(int flags);
    private static native void upscale(int enabled);
    private static native void pacing(int heat,int slow);
    private static native int frame(int w,int h,float dx,float dy,float scale,float ms,int reset);
    private static native long soundscape();
    private static native long acoustics();
    private static native int travel(int x,int y,int slot,int version);
    private static native int advance();
    private static native long currentBody();
    static native int seed(int x,int y,int slot,int version,int stream);
    private static native long chart(int index);
    static native int play(int command,int a,int b);
    private static native int mode(int command);
    private static native float pose(int field);
    private static native int restore(float x,float y,float angle,float zoom,float phase,
                                      int walk,float safeX,float safeY,float safeAngle);

    private Options options;
    private Atlas atlas;
    private Expedition expedition;
    private long lastGame;
    private volatile boolean placing;
    private GLSurfaceView view;
    private Soundscape audio;
    private volatile int[] settings;
    private int[] applied;
    private volatile boolean paused;
    private boolean hidden,acceptTouch;
    private Studio studio;
    private volatile int[] optics;
    private volatile int minute=720;
    private volatile boolean cruise;
    void applyLens(int[] snapshot){optics=snapshot;lastInteraction=System.nanoTime();}
    void setMinute(int value){
        preview=2;lastInteraction=System.nanoTime();
        tasks.add(()->clock(value));
    }
    int currentMinute(){return minute;}
    void glide(){
        photo(true);
        tasks.add(()->{mode(0);if(pose(3)<110){vista();zoom.sync(pose(3));}});
        cruise=true;
        notice("Cinematic flight · Touch to take control");
    }
    void findVista(){
        lastInteraction=System.nanoTime();
        tasks.add(()->{vista();zoom.sync(pose(3));lastLabel=0;});
    }
    private volatile boolean showStats;
    private volatile int preview;
    private int shutter,photoSky;
    private static final int SAVE_PHOTO=734;
    private Bitmap pendingPhoto;
    private android.app.AlertDialog photoDialog;
    private long twoDown,nextFrame,lastInteraction,nextPoll;
    private final Pacing policy=new Pacing();
    private volatile int heat;
    private volatile boolean capped;
    private android.os.PowerManager power;
    private float lastX,lastY;
    private TextView tracker,tabletButton;
    private TextView stats,modeButton,compass,loading;
    private FrameLayout hud;
    private ScaleGestureDetector pinch;
    private GestureDetector taps;

    // The GL thread owns the journal. The UI receives isolated snapshots.
    private Journal journal;
    private Journal.Recipe destination,launch;
    private TextView arrival;
    private final ConcurrentLinkedQueue<Runnable> tasks=new ConcurrentLinkedQueue<>();
    private static final ExecutorService disk=Executors.newSingleThreadExecutor();
    private final Zoom zoom=new Zoom();
    private final Object input=new Object();
    private float dx,dy,scale=1;
    private boolean cancel;
    private final FrameStats timings=new FrameStats();
    private int reset,width,height,frames;
    private long soundTick,last,start,lastSave,lastLabel;
    private final Choreographer.FrameCallback scheduler=new Choreographer.FrameCallback(){
        public void doFrame(long now){
            if(paused)return;
            if(now>=nextPoll){
                int thermal=android.os.Build.VERSION.SDK_INT>=29?power.getCurrentThermalStatus():0;
                heat=policy.update(now,thermal,power.isPowerSaveMode() || settings[7]==3);
                nextPoll=now+2000000000L;
            }
            if(expedition.moving())lastInteraction=now;
            boolean limit=hidden || Pacing.slow(settings[7],options.visible() || atlas.visible(),now-lastInteraction,heat);
            if(limit!=capped){nextFrame=0;capped=limit;}
            long period=limit?33333333L:16666667L;
            // Stop redrawing an unchanged frozen photo once pinch smoothing
            // has settled. A new touch or dialog action wakes the preview.
            if(preview==2 && now-lastInteraction>2500000000L){
                nextFrame=0;
                Choreographer.getInstance().postFrameCallback(this);
                return;
            }
            if(now+750000L>=nextFrame){
                view.requestRender();
                if(nextFrame==0 || now-nextFrame>period)nextFrame=now;
                nextFrame+=period;
            }
            Choreographer.getInstance().postFrameCallback(this);
        }
    };
    void applySettings(int[] snapshot){settings=snapshot;nextFrame=nextPoll=0;}
    int dp(int n){return Math.round(getResources().getDisplayMetrics().density*n);}
    void notice(String text){
        runOnUiThread(()->{if(!paused && !isDestroyed())Toast.makeText(this,text,Toast.LENGTH_SHORT).show();});
    }
    private TextView chip(String title,int anchor,int margin){
        TextView t=new TextView(this);
        t.setText(title);t.setTextSize(14);t.setTextColor(0xffe5fffa);
        t.setGravity(Gravity.CENTER);t.setMinWidth(dp(84));
        t.setPadding(dp(12),0,dp(12),0);
        GradientDrawable shape=new GradientDrawable();
        shape.setColor(0xd4112c3b);shape.setStroke(dp(1),0x506ce7d4);
        shape.setCornerRadius(dp(24));t.setBackground(shape);
        FrameLayout.LayoutParams box=new FrameLayout.LayoutParams(-2,dp(48),anchor);
        box.setMargins(dp(10),dp(margin),dp(10),dp(margin));hud.addView(t,box);
        return t;
    }
    @Override public void onCreate(Bundle state){
        super.onCreate(state);
        journal=Journal.load(getFilesDir());
        // Activity re-creation and GL surface recovery must not roll a new address.
        launch=journal.launch(state!=null,new java.util.Random());
        audio=new Soundscape(this);
        power=(android.os.PowerManager)getSystemService(POWER_SERVICE);
        options=new Options(this);
        log=new FieldLog(this,disk);
        atlas=new Atlas(this,log);
        studio=new Studio(this);
        view=new GLSurfaceView(this);
        view.setEGLContextClientVersion(3);
        view.setEGLConfigChooser(8,8,8,0,16,0);
        view.setPreserveEGLContextOnPause(true);
        expedition=new Expedition(this);
        view.setRenderer(this);
        view.setRenderMode(GLSurfaceView.RENDERMODE_WHEN_DIRTY);
        setContentView(view);
        hud=new FrameLayout(this);
        addContentView(hud,new FrameLayout.LayoutParams(-1,-1));
        tabletButton=chip("Atlas",Gravity.TOP|Gravity.START,12);
        tabletButton.setOnClickListener(v->openAtlas());
        tracker=chip("",Gravity.TOP|Gravity.END,12);
        tracker.setEllipsize(android.text.TextUtils.TruncateAt.END);
        tracker.setTextSize(12);tracker.setMaxLines(2);tracker.setVisibility(View.GONE);
        tracker.setOnClickListener(v->{Field.Pin pin=route;if(pin!=null)track(pin.body,null);});
        modeButton=chip("Fly  ›  Walk",Gravity.BOTTOM|Gravity.START,14);
        modeButton.setOnClickListener(v->toggleWalk());
        compass=chip("N  ·  000°",Gravity.BOTTOM|Gravity.END,14);
        compass.setOnClickListener(v->openTablet(Atlas.MAP));
        compass.setContentDescription("Heading and map");
        stats=chip("Atlas  ·  map, views and planets",Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL,72);
        stats.setTextSize(12);
        stats.postDelayed(()->{if(!showStats)stats.setVisibility(View.GONE);},5100);
        loading=chip("",Gravity.TOP|Gravity.CENTER_HORIZONTAL,66);
        loading.setVisibility(View.GONE);
        loading.setOnClickListener(v->tasks.add(()->{
            if(destination==null)return;
            if(journal.current!=currentBody()){
                Journal.Visit previous=journal.visits.get(currentBody());
                journal.current=previous.recipe.id();
                loadGame(previous);applyPose(previous.camera);
            }
            request(journal.here().recipe);
        }));
        expedition.install(hud);
        if(launch!=null){
            arrival=new TextView(this);
            arrival.setGravity(Gravity.CENTER);
            arrival.setBackgroundColor(0xff102838);
            arrival.setTextColor(0xff8ef2d5);
            arrival.setTextSize(20);
            arrival.setText("Discovering  ·  "+Atlas.name(launch));
            arrival.setClickable(true);
            addContentView(arrival,new FrameLayout.LayoutParams(-1,-1));
        }
        gestures();
        if(journal.recovered)notice("Restored the last complete atlas backup");
        if(journal.readOnly)notice("Atlas unavailable. Original files preserved. Saving disabled.");
    }
    private void gestures(){
        pinch=new ScaleGestureDetector(this,new ScaleGestureDetector.SimpleOnScaleGestureListener(){
            public boolean onScaleBegin(ScaleGestureDetector d){twoDown=0;return true;}
            public boolean onScale(ScaleGestureDetector d){
                synchronized(input){scale*=(float)Math.pow(d.getScaleFactor(),1.45);}
                return true;
            }
        });
        pinch.setQuickScaleEnabled(false);
        taps=new GestureDetector(this,new GestureDetector.SimpleOnGestureListener(){
            public boolean onDown(MotionEvent e){return true;}
            public void onLongPress(MotionEvent e){
                if(hidden && !pinch.isInProgress())photoTools();
            }
            public boolean onSingleTapUp(MotionEvent e){
                if(hidden)photo(false);
                return true;
            }
        });
        view.setOnTouchListener((v,e)->{
            lastInteraction=System.nanoTime();
            int event=e.getActionMasked();
            if(placing && !hidden){
                if(event==MotionEvent.ACTION_DOWN || event==MotionEvent.ACTION_MOVE){
                    float unit=Math.max(1,Math.min(v.getWidth(),v.getHeight()));
                    expedition.aim(Math.round((e.getX()-v.getWidth()*.5f)*10520/unit),
                                   Math.round((v.getHeight()*.5f-e.getY())*10520/unit));
                }
                return true;
            }
            if(event==MotionEvent.ACTION_CANCEL){cancelGestures();return true;}
            if(event==MotionEvent.ACTION_DOWN){cruise=false;acceptTouch=true;twoDown=0;}
            if(!acceptTouch)return true;
            if(event==MotionEvent.ACTION_POINTER_DOWN)
                twoDown=e.getPointerCount()==2?e.getEventTime():0;
            if(event==MotionEvent.ACTION_POINTER_UP && twoDown!=0 && e.getEventTime()-twoDown<230 && !hidden){
                showStats=!showStats;
                stats.setVisibility(showStats?View.VISIBLE:View.GONE);twoDown=0;
            }
            pinch.onTouchEvent(e);
            taps.onTouchEvent(e);
            int index=event==MotionEvent.ACTION_POINTER_UP && e.getActionIndex()==0?1:0;
            float x=e.getX(index),y=e.getY(index);
            if(e.getPointerCount()==1 && event==MotionEvent.ACTION_MOVE){
                float unit=Math.max(1,Math.min(v.getWidth(),v.getHeight()));
                synchronized(input){dx+=(x-lastX)/unit;dy+=(y-lastY)/unit;}
            }
            lastX=x;lastY=y;
            return true;
        });
    }
    private void cancelGestures(){
        expedition.stop();
        atlasSerial.incrementAndGet();acceptTouch=false;twoDown=0;
        synchronized(input){dx=dy=0;scale=1;cancel=true;}
        long now=android.os.SystemClock.uptimeMillis();
        MotionEvent end=MotionEvent.obtain(now,now,MotionEvent.ACTION_CANCEL,0,0,0);
        pinch.onTouchEvent(end);taps.onTouchEvent(end);end.recycle();
    }
    void photo(boolean on){
        expedition.stop();hidden=on;hud.setVisibility(on?View.GONE:View.VISIBLE);
        cruise=false;
        if(on){photoSky=settings[9];studio.reset(Studio.FOV[settings[13]]);}
        else options.restoreSky();
        preview=on?1:0;
        lastInteraction=System.nanoTime();
        if(on)notice("Hold for photo tools. Tap to restore controls.");
    }
    private void photoTools(){
        if(photoDialog!=null && photoDialog.isShowing())return;
        String[] items={preview==2?"Resume time":"Freeze time","Sunrise","Day","Sunset",
            "Twilight","Night","Cycle sky · "+Options.SKY[photoSky],"Save native PNG","Save 2× antialiased PNG","Save 3× PNG · experimental","Lens, time & framing","Find a vista","Exit Photo"};
        photoDialog=new android.app.AlertDialog.Builder(this).setTitle("Photo")
            .setItems(items,(d,i)->{
                lastInteraction=System.nanoTime();
                if(i==0)preview=preview==2?1:2;
                else if(i<=5)jump(i==1?16:i);
                else if(i==6){
                    photoSky=(photoSky+1)%Options.SKY.length;
                    options.previewSky(photoSky);
                }
                else if(i<=9){
                    if(pendingPhoto!=null)return;
                    tasks.add(()->shutter=i==9?16:i==8?8:4);
                }else if(i==10)studio.show(minute);
                else if(i==11)findVista();
                else photo(false);
            }).show();
    }
    // The system picker grants write access to just the chosen destination.
    private void choosePhoto(Bitmap image,boolean fallback,long body){
        if(paused || isDestroyed() || pendingPhoto!=null){image.recycle();return;}
        pendingPhoto=image;photoBody=body;
        if(fallback)notice("Using native resolution to limit memory or heat");
        android.content.Intent save=new android.content.Intent(android.content.Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(android.content.Intent.CATEGORY_OPENABLE).setType("image/png")
            .putExtra(android.content.Intent.EXTRA_TITLE,"Aster-"+System.currentTimeMillis()+".png");
        try{startActivityForResult(save,SAVE_PHOTO);}
        catch(android.content.ActivityNotFoundException missing){
            pendingPhoto=null;image.recycle();notice("No document picker available");
        }
    }
    @Override protected void onActivityResult(int request,int result,android.content.Intent data){
        super.onActivityResult(request,result,data);
        if(request!=SAVE_PHOTO || pendingPhoto==null)return;
        Bitmap image=pendingPhoto;pendingPhoto=null;
        if(result!=RESULT_OK || data==null || data.getData()==null){image.recycle();return;}
        long body=photoBody;
        disk.execute(()->{
            try{
                try(OutputStream out=getContentResolver().openOutputStream(data.getData(),"wt")){
                    if(out==null || !image.compress(Bitmap.CompressFormat.PNG,100,out))throw new IOException();
                }
                log.photo(body,image);
            }catch(IOException | RuntimeException error){notice("Could not save photo");return;}
            finally{image.recycle();}
            notice("Photo saved");
        });
    }
    void jump(int action){
        tasks.add(()->{reset=action;lastLabel=0;});
    }
    void backToGround(){tasks.add(()->setMode(2));}
    private void toggleWalk(){tasks.add(()->setMode(mode(3)==1?0:1));}
    private void setMode(int command){
        if(mode(command)<0){notice("Find open, dry ground or use Return to ground");return;}
        zoom.sync(pose(3));lastLabel=0;
    }
    private void checkpoint(){
        if(launch!=null || currentBody()!=journal.current || journal.readOnly)return;
        Journal.Visit v=journal.here();
        int count=play(30,0,0);
        if(count==0)return;
        int[] words=new int[count];
        for(int i=0;i<count;i++)words[i]=play(31,i,0);
        v.game=words;v.founded=play(0,12,0)>0;
        v.hallX=play(0,44,0)/1e7f;v.hallZ=play(0,45,0)/1e7f;
    }
    private void loadGame(Journal.Visit v){
        play(32,0,0);
        for(int word:v.game)play(33,word,0);
        if(play(34,0,0)<0){
            journal.readOnly=true;
            notice("Unable to restore expedition. Saving disabled to protect this atlas.");
        }
        log.visit(v.recipe.id());route=log.pin(v.recipe.id());
        expedition.resetWorld();lastLabel=lastGame=0;
    }
    void stickActivity(){lastInteraction=System.nanoTime();}
    void playCommand(int op,int a,int b,String name){
        lastInteraction=System.nanoTime();
        tasks.add(()->{
            if(destination!=null || launch!=null || currentBody()!=journal.current){notice("Wait for landing");return;}
            if(journal.readOnly && op==1){notice("This atlas is read-only");return;}
            int result=play(op,a,b);
            if(op==1 && name!=null && play(0,0,0)==1)journal.here().camp=name;
            if(op==1 || op==21 || op==24)zoom.sync(pose(3));
            if(op==10 || op==15 || op==16)zoom.cancel();
            lastLabel=0;
            if((result==0 || result>=40) && (op==1 || op==5 || op>=7 && op<=9 ||
                    op==15 || op>=17 && op<=22 || op==24)){
                remember();checkpoint();save();
            }
            if(result>=40 && result<53)log.record(journal.current,result-40);
            if(op==6 && result==0)log.record(journal.current,play(0,19,0));
            String note=Expedition.feedback(op,result,a);
            if(note!=null)notice(note);
        });
    }
    void buildHud(boolean on){
        placing=on;
        for(int i=0;i<hud.getChildCount()-1;i++){
            View v=hud.getChildAt(i);
            if(v==loading||v==tracker){if(on)v.setVisibility(View.GONE);continue;}
            if(v==stats){v.setVisibility(!on && showStats?View.VISIBLE:View.GONE);continue;}
            v.setVisibility(on?View.GONE:View.VISIBLE);
        }
        cancelGestures();
    }
    private void save(){save(null);}
    private void save(String confirmation){
        if(journal.readOnly)return;
        try{
            byte[] bytes=journal.encode();
            File dir=getFilesDir();
            disk.execute(()->{
                try{Journal.commit(dir,bytes);if(confirmation!=null)notice(confirmation);}
                catch(IOException failed){notice("Could not save the atlas");}
            });
        }catch(IOException failed){notice("Could not prepare the atlas save");}
    }
    private void remember(){
        if(launch!=null || currentBody()!=journal.current)return;
        float[] p=journal.here().camera;
        for(int i=0;i<p.length;i++)p[i]=pose(i);
    }
    private void applyPose(float[] p){
        if(restore(p[0],p[1],p[2],p[3],p[4],(int)p[5],p[6],p[7],p[8])<0){
            notice("Invalid viewpoint");return;
        }
        reset=0;zoom.sync(pose(3));lastLabel=0;remember();
    }
    void bookmark(long body,String name,float[] p){
        tasks.add(()->{
            if(journal.readOnly){notice("Saving disabled for this atlas");return;}
            Journal.Visit v=journal.visits.get(body);
            if(v==null)return;
            if(p==null)v.pins.remove(name);
            else{
                if(v.pins.size()>=512 && !v.pins.containsKey(name)){notice("View list full");return;}
                v.pins.put(name,p.clone());
            }
            save(p==null?"View removed":"View saved · "+name);
        });
    }
    void goTo(long body,float[] p){
        tasks.add(()->{
            if(body!=currentBody()){notice("Open this planet first");return;}
            float[] next=p.clone();
            // Restoring a flying view should not erase the last safe landing.
            System.arraycopy(journal.here().camera,6,next,6,3);
            applyPose(next);
        });
    }
    private static Bitmap makeChart(int offset){
        int[] pixels=new int[256*128];
        for(int i=0;i<8192;i++){
            long data=chart(i+offset);
            for(int j=0;j<4;j++){
                int v=(int)(data>>>(j*16));
                pixels[i*4+j]=0xff000000|((v&0xf800)<<8)|((v&0x07e0)<<5)|((v&31)<<3);
            }
        }
        return Bitmap.createBitmap(pixels,256,128,Bitmap.Config.ARGB_8888);
    }
    private final java.util.concurrent.atomic.AtomicLong atlasSerial=new java.util.concurrent.atomic.AtomicLong();
    void openAtlas(){openTablet(Atlas.HOME);}
    void openTablet(int page){
        if(reading||hidden||placing||paused)return;
        cancelGestures();
        long serial=atlasSerial.incrementAndGet();
        tasks.add(()->{
            if(launch!=null||destination!=null||currentBody()!=journal.current){notice("Wait for landing");return;}
            try{
                checkpoint();remember();
                Journal snapshot=Journal.decode(journal.encode());snapshot.readOnly=journal.readOnly;
                if(cachedBody!=journal.current){
                    cachedWorld=makeChart(0);cachedRegion=makeChart(8192);cachedBody=journal.current;
                }
                Bitmap global=cachedWorld,local=cachedRegion;
                long sky=conditions(0),forecast=conditions(30);
                expedition.poll(mode(3)==1,journal.here().camp,false);
                runOnUiThread(()->{if(!paused && !hidden && !placing && !isDestroyed() && serial==atlasSerial.get())
                    atlas.show(snapshot,global,local,options,page,sky,forecast,expedition.current());});
            }catch(IOException bad){notice("Unable to open atlas");}
        });
    }
    void visit(Journal.Recipe r){tasks.add(()->request(r));}
    private void request(Journal.Recipe r){
        Journal.Visit known=journal.visits.get(r.id());
        if(known!=null)r=known.recipe;
        checkpoint();
        int result=travel(r.x,r.y,r.slot,r.version);
        if(result<0){
            if(journal.current!=currentBody())journal.current=currentBody();
            finishLaunch();notice("Unable to load planet");return;
        }
        destination=result==0?null:r;
        if(destination==null){
            loading.post(()->loading.setVisibility(View.GONE));
            return;
        }
        String name=Atlas.name(r);
        loading.post(()->{loading.setText(name+"  ·  Loading   ×");loading.setVisibility(View.VISIBLE);});
        if(launch==null)save();
    }
    private void cancelAfterArrival(){
        // A drag or pinch still in progress on the old world must not move the arrival.
        runOnUiThread(this::cancelGestures);
    }
    private void finishLaunch(){
        if(launch==null)return;
        launch=null;
        runOnUiThread(()->arrival.setVisibility(View.GONE));
    }
    private boolean travelTick(){
        if(destination==null)return false;
        int status=advance();
        if(status!=100 && status>=0){
            if(status==0){ // The previous EGL thread was replaced in flight.
                request(destination);
            }
            return false;
        }
        atlasSerial.incrementAndGet();
        runOnUiThread(()->atlas.dismiss());
        finishLaunch();
        if(status==100){
            Journal.Visit v=journal.visit(destination);
            loadGame(v);applyPose(v.camera);save();
            notice(Atlas.name(destination));
        }else{
            if(journal.current!=currentBody())journal.current=currentBody();
            notice("Travel failed. Current world kept.");
        }
        destination=null;
        loading.post(()->loading.setVisibility(View.GONE));
        return status==100;
    }
    public void onSurfaceCreated(GL10 gl,EGLConfig cfg){
        if(init()!=1)throw new IllegalStateException("Aster needs OpenGL ES 3.0");
        last=start=lastLabel=0;applied=null;
        if(launch!=null)request(launch);
        else if(currentBody()==journal.current){loadGame(journal.here());applyPose(journal.here().camera);}
        else request(journal.here().recipe);
    }
    public void onSurfaceChanged(GL10 gl,int w,int h){width=w;height=h;}
    public void onDrawFrame(GL10 gl){
        int[] values=settings;
        if(values!=applied){
            configure(values[0],values[1],values[2],values[3],values[4],values[5],values[6],values[7]==1?1:0,values[8],values[9]);
            upscale(values[12]);
            applied=values;
        }
        long now=System.nanoTime();
        float ms=last==0?16.67f:(now-last)/1e6f;last=now;
        float x,y,s;
        synchronized(input){
            if(cancel){zoom.cancel();cancel=false;}
            x=dx;y=dy;s=scale;dx=dy=0;scale=1;
        }
        for(Runnable task;(task=tasks.poll())!=null;)task.run();
        if(travelTick()){x=y=0;s=1;cancelAfterArrival();}
        // Do not render the old planet or play its audio behind the welcome screen.
        if(launch!=null)return;
        int r=reset;reset=0;
        if(r>=7 && r<=15 && currentBody()!=0)r=6;
        pacing(heat,capped?1:0);
        int scene=preview;
        int shot=scene!=0?shutter:0;shutter=0;
        photoMode(scene|shot);
        int[] p=optics;
        if(scene!=0 && p!=null){
            lens(p[0],p[1],p[2],p[3],p[4],p[5],p[6],p[7],p[8],cruise?4:p[9]*8);
        }else lens(Studio.FOV[values[13]],0,0,0,0,100,0,0,0,values[15]+(values[14]==0?2:0));
        if(play(0,0,0)!=0){
            expedition.controls(!reading && scene==0 && destination==null);
        }
        int quality=frame(width,height,x,y,zoom.step(s,ms,r),ms,r);
        minute=Math.round((pose(4)+.5f)*1440)%1440;
        if(shot!=0){
            try{
                Bitmap image=Photo.read(width,height,p==null?0:p[8]);
                long body=journal.current;
                runOnUiThread(()->choosePhoto(image,shot>4 && quality==100,body));
            }catch(RuntimeException | OutOfMemoryError failed){notice("Photo unavailable at this size");}
            last=start=0;
        }
        remember();
        if(now-lastGame>1000000000L){checkpoint();lastGame=now;}
        boolean roll=thunder()!=0;
        if(roll || now-soundTick>=95000000L){
            audio.update(now,soundscape(),acoustics(),roll,values);soundTick=now;
        }
        if(scene==0 && now-lastLabel>160000000L){
            int bearing=((int)Math.round(Math.toDegrees(pose(2)))%360+360)%360;
            String[] points={"N","NE","E","SE","S","SW","W","NW"};
            String heading=points[((bearing+22)/45)%8]+"  ·  "+bearing+"°";
            boolean walk=mode(3)==1;
            expedition.poll(walk,journal.here().camp,destination!=null);
            Field.Pin pin=route;
            String guide=pin!=null && pin.body==journal.current && destination==null?
                    pin.guide(pose(0),pose(1),pose(2)):null;
            boolean tabletOpen=reading;
            long sky=tabletOpen?conditions(0):0,forecast=tabletOpen?conditions(30):0;
            modeButton.post(()->{
                if(tabletOpen && reading)atlas.tick(sky,forecast,expedition.current());
                if(guide!=null && !placing){
                    tracker.setText(guide);tracker.setVisibility(View.VISIBLE);
                    tracker.setMaxWidth(Math.max(dp(95),hud.getWidth()/2-dp(70)));
                }else tracker.setVisibility(View.GONE);
                Expedition.Snapshot state=expedition.current();
                boolean alert=state!=null && state.active() && (state.stock[2]<3 || state.f[9]>0);
                String label=alert?"Atlas  •":"Atlas";
                if(!label.contentEquals(tabletButton.getText()))tabletButton.setText(label);
                modeButton.setText(walk?"Walk  ›  Fly":"Fly  ›  Walk");
                compass.setText(heading);
            });
            lastLabel=now;
        }
        if(start==0){start=now;frames=0;timings.clear();}
        timings.add(ms);
        frames++;
        if(!showStats || scene!=0){start=0;frames=0;}
        else if(now-start>1000000000L){
            int metres=clearance();
            String label=metres==0?"ORBIT":metres+" m AGL";
            String message=String.format(Locale.US,"%s   ·   %.1f FPS   ·   %d × %d",label,frames*1e9/(now-start),Math.max(1,(width*quality+50)/100),Math.max(1,(height*quality+50)/100))+"\n"+timings.summary();
            stats.post(()->{if(showStats)stats.setText(message);});
            start=now;frames=0;
        }
        if(lastSave==0)lastSave=now;
        if(now-lastSave>30000000000L){save();lastSave=now;}
    }
    @Override public void onConfigurationChanged(android.content.res.Configuration cfg){
        super.onConfigurationChanged(cfg);
        cancelGestures();options.dismiss();atlas.dismiss();expedition.dismiss();
    }
    @SuppressWarnings("deprecation")
    @Override public void onBackPressed(){
        if(placing){playCommand(16,0,0,null);return;}
        if(hidden){photo(false);return;}
        super.onBackPressed();
    }
    protected void onPause(){
        paused=true;cancelGestures();atlas.dismiss();
        Choreographer.getInstance().removeFrameCallback(scheduler);
        view.onPause();
        last=start=0;
        save();audio.pause();super.onPause();
    }
    protected void onDestroy(){studio.dismiss();if(photoDialog!=null)photoDialog.dismiss();if(pendingPhoto!=null)pendingPhoto.recycle();expedition.dismiss();atlas.dismiss();options.dismiss();audio.release();super.onDestroy();}
    protected void onResume(){
        super.onResume();paused=false;nextFrame=nextPoll=0;lastInteraction=System.nanoTime();audio.resume();
        view.onResume();
        Choreographer.getInstance().postFrameCallback(scheduler);
    }
}
