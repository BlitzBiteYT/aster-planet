package space.aster;

import android.app.AlertDialog;
import android.app.Dialog;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.text.InputFilter;
import android.view.*;
import android.widget.*;
import java.util.Locale;

/** A dismissible sheet. All destinations and names come from immutable recipes. */
final class Atlas {
    private static final int INK=0xff102838, SEA=0xff214457, TEAL=0xff8ef2d5, PALE=0xffeaf6fb, GOLD=0xffffd788;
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
    private final TextView[] tabs=new TextView[3];
    private Journal book;
    private Bitmap globe,region;
    private boolean local;
    private Options options;
    private int x,y;
    Atlas(Main host){this.host=host;}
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
        t.setOnClickListener(v->action.run());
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
    boolean visible(){return sheet!=null && sheet.isShowing();}
    void dismiss(){
        if(prompt!=null)prompt.dismiss();
        if(sheet!=null)sheet.dismiss();
    }
    void show(Journal snapshot,Bitmap bitmap,Bitmap landing,Options opts){
        dismiss();book=snapshot;globe=bitmap;region=landing;options=opts;
        float[] pos=book.here().camera;
        local=pos[3]>12 && Math.abs(pos[0])<.12288 && Math.abs(pos[1])<.06144;
        Journal.Recipe here=book.here().recipe;
        x=here.x;y=here.y;
        sheet=new Dialog(host);sheet.requestWindowFeature(Window.FEATURE_NO_TITLE);
        LinearLayout panel=new LinearLayout(host);
        panel.setOrientation(LinearLayout.VERTICAL);panel.setBackground(bg(INK,22));
        panel.setPadding(dp(12),dp(8),dp(12),dp(10));
        LinearLayout head=row(panel);
        TextView title=text("Atlas   /   "+name(here),19,PALE);
        title.setPadding(dp(5),0,0,0);
        add(head,title,1);head.addView(button("Done",this::dismiss),dp(70),-2);
        LinearLayout nav=row(panel);
        String[] pages={"Map","Explore","Worlds"};
        for(int i=0;i<3;i++){
            final int k=i;
            tabs[i]=button(pages[i],()->page(k));add(nav,tabs[i],1);
        }
        scroll=new ScrollView(host);
        body=new LinearLayout(host);body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body,-1,-2);
        panel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        sheet.setContentView(panel);
        Window window=sheet.getWindow();
        window.setBackgroundDrawableResource(android.R.color.transparent);
        window.setDimAmount(.44f);
        sheet.show();
        View screen=host.getWindow().getDecorView();
        window.setLayout(Math.min(dp(504),screen.getWidth()-dp(18)),Math.min(dp(750),screen.getHeight()-dp(28)));
        page(0);
    }
    private void page(int which){
        body.removeAllViews();
        for(int i=0;i<3;i++){
            tabs[i].setBackground(bg(i==which?TEAL:SEA,13));
            tabs[i].setTextColor(i==which?INK:TEAL);
        }
        if(which==0)places();
        if(which==1)explore();
        if(which==2)worlds();
        scroll.scrollTo(0,0);
    }
    private void go(float[] pose){
        host.goTo(book.current,pose);dismiss();
    }
    private void places(){
        Journal.Visit here=book.here();
        float[] camera=here.camera;
        LinearLayout heading=row(body);
        add(heading,text(local?"Landing region":"Planet",14,TEAL),1);
        add(heading,button(local?"Show planet":"Show region",()->{local=!local;page(0);}),1);

        WorldMap chart=new WorldMap();
        body.addView(chart,-1,-2);
        hint(String.format(Locale.US,"Lat %+.3f°   ·   Lon %+.3f°    /    Tap the map to fly.",
            Math.toDegrees(camera[1]),Math.toDegrees(camera[0])));
        LinearLayout controls=row(body);
        add(controls,button("Save view",this::saveView),1);
        add(controls,button("Return to ground",()->{dismiss();host.backToGround();}),1.35f);
        section("SAVED VIEWS   /   "+here.pins.size());
        if(here.pins.isEmpty())hint("Save a named view to revisit this spot after a flight or restart.");
        for(String pin:here.pins.keySet()){
            LinearLayout line=row(body);
            add(line,button(pin,()->go(here.pins.get(pin))),1);
            TextView del=button("×",()->{
                prompt=new AlertDialog.Builder(host).setTitle("Remove "+pin+"?")
                    .setNegativeButton("Cancel",null).setPositiveButton("Remove",(d,i)->{
                        here.pins.remove(pin);host.bookmark(book.current,pin,null);page(0);
                    }).show();
            });
            del.setContentDescription("Remove "+pin);line.addView(del,dp(48),-2);
        }
    }
    private void saveView(){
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
                dismiss();if(book.current==v.recipe.id())host.playCommand(21,0,0,null);else host.visit(v.recipe);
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
    private final class WorldMap extends View {
        final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG);
        final RectF box=new RectF();
        float tapX,tapY;
        WorldMap(){super(host);setContentDescription("Planet map. Bright arrow marks your position. Gold dots are saved views.");setClickable(true);}
        protected void onMeasure(int w,int h){
            int width=MeasureSpec.getSize(w);setMeasuredDimension(width,width/2);
        }
        private float sx(float[] a){return (float)(getWidth()*(.5+a[0]/(local?.24576:2*Math.PI)));}
        private float sy(float[] a){return (float)(getHeight()*(.5-a[1]/(local?.12288:Math.PI)));}
        protected void onDraw(Canvas c){
            box.set(0,0,getWidth(),getHeight());
            c.drawBitmap(local?region:globe,null,box,p);
            p.setColor(0x42d1f7ff);p.setStrokeWidth(dp(1));
            for(int i=1;i<8;i++)c.drawLine(i*getWidth()/8f,0,i*getWidth()/8f,getHeight(),p);
            for(int i=1;i<4;i++)c.drawLine(0,i*getHeight()/4f,getWidth(),i*getHeight()/4f,p);
            p.setColor(GOLD);
            for(float[] mark:book.here().pins.values())c.drawCircle(sx(mark),sy(mark),dp(4),p);
            if(book.here().founded){
                float[] hall={book.here().hallX,book.here().hallZ};
                p.setColor(TEAL);c.drawCircle(sx(hall),sy(hall),dp(7),p);
                p.setTextSize(dp(13));c.drawText(book.here().camp,sx(hall)+dp(9),sy(hall)-dp(7),p);
            }
            float[] a=book.here().camera;
            c.save();c.translate(sx(a),sy(a));c.rotate((float)Math.toDegrees(a[2]));
            p.setColor(0xcc0b2332);c.drawCircle(0,0,dp(11),p);
            p.setColor(TEAL);p.setStrokeWidth(dp(3));
            c.drawLine(-dp(6),dp(5),0,-dp(7),p);c.drawLine(dp(6),dp(5),0,-dp(7),p);
            c.restore();
        }
        public boolean onTouchEvent(MotionEvent e){
            if(e.getActionMasked()==MotionEvent.ACTION_DOWN){tapX=e.getX();tapY=e.getY();}
            if(e.getActionMasked()==MotionEvent.ACTION_UP && Math.hypot(e.getX()-tapX,e.getY()-tapY)<dp(12))performClick();
            return true;
        }
        public boolean performClick(){
            super.performClick();
            float[] a=book.here().camera.clone();
            a[0]=(float)((tapX/getWidth()-.5)*(local?.24576:2*Math.PI));a[1]=(float)((.5-tapY/getHeight())*(local?.12288:Math.PI));
            a[2]=0;a[3]=local?65:24;a[5]=0;go(a);return true;
        }
    }
}
