package space.aster;

import android.animation.ValueAnimator;
import android.app.AlertDialog;
import android.app.Dialog;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.text.InputFilter;
import android.view.*;
import android.widget.*;

/** Atlas field tablet. All destinations and names come from immutable recipes. */
final class Atlas {
    private static final int INK=0xff091e27, SEA=0xff193b46, TEAL=0xff8ef2d5, PALE=0xffeaf6fb, GOLD=0xffffd788;
    private static final String[] STOPS={"Palm Strand","Western Caldera","Pine Valley","Golden Savanna",
            "Red Mesa","Glacier Lake","Ember Basin","River mouth","Spring lake","Valley from above"};
    private static final String[] FIRST={"An","Ith","Myr","Tir","Sol","Ve","Lun","Ael","Ki","Nim","Uru","Thal","Oph","Zir","Yl","Esh"};
    private static final String[] LAST={"ea","ora","ion","ari","is","ara","eris","une","os","aine","ir","eth","avia","ell","yx","ai"};
    private static final String[] BIOMES={"Palm coast","Fir valley","Gold grasslands","Sunstone","Ice shelf","Basalt","Broadleaf hills","Meadow woods"};
    private final Main host;
    private Dialog sheet;
    private AlertDialog prompt;
    private LinearLayout body;
    private ScrollView scroll;
    private final TextView[] tabs=new TextView[5];
    private Journal book;
    private Bitmap globe,region,inset;
    private boolean loadingInset;
    private PlanetChart activeChart;
    private boolean local;
    private Options options;
    private int x,y;
    Atlas(Main host,FieldLog store){this.host=host;log=store;}
    private static int seed(Journal.Recipe r,int stream){return Main.seed(r.x,r.y,r.slot,r.version,stream);}
    static String name(Journal.Recipe r){
        if(r.id()==0)return "Aster";
        int n=seed(r,4);
        return FIRST[n&15]+LAST[(n>>>4)&15]+((n>>>8)%3==0?"a":"");
    }
    private static String address(Journal.Recipe r){
        return "("+r.x+", "+r.y+")   ·   "+(r.slot+1);
    }
    private int dp(int n){return host.dp(n);}
    private GradientDrawable bg(int color,int radius){
        GradientDrawable g=new GradientDrawable();
        g.setColor(color);g.setCornerRadius(dp(radius));return g;
    }
    private TextView text(String label,int size,int color){
        TextView t=new TextView(host);t.setText(label);t.setTextSize(size);t.setTextColor(color);
        t.setGravity(Gravity.CENTER_VERTICAL);return t;
    }
    private TextView button(String label,Runnable action){
        TextView t=text(label,14,TEAL);
        t.setGravity(Gravity.CENTER);t.setPadding(dp(9),dp(6),dp(9),dp(6));
        t.setMinHeight(dp(48));t.setBackground(bg(SEA,13));
        TabletMotion.feedback(t,dp(13));
        t.setOnClickListener(v->{if(!closing)action.run();});
        return t;
    }
    private LinearLayout row(LinearLayout parent){
        LinearLayout box=new LinearLayout(host);
        box.setGravity(Gravity.CENTER_VERTICAL);parent.addView(box,-1,-2);return box;
    }
    private void add(LinearLayout line,View v,float weight){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,weight);
        lp.setMargins(dp(3),dp(3),dp(3),dp(3));line.addView(v,lp);
    }
    private void section(String s){
        TextView t=text(s,12,TEAL);t.setLetterSpacing(.11f);
        t.setPadding(dp(4),dp(15),0,dp(5));body.addView(t,-1,-2);
    }
    private void hint(String s){
        TextView t=text(s,13,0xffbfd8e0);t.setPadding(dp(5),dp(7),dp(5),dp(7));
        body.addView(t,-1,-2);
    }
    static final int MAP=0,EXPLORE=1,WORLDS=2,HOME=3,SCAN=4,CAMP=5,LOG=6,DEVICE=7,BUILD=8;
    private static final int[] ORDER={HOME,MAP,SCAN,CAMP,LOG};
    private final FieldLog log;
    private TabletFrame frame;
    private TabletMotion.Dock dock;
    private ValueAnimator transition;
    private TextView clock,forecast,report,skyText,selection,stock,light;
    private PlanetChart wallpaper;
    private Bitmap landscape;
    private FrameLayout scenery;
    private int lifetime;
    private long sky,next;
    private int app,serial,accent,section,filter,signalFilter;
    private boolean closing;
    private Expedition.Snapshot camp;
    private Field.Pin pin,cursor,signal,vista;
    private float vistaAngle;
    private int vistaTime;
    private long reading=Field.NONE;
    private boolean awaiting;
    private int generation;

    boolean visible(){return sheet!=null && sheet.isShowing();}
    private void stow(){stow(null);}
    private void stow(Runnable after){
        if(!visible()||closing)return;
        closing=true;
        host.tabletPose(false);
        frame.lift(false,()->{
            dismiss();
            if(after!=null)after.run();
        });
    }
    void dismiss(){
        if(prompt!=null){prompt.dismiss();prompt=null;}
        if(sheet==null)return;
        Dialog old=sheet;sheet=null;serial++;generation++;lifetime++;
        landscape=null;scenery=null;inset=null;loadingInset=false;activeChart=null;
        host.detachCamp();host.tablet(false);old.dismiss();
        if(transition!=null){transition.cancel();transition=null;}
        frame.stop();frame=null;dock=null;closing=false;
        wallpaper=null;body=null;scroll=null;clock=null;book=null;
        java.util.Arrays.fill(tabs,null);
        forecast=report=skyText=selection=stock=light=null;
    }
    void show(Journal snapshot,Bitmap bitmap,Bitmap landing,Options opts,int initial,
              long weather,long prediction,Expedition.Snapshot state){
        dismiss();lifetime++;book=snapshot;globe=bitmap;region=landing;options=opts;
        camp=state;sky=weather;next=prediction;section=initial==BUILD?1:0;filter=0;reading=Field.NONE;
        awaiting=false;signal=vista=null;pin=cursor=log.pin(book.current);
        float[] pos=book.here().camera;
        local=pos[3]>12 && Math.abs(pos[0])<.12288 && Math.abs(pos[1])<.06144;
        Journal.Recipe here=book.here().recipe;x=here.x;y=here.y;
        log.visit(book.current);log.postcard(book.current,globe);
        sheet=new Dialog(host,android.R.style.Theme_Material_NoActionBar_Fullscreen){
            @Override public void onBackPressed(){
                if(frame==null)return;
                if(frame.reversed())frame.flip();
                else if(app==WORLDS||app==EXPLORE||app==DEVICE)page(HOME);
                else stow();
            }
        };
        Window window=sheet.getWindow();
        window.setBackgroundDrawableResource(android.R.color.transparent);
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);
        window.setWindowAnimations(0);
        frame=new TabletFrame(host,host.reducedMotion(),this::stow);
        LinearLayout panel=new LinearLayout(host);panel.setOrientation(LinearLayout.VERTICAL);
        panel.setBackgroundColor(INK);frame.addView(panel,-1,-1);
        LinearLayout head=row(panel);head.setPadding(dp(7),0,dp(4),0);
        TextView brand=button("ATLAS",()->page(DEVICE));brand.setLetterSpacing(.09f);
        brand.setContentDescription("Tablet appearance, motion and game settings");
        brand.setBackgroundColor(INK);brand.setPadding(dp(4),0,dp(4),0);
        brand.setCompoundDrawables(new TabletIcons(5,dp(21),TEAL),null,null,null);
        brand.setCompoundDrawablePadding(dp(5));head.addView(brand,-2,dp(46));
        clock=text("",13,PALE);clock.setGravity(Gravity.CENTER);clock.setMaxLines(1);add(head,clock,1);
        TextView turn=button("",frame::flip);turn.setContentDescription("Flip tablet");
        turn.setCompoundDrawables(new TabletIcons(6,dp(20),PALE),null,null,null);
        turn.setPadding(dp(12),0,dp(12),0);turn.setBackgroundColor(INK);head.addView(turn,dp(44),dp(46));
        TextView close=button("Stow",this::stow);close.setTextSize(13);close.setBackgroundColor(INK);
        head.addView(close,-2,dp(46));
        scroll=new ScrollView(host);
        body=new LinearLayout(host);body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body,-1,-2);
        panel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        dock=new TabletMotion.Dock(host);panel.addView(dock,-1,-2);
        for(int i=0;i<5;i++){
            final int k=ORDER[i];
            TextView t=tabs[i]=button(new String[]{"Home","Map","Scan","Camp","Log"}[i],()->page(k));
            t.setPadding(0,dp(4),0,dp(4));t.setTextSize(12);
            t.setCompoundDrawablePadding(dp(3));
            t.setBackgroundColor(Color.TRANSPARENT);
            dock.addView(t,new LinearLayout.LayoutParams(0,dp(53),1));
        }
        sheet.setContentView(frame);
        // Dialog dispatches Back to onBackPressed only for cancelable windows.
        sheet.setCancelable(true);sheet.setCanceledOnTouchOutside(false);
        host.tablet(true);page(initial==BUILD?CAMP:initial);
        sheet.show();window.setLayout(-1,-1);
        frame.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
        frame.lift(true,null);
        if(android.os.Build.VERSION.SDK_INT>=24 && !host.lowPower() && !log.globe()){
            int request=lifetime;
            host.snapshot(image->{if(request==lifetime && visible())setScene(image);});
        }
    }
    // PixelCopy returns only the game surface. A late frame cannot replace
    // a new world's wallpaper or the user's chosen globe.
    void setScene(Bitmap image){
        landscape=image;
        if(scenery!=null && !log.globe()){
            scenery.invalidate();
            wallpaper.setVisibility(View.GONE);
        }
    }
    private static int tabFor(int page){
        for(int i=1;i<ORDER.length;i++)if(ORDER[i]==page)return i;
        return 0;
    }
    private void page(int which){
        if(sheet==null || closing)return;
        boolean animate=visible() && TabletMotion.enabled(host);
        int target=tabFor(which);
        int direction=Integer.compare(target,tabFor(app));
        if(transition!=null){transition.cancel();transition=null;}
        if(animate && app!=which){
            int dx=direction*dp(22),dy=direction==0?dp(which==HOME?-10:10):0;
            transition=ValueAnimator.ofFloat(1,0);transition.setDuration(205);
            transition.setInterpolator(new android.view.animation.DecelerateInterpolator(1.6f));
            transition.addUpdateListener(a->{
                float t=(float)a.getAnimatedValue();
                body.setTranslationX(dx*t);body.setTranslationY(dy*t);body.setAlpha(1-.64f*t);
            });
            transition.start();
        }else{
            body.setAlpha(1);body.setTranslationX(0);body.setTranslationY(0);
        }
        host.detachCamp();app=which;generation++;activeChart=null;
        accent=TabletFrame.ACCENTS[log.color(book.current,camp.f[1])];
        body.removeAllViews();forecast=report=skyText=selection=stock=light=null;wallpaper=null;scenery=null;
        int margin=which==HOME?0:dp(9);
        body.setPadding(margin,0,margin,dp(8));
        dock.select(target,accent,animate);
        for(int i=0;i<5;i++){
            boolean active=i==target;
            int ink=active?accent:0xffb8cdd1;
            tabs[i].setTextColor(ink);tabs[i].setSelected(active);
            tabs[i].setCompoundDrawables(null,new TabletIcons(i,dp(20),ink),null,null);
        }
        switch(which){
            case HOME:home();break;
            case MAP:places();break;
            case SCAN:scanner();break;
            case CAMP:camp();break;
            case LOG:journal();break;
            case DEVICE:customize();break;
            case EXPLORE:explore();break;
            case WORLDS:worlds();break;
        }
        refresh();scroll.scrollTo(0,0);
    }
    private TextView main(String label,Runnable action){
        TextView v=button(label,action);v.setBackground(bg(accent,13));v.setTextColor(INK);
        v.setTypeface(Typeface.DEFAULT_BOLD);return v;
    }
    private void full(String label,Runnable action){add(row(body),button(label,action),1);}
    private TextView line(String s,int size,int color){
        TextView t=text(s,size,color);t.setPadding(dp(6),dp(6),dp(6),dp(5));body.addView(t,-1,-2);return t;
    }
    private void home(){
        // The content measures the card. A tall phone screenshot must never
        // push the forecast and navigation down by its intrinsic height.
        scenery=new FrameLayout(host){
            final Paint paint=new Paint(Paint.FILTER_BITMAP_FLAG);
            final RectF crop=new RectF();
            protected void dispatchDraw(Canvas canvas){
                if(landscape!=null && wallpaper!=null && wallpaper.getVisibility()==GONE){
                    float w=landscape.getWidth(),h=landscape.getHeight();
                    float scale=Math.max(getWidth()/w,getHeight()/h);
                    float x=(getWidth()-w*scale)/2,y=(getHeight()-h*scale)/2;
                    crop.set(x,y,getWidth()-x,getHeight()-y);
                    canvas.drawBitmap(landscape,null,crop,paint);
                }
                super.dispatchDraw(canvas);
            }
        };
        wallpaper=new PlanetChart(host,book.here(),globe,region,false,true,null,null,null);
        scenery.addView(wallpaper,-1,-1);
        if(landscape!=null)setScene(landscape);
        LinearLayout stack=new LinearLayout(host);stack.setOrientation(LinearLayout.VERTICAL);
        stack.setBackground(new GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                new int[]{0xf3061720,0xae0a1f2b,0x14071a27}));
        stack.setPadding(dp(15),dp(13),dp(8),dp(13));
        TextView label=text(vista==null?"FIELD REPORT":"GOLDEN HOUR",11,GOLD);label.setLetterSpacing(.17f);
        stack.addView(label,-1,-2);
        TextView title=text(name(book.here().recipe),28,PALE);title.setTypeface(Typeface.DEFAULT_BOLD);
        stack.addView(title,-1,-2);
        skyText=text("",14,PALE);stack.addView(skyText,-1,-2);
        light=text("",13,GOLD);stack.addView(light,-1,-2);
        LinearLayout route=row(stack);
        route.setPadding(0,dp(10),0,0);
        if(vista==null){
            TextView golden=main(awaiting&&filter>=8?"Checking the horizon…":"Golden Hour Finder",
                    ()->search(host.currentMinute()<390||host.currentMinute()>=1080?8:9));
            golden.setEnabled(!awaiting);
            route.addView(golden,-2,-2);
        }else{
            route.addView(main("Track ridge",()->track(vista)),-2,-2);
            TextView fly=button("Fly at "+Field.clock(vistaTime),()->{
                float[] p=viewpoint(vista);p[2]=vistaAngle;p[3]=244;p[4]=(vistaTime/1440f+.5f)%1;go(p);
            });
            LinearLayout.LayoutParams pad=new LinearLayout.LayoutParams(-2,-2);
            pad.leftMargin=dp(7);route.addView(fly,pad);
        }
        scenery.addView(stack,-1,-2);
        TextView bookmark=button("",this::saveView);bookmark.setContentDescription("Save current view");
        bookmark.setCompoundDrawables(new TabletIcons(7,dp(20),PALE),null,null,null);
        bookmark.setPadding(dp(14),0,dp(14),0);bookmark.setBackground(bg(0xca071a27,12));
        FrameLayout.LayoutParams corner=new FrameLayout.LayoutParams(dp(48),dp(48),Gravity.END|Gravity.TOP);
        corner.setMargins(0,dp(8),dp(9),0);scenery.addView(bookmark,corner);
        body.addView(scenery,-1,-2);
        LinearLayout links=row(body);
        add(links,button("Explore",()->page(EXPLORE)),1);add(links,button("Worlds",()->page(WORLDS)),1);
        add(links,button("Photo",()->{dismiss();host.photo(true);}),1);
        forecast=line("",13,PALE);
        report=line("",14,accent);
        report.setMinHeight(dp(46));report.setOnClickListener(v->page(camp.active()?CAMP:LOG));
        if(pin!=null)full("Stop tracking   ·   "+pin.label,()->{clear();page(HOME);});
        if(vista!=null)full("Search the other horizon",()->search(vistaTime==389?9:8));
        full("Tablet & settings",()->page(DEVICE));
    }
    private String region(){
        Journal.Recipe r=book.here().recipe;
        if(r.id()==0)return "Sunward Isles";
        if(r.version>=Journal.CUSTOM)return TEMPS[r.version&7];
        return BIOMES[(int)((seed(r,1)&0xffffffffL)%(r.version==1?6:8))];
    }
    private static void updateLabel(TextView view,String value){
        if(!value.contentEquals(view.getText()))view.setText(value);
    }
    private void refresh(){
        int now=host.currentMinute(),kind=(int)(sky&255);
        String weather=Options.SKY[kind];
        String stamp=Field.clock(now);
        if(!stamp.contentEquals(clock.getText()))clock.setText(stamp);
        frame.light(accent,kind,now,host.lowPower());
        if(wallpaper!=null){
            if(wallpaper.getVisibility()==View.VISIBLE)wallpaper.time(now);
            updateLabel(skyText,vista==null?region()+"   ·   "+(byte)(sky>>8)+"°C":vista.label+"   ·   "+range(vista));
            updateLabel(light,(sky>>24)!=0?"In orbit   ·   Clock paused":Field.countdown(now,book.here().recipe.version));
            int later=(int)(next&255);
            boolean warning=later==4||later==8||later==9||later==10;
            forecast.setTextColor(warning?GOLD:PALE);
            updateLabel(forecast,(warning?"⚠  ":"")+"Now   "+weather+"     /     In 30 s   "+Options.SKY[later]);
            updateLabel(report,camp.active()?camp.name+"   ·   "+message()+"   ›":
                book.visits.size()+(book.visits.size()==1?" world":" worlds")+"   ·   Saved views   "+book.here().pins.size()+"   ›");
        }
        if(stock!=null){
            int[] n=camp.stock;
            updateLabel(stock,n[0]+" wood  ·  "+n[1]+" stone  ·  "+n[2]+" food  ·  "+n[3]+" iron\n"+
                n[4]+(n[4]==1?" crystal":" crystals")+"  ·  "+n[5]+" herbs  ·  "+n[6]+" rare ore");
        }
    }
    private String message(){
        if(camp.stock[2]<3)return "Low food. Scan for berries";
        if(camp.f[9]>0)return camp.f[9]+" available for work";
        if(camp.f[8]>=camp.f[10] && camp.f[8]>0)return "All beds occupied";
        return Expedition.GOAL[camp.f[11]];
    }
    void tick(long weather,long prediction,Expedition.Snapshot s){
        if(!visible()||closing||s==null)return;
        Expedition.Snapshot previous=camp;camp=s;sky=weather;next=prediction;
        if(s.travel||s.active()&&s.f[13]>=0){dismiss();return;}
        if(previous.jobs!=null && s.jobs!=null){
            for(int i=0;i<Math.min(previous.jobs.length,s.jobs.length);i++){
                if(previous.jobs[i][4]<100 && s.jobs[i][4]==100){
                    host.notice(Expedition.finished(s.jobs[i][0]));break;
                }
            }
        }
        if(app==CAMP && (!java.util.Arrays.deepEquals(previous.jobs,s.jobs)||
                previous.walk!=s.walk||previous.inspect!=s.inspect||previous.f[7]!=s.f[7]||
                previous.f[3]!=s.f[3]||previous.f[2]!=s.f[2]||previous.f[8]!=s.f[8]||
                previous.f[1]!=s.f[1]||!java.util.Arrays.equals(previous.locks,s.locks)||
                !java.util.Arrays.equals(previous.income,s.income))){
            int y=scroll.getScrollY();ScrollView active=scroll;page(CAMP);
            active.post(()->{if(active==scroll && app==CAMP)active.scrollTo(0,y);});
        }else refresh();
    }
    private void customize(){
        section("TABLET FINISH");
        String[] labels={"Banner","Jade","Ember","Iris"};
        for(int i=-1;i<3;i++){
            int k=i;
            full(labels[k+1]+(log.prefs.getInt(log.key(book.current)+"color",-1)==k?"  ✓":""),
                ()->{log.prefs.edit().putInt(log.key(book.current)+"color",k).apply();page(DEVICE);});
        }
        full("Home screen   ·   "+(log.globe()?"Planet globe":"Landscape"),()->{
            log.prefs.edit().putBoolean("globe",!log.globe()).apply();page(DEVICE);
        });
        full("Reduce motion   ·   "+(log.reduced()?"On":"Off"),()->{
            log.prefs.edit().putBoolean("reduce",!log.reduced()).apply();
            frame.reduce(host.reducedMotion());page(DEVICE);
        });
        hint("Pull down on the header to stow. The landscape updates on next open. Light and battery saver use the globe.");
        full("Graphics, controls & sound",()->{dismiss();host.settingsPanel();});
    }
    private void go(float[] pose){
        long id=book.current;stow(()->host.goTo(id,pose));
    }
    private String range(Field.Pin p){
        float[] a=book.here().camera;
        return Field.range(a[0],a[1],p.x,p.z);
    }
    private void track(Field.Pin p){
        host.track(book.current,p);pin=p;stow();
    }
    private void clear(){host.track(book.current,null);pin=null;cursor=null;}
    private float[] viewpoint(Field.Pin p){
        float[] a=book.here().camera.clone();
        a[0]=p.x;a[1]=p.z;a[2]=0;a[3]=local?65:24;a[5]=0;return a;
    }
    private void places(){
        Journal.Visit here=book.here();
        java.util.List<Field.Pin> marks=new java.util.ArrayList<>();
        for(String name:here.pins.keySet()){
            float[] a=here.pins.get(name);
            marks.add(new Field.Pin(book.current,a[0],a[1],name));
        }
        if(here.founded)marks.add(new Field.Pin(book.current,here.hallX,here.hallZ,here.camp));
        if(signal!=null)marks.add(signal);
        if(vista!=null)marks.add(vista);
        if(pin!=null)marks.add(pin);
        PlanetChart chart=new PlanetChart(host,here,globe,region,local,false,marks,cursor,p->{
            cursor=p;selection.setText(p.label+"   ·   "+range(p));
        });
        if(local){
            activeChart=chart;
            if(inset!=null)chart.detail(inset);
            else if(!loadingInset && !host.lowPower()){
                int request=lifetime;
                loadingInset=true;
                host.localChart(book.current,tile->{
                    if(request!=lifetime)return;
                    inset=tile;loadingInset=false;
                    if(activeChart!=null)activeChart.detail(tile);
                });
            }
        }
        // Keep a scrollable strip beside the chart, even in short landscape windows.
        LinearLayout map=row(body);
        int height=Math.max(dp(144),Math.min(dp(300),host.getResources().getDisplayMetrics().heightPixels/3));
        FrameLayout viewport=new FrameLayout(host);viewport.addView(chart,-1,-1);
        TextView center=button("",chart::center);center.setContentDescription("Recenter on player");
        center.setCompoundDrawables(new TabletIcons(8,dp(22),PALE),null,null,null);
        center.setBackground(bg(0xb7071a27,13));center.setPadding(dp(13),0,dp(13),0);
        viewport.addView(center,new FrameLayout.LayoutParams(dp(48),dp(48),Gravity.END|Gravity.BOTTOM));
        map.addView(viewport,new LinearLayout.LayoutParams(0,height,1));
        LinearLayout rail=new LinearLayout(host);rail.setOrientation(LinearLayout.VERTICAL);
        map.addView(rail,dp(64),-2);
        TextView plus=button("+",()->chart.scale(1.7f));plus.setContentDescription("Zoom in");
        TextView minus=button("−",()->chart.scale(.6f));minus.setContentDescription("Zoom out");
        TextView change=button(local?"Globe":"Local",()->{local=!local;page(MAP);});
        change.setTextSize(13);change.setPadding(0,0,0,0);
        rail.addView(change,-1,dp(48));rail.addView(plus,-1,dp(48));rail.addView(minus,-1,dp(48));
        selection=line(cursor==null?"Drag to pan. Tap a destination.":cursor.label+"   ·   "+range(cursor),14,GOLD);
        LinearLayout guide=row(body);
        add(guide,main("Track",()->{if(cursor!=null)track(cursor);else host.notice("Tap a point on the map");}),1);
        add(guide,button("Fly here",()->{if(cursor!=null)go(viewpoint(cursor));else host.notice("Tap a point on the map");}),1);
        add(guide,button("Worlds",()->page(WORLDS)),1);
        if(pin!=null)full("Clear route   ·   "+pin.label,()->{clear();page(MAP);});
        hint((local?"Landing region, north up. ":"Rotate the globe or pinch to zoom. ")+"Gold marks a view or signal. Your hall is mint. Bearings show a direct line, including over water.");
        LinearLayout controls=row(body);
        add(controls,button("Save view",this::saveView),1);
        add(controls,button("Return to ground",()->{dismiss();host.backToGround();}),1.35f);
        section("SAVED VIEWS   /   "+here.pins.size());
        if(here.pins.isEmpty())hint("Save a named view to revisit this spot after a flight or restart.");
        for(String key:here.pins.keySet()){
            LinearLayout line=row(body);float[] a=here.pins.get(key);
            add(line,button(key,()->go(a)),1);
            line.addView(button("Track",()->track(new Field.Pin(book.current,a[0],a[1],key))),-2,dp(48));
            TextView del=button("×",()->{
                prompt=new AlertDialog.Builder(host).setTitle("Remove "+key+"?")
                    .setNegativeButton("Cancel",null).setPositiveButton("Remove",(d,i)->{
                        here.pins.remove(key);host.bookmark(book.current,key,null);page(MAP);
                    }).show();
            });
            del.setEnabled(!book.readOnly);
            del.setContentDescription("Remove "+key);line.addView(del,dp(48),-2);
        }
    }
    private void search(int k){
        filter=k;awaiting=true;
        if(k<8){reading=Field.NONE;signal=null;page(SCAN);}else{vista=null;page(HOME);}
        host.search(book.current,k,++serial);
    }
    void result(long id,int k,int token,long data){
        if(!visible()||id!=book.current||token!=serial||closing)return;
        awaiting=false;
        if(data==Field.NONE){
            host.notice((sky>>24)!=0?"Descend to survey the surface":k>=8?"No dry ridge nearby":"No nearby signal");
        }else if(k>=8){
            vista=new Field.Pin(id,Field.x(data),Field.z(data),k==8?"Sunrise ridge":"Sunset ridge");
            vistaTime=k==8?389:1051;vistaAngle=(float)Math.toRadians(Field.kind(data)*3%360);
        }else{
            reading=data;signalFilter=k;
            int kind=Field.kind(data);
            log.record(id,kind);signal=new Field.Pin(id,Field.x(data),Field.z(data),Field.KINDS[kind]);
        }
        if((k>=8 && app==HOME)||(k<8 && app==SCAN))page(app);
    }
    private void scanner(){
        LinearLayout target=row(body);
        final float[] a=book.here().camera;
        int reach=signalFilter==4?400:(camp.f[7]&2)!=0?150:80;
        Radar scope=new Radar(host,accent,signal,a,reach,awaiting && filter<8);
        target.addView(scope,dp(96),dp(96));
        add(target,text(awaiting && filter<8?"Scanning…":signal==null?"Select a signal":"Detected   /   "+signal.label+"\n"+range(signal),15,accent),1);
        if(signal!=null){
            LinearLayout next=row(body);
            add(next,main("Track",()->track(signal)),1);
            add(next,button("Map",()->{cursor=signal;page(MAP);}),1);
            if(camp.active()&&camp.walk){
                int channel=signalFilter;
                add(next,button("Face it",()->{dismiss();host.playCommand(6,channel,0,null);host.playCommand(26,0,0,null);}),1);
            }
            hint(Field.NOTES[Field.kind(reading)]);
        }
        String[] options={"Wood","Stone","Food","Salvage","Wildlife","Dry plot","Cache"};
        LinearLayout pair=null;
        for(int i=0;i<options.length;i++){
            if(i%2==0)pair=row(body);
            int k=i+1;
            TextView t=button(options[i],()->search(k));
            if((awaiting&&filter==k) || (signal!=null && signalFilter==k)){
                t.setBackground(bg(accent,13));t.setTextColor(INK);
            }
            if(!camp.active() && (k==4||k==5||k==7)){t.setEnabled(false);t.setTextColor(0xff93a2a8);}
            add(pair,t,1);
        }
        add(pair,button("Field guide",()->page(LOG)),1);
        if(!camp.active())full("Start expedition for sites and wildlife",()->{dismiss();host.startCamp();});
        else full("Clear signal",()->{signal=null;clear();host.playCommand(27,0,0,null);page(SCAN);});
    }
    private void camp(){
        if(!camp.active()){
            line("Start an expedition",21,PALE);
            hint("Name a camp to gather materials, build your hall and recruit residents here.");
            add(row(body),main("Name your camp",()->{dismiss();host.startCamp();}),1);
            full("Browse settlements",()->page(WORLDS));return;
        }
        line(camp.name+"   /   "+Expedition.TIER[camp.f[11]],17,PALE);
        stock=line("",12,GOLD);
        LinearLayout tabs=row(body);
        String[] actions={"Camp","Build","Supplies","Crew"};
        for(int i=0;i<4;i++){
            int n=i;TextView tab=button(actions[i],()->{section=n;page(CAMP);});
            tab.setPadding(0,0,0,0);tab.setTextSize(12);
            if(i==section){tab.setBackground(bg(accent,11));tab.setTextColor(INK);}
            add(tabs,tab,i==2?1.27f:1);
        }
        if(section==0){
            if(camp.stock[2]<3)full("Low food   ·   Find berries",()->search(3));
            if(camp.f[9]>0)full(camp.f[9]+" idle   ·   Assign crew",()->{section=3;page(CAMP);});
            if(book.here().founded)full("Track hall",()->track(new Field.Pin(book.current,book.here().hallX,book.here().hallZ,camp.name)));
        }
        host.campPanel(section,body);
    }
    private void journal(){
        long id=book.current;String k=log.key(id);
        int bits=log.known(id)|camp.f[29];
        line("Field log   /   "+name(book.here().recipe),20,PALE);
        hint(log.date(id)+"    ·    "+region()+"    ·    "+address(book.here().recipe));
        String note=log.prefs.getString(k+"note","");
        if(!note.isEmpty())line(note,15,PALE);
        LinearLayout links=row(body);
        add(links,button(note.isEmpty()?"Add note":"Edit note",()->{
            EditText input=new EditText(host);input.setText(note);input.setMinLines(2);input.setMaxLines(6);
            input.setFilters(new InputFilter[]{new InputFilter.LengthFilter(800)});
            prompt=new AlertDialog.Builder(host).setTitle("Field notes").setView(input)
                .setNegativeButton("Cancel",null).setPositiveButton("Save",(d,i)->{
                    log.prefs.edit().putString(k+"note",input.getText().toString().trim()).apply();page(LOG);
                }).show();
        }),1);
        add(links,button("Views  ·  "+book.here().pins.size(),()->page(MAP)),1);
        section("MILESTONES");
        hint((book.visits.size()>1?"◆":"◇")+"  Visit another world     "+(bits!=0?"◆":"◇")+"  First signal\n"+
                (book.here().founded?"◆":"◇")+"  Found a hall     "+((bits&(1<<10))!=0?"◆":"◇")+"  Spot grazers");
        section("FIELD GUIDE   /   "+Integer.bitCount(bits)+(Integer.bitCount(bits)==1?" signal":" signals"));
        if(bits==0)full("Scan your surroundings",()->page(SCAN));
        for(int i=0;i<Field.KINDS.length;i++)if((bits&(1<<i))!=0){
            line(Field.KINDS[i],15,accent);hint(Field.NOTES[i]);
        }
        section("PHOTOS");
        full("Open Photo",()->{dismiss();host.photo(true);});
        hint("Recent exports from this planet. Full PNGs stay where you saved them.");
        int last=log.prefs.getInt("shutter",0);
        for(int j=0;j<12;j++){
            int i=(last+11-j)%12;
            if(log.prefs.getLong("body."+i,-1)==id)picture("exposure."+i,156,"Saved exposure");
        }
        section("PASSPORT   /   "+book.visits.size()+(book.visits.size()==1?" world":" worlds"));
        java.util.ArrayList<Journal.Visit> recent=new java.util.ArrayList<>(book.visits.values());
        java.util.Collections.reverse(recent);
        int count=0;
        for(Journal.Visit v:recent){
            if(++count>12)break;
            long other=v.recipe.id();
            picture("planet."+log.key(other)+"jpg",88,name(v.recipe));
            full(name(v.recipe)+"   ·   "+log.date(other)+(other==id?"   /   Here":"   ›"),()->{
                if(other==id)page(MAP);else visit(v.recipe);
            });
        }
        full("All discoveries",()->page(WORLDS));
    }
    private void picture(String file,int height,String label){
        ImageView image=new ImageView(host);image.setContentDescription(label);
        image.setScaleType(ImageView.ScaleType.FIT_CENTER);image.setVisibility(View.GONE);
        body.addView(image,-1,dp(height));int request=generation;
        log.load(file,bitmap->{if(request==generation){image.setImageBitmap(bitmap);image.setVisibility(View.VISIBLE);}});
    }
    private void saveView(){
        if(book.readOnly){host.notice("Saving disabled for this atlas");return;}
        EditText entry=new EditText(host);entry.setSingleLine();
        entry.setFilters(new InputFilter[]{new InputFilter.LengthFilter(48)});
        entry.setHint("Name this view");
        prompt=new AlertDialog.Builder(host).setTitle("Save view on "+name(book.here().recipe))
            .setView(entry).setNegativeButton("Cancel",null).setPositiveButton("Save",null).show();
        prompt.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String key=entry.getText().toString().trim();
            if(key.isEmpty()){entry.setError("Enter a name");return;}
            if(book.here().pins.containsKey(key)){entry.setError("Choose a different name");return;}
            if(book.here().pins.size()>=512){entry.setError("Remove a view first");return;}
            float[] saved=book.here().camera.clone();
            host.bookmark(book.current,key,saved);book.here().pins.put(key,saved);
            prompt.dismiss();page(0);
        });
    }
    private void shortcut(LinearLayout r,String title,int code){
        add(r,button(title,()->{dismiss();host.jump(code);}),1);
    }
    private void explore(){
        section("CAMERA");
        LinearLayout camera=row(body);
        shortcut(camera,"Orbit",1);shortcut(camera,"Landing",6);
        add(camera,button("Photo",()->{dismiss();host.photo(true);}),1);
        LinearLayout film=row(body);
        add(film,button("Find a vista",()->{dismiss();host.findVista();}),1);
        add(film,button("Cinematic flight",()->{dismiss();host.glide();}),1);
        hint("Drag sideways to turn and vertically to travel. Pinch out of walking to fly. In Photo mode tap once to restore controls.");
        section("LIGHT AND WEATHER");
        LinearLayout sun=row(body);
        shortcut(sun,"Sunrise",16);shortcut(sun,"Day",2);shortcut(sun,"Sunset",3);
        LinearLayout night=row(body);
        shortcut(night,"Twilight",4);shortcut(night,"Night",5);
        TextView weather=button("Sky  ·  "+options.skyName()+"  ›",()->{});
        weather.setOnClickListener(v->{options.cycle();weather.setText("Sky  ·  "+options.skyName()+"  ›");});
        add(row(body),weather,1);
        if(book.current==0){
            section("ASTER   /   TOUR AND RIVER");
            for(int i=0;i<STOPS.length;i+=2){
                LinearLayout pair=row(body);
                shortcut(pair,STOPS[i],6+i);shortcut(pair,STOPS[i+1],7+i);
            }
        }else hint("Travel to Aster for the original tour and river route.");
    }
    private void shift(int a,int b){
        x=Math.max(-8388608,Math.min(8388607,x+a));
        y=Math.max(-8388608,Math.min(8388607,y+b));page(2);
    }
    private void visit(Journal.Recipe recipe){dismiss();host.visit(recipe);}
    private static final String[] TEMPS={"Random","Frozen","Cold","Temperate","Warm","Hot","Extreme"};
    private void design(){
        ScrollView scroll=new ScrollView(host);
        LinearLayout panel=new LinearLayout(host);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(20),dp(6),dp(20),dp(6));
        scroll.addView(panel);
        String[] labels={"Temperature","Terrain","Vegetation","Ocean coverage","Atmosphere","Day length","Weather"};
        String[][] options={TEMPS,{"Random","Plains","Rolling","Mountainous"},
            {"Native","Sparse","Normal","Dense"},{"Natural","Low","Medium","High"},
            {"Native","Thin","Normal","Thick"},{"6 minutes","15 minutes","30 minutes","60 minutes"},
            {"Dynamic","Clear","Overcast","Stormy"}};
        int[] values=new int[labels.length];
        for(int i=0;i<labels.length;i++){
            final int k=i;
            LinearLayout line=row(panel);
            add(line,button(labels[i]+"   ·   "+options[i][0]+"   ›",()->{
                values[k]=(values[k]+1)%options[k].length;
                ((TextView)line.getChildAt(0)).setText(labels[k]+"   ·   "+options[k][values[k]]+"   ›");
            }),1);
        }
        EditText seed=new EditText(host);
        seed.setSingleLine();seed.setHint("Number seed · blank for random");
        seed.setInputType(android.text.InputType.TYPE_CLASS_NUMBER|android.text.InputType.TYPE_NUMBER_FLAG_SIGNED);
        panel.addView(seed);
        TextView note=new TextView(host);
        note.setText("Tap a row to cycle. Each seed has one address. Choose Auto sky to follow local weather.");
        panel.addView(note);
        prompt=new AlertDialog.Builder(host).setTitle("Design a planet").setView(scroll)
            .setNeutralButton("Surprise me",(d,i)->visit(book.fresh(new java.util.Random())))
            .setNegativeButton("Cancel",null).setPositiveButton("Generate",null).show();
        prompt.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String input=seed.getText().toString().trim();
            try{
                long key=input.isEmpty()?new java.util.Random().nextInt(1000000000):Long.parseLong(input);
                Journal.Recipe r=Journal.design(key,values);
                Journal.Visit known=book.visits.get(r.id());
                if(known!=null && known.recipe.version!=r.version){
                    seed.setError("Address already discovered. Choose another seed.");return;
                }
                android.widget.Toast.makeText(host,"Seed "+key,android.widget.Toast.LENGTH_LONG).show();
                visit(r);
            }catch(NumberFormatException e){seed.setError("Enter an integer");}
        });
    }
    private void worlds(){
        LinearLayout routes=row(body);
        add(routes,button("New planet",()->visit(book.fresh(new java.util.Random()))),1);
        if(book.current!=0)add(routes,button("Visit Aster",()->visit(Journal.HOME)),1);
        if(!book.readOnly)add(row(body),button("Design a planet   ›",this::design),1);
        hint("An expedition resumes on launch. Choose New planet to explore another world.");
        for(Journal.Visit v:book.visits.values()){
            if(v.game.length==0)continue;
            add(row(body),button("◆  "+v.camp+"   /   "+name(v.recipe),()->{
                if(book.current==v.recipe.id()){
                    dismiss();host.playCommand(21,0,0,null);
                }else visit(v.recipe);
            }),1);
        }
        int signature=Main.seed(x,y,0,2,6);
        String light=new String[]{"Jade","Amber","Violet","Ice"}[signature&3];
        section("SYSTEM    "+x+"  /  "+y+"    ·    "+light+" star");
        LinearLayout directions=row(body);
        add(directions,button("← X",()->shift(-1,0)),1);
        add(directions,button("X →",()->shift(1,0)),1);
        add(directions,button("↓ Y",()->shift(0,-1)),1);
        add(directions,button("Y ↑",()->shift(0,1)),1);
        for(int i=0;i<4;i++){
            Journal.Recipe candidate=new Journal.Recipe(x,y,i,Journal.VERSION);
            Journal.Visit visit=book.visits.get(candidate.id());
            Journal.Recipe r=visit==null?candidate:visit.recipe;
            String region=r.id()==0?"Sunward Isles":r.version>=Journal.CUSTOM?TEMPS[r.version&7]:BIOMES[(int)((seed(r,1)&0xffffffffL)%(r.version==1?6:8))];
            TextView b=button((i+1)+"   "+name(r)+"    ·    "+region+
                (r.id()==book.current?"     Here":visit==null?"     ›":"     ◆"),()->visit(r));
            if(book.current==r.id()){b.setTextColor(GOLD);b.setEnabled(false);}
            add(row(body),b,1);
        }
        hint("Choose a world to travel. ◆ marks a discovery. Your last position and saved views stay on each planet.");
        section("DISCOVERIES");
        java.util.ArrayList<Journal.Visit> recent=new java.util.ArrayList<>(book.visits.values());
        java.util.Collections.reverse(recent);
        for(Journal.Visit v:recent){
            Journal.Recipe r=v.recipe;
            add(row(body),button(name(r)+(r.version>=Journal.CUSTOM?" · "+TEMPS[r.version&7]:"")+"    "+address(r)+"    ·    "+v.pins.size()+" saved",
                ()->{if(book.current==r.id())page(0);else visit(r);}),1);
        }
    }
}
