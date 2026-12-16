package space.aster;

import android.app.AlertDialog;
import android.app.Dialog;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.text.InputFilter;
import android.view.*;
import android.widget.*;
import java.util.Locale;

/** UI owns gestures and presentation. Only poll and controls run on the GL thread. */
final class Expedition {
    private static final int INK=0xff102838,SEA=0xe6224658,MINT=0xff8cf2d3,
        GOLD=0xffffd788,WHITE=0xffeefaff,SOFT=0xffb6d5e5,RED=0xffff9287;
    private static final String[] LOT={"Founding hall","House","Farm","Lumber mill","Road","Bridge","Dock",
        "Tent","Storehouse","Campfire","Stairs","Tunnel","Market","Workshop","Factory",
        "University","Hospital","Government hall","Monument","Spaceport"};
    private static final String[] OUTPUT={"Stone","Food","Food + herbs","Wood","Food","Food","Trade",
        "Food","Stone","Food","Food","Food","Trade","Stone + iron","Iron + rare ore",
        "Crystals","Herbs","Food","Crystals","Food"};
    private static final String[] TARGET={"Tree","Rock","Bush","Iron","Crystal","Herb","Rare ore",
        "Crystal cave","Ruins","Lost village","Grazers","Dry plot","Supply cache"};
    private static final String[] ITEM={"wood","stone","food","iron","crystals","herbs","rare ore"};
    private static final String[] TIER={"Expedition","Camp","Village","Town","City","Capital","Planetary"};
    private static final String[] GOAL={
        "Place your free hall on dry ground. Tap the landscape to move it.",
        "Build a house, farm and windmill. Recruit five people and assign their jobs.",
        "Build a market and workshop. Connect them to the hall with roads for double output.",
        "Build a factory, university and hospital. A workshop produces iron.",
        "Raise a government hall and a monument. Assign factory and university workers first.",
        "Build a spaceport with rare ore and crystals.",
        "Your spaceport is open. Find another planet in Atlas and start a new outpost."};
    private static final String[] ERR={"Ready","Move within 4 m of a resource or site","Already equipped",
        "More supplies needed","One hall per world","Place your free hall first","Reach the next settlement tier",
        "Move closer to the plot or landing region","Stay within 320 m of your hall","Choose dry ground",
        "A dock must span the waterline","Ground too steep","Move the plot away from your feet","Occupied plot",
        "Leave room for a doorway","Nothing to undo","Build more housing first","Unavailable","Local limit reached",
        "Land before jumping","Rest to recover stamina","No match nearby","Already full","No idle workers",
        "All three jobs are filled","No more upgrades","No clear landing found","Switch to Walk first",
        "Anchor a bridge on land","Assign a worker to this site first","Herd already surveyed","Select a valid action"};
    static String feedback(int op,int result,int arg){
        if(result>=40){
            int k=result-40;
            if(k==10)return "Grazers recorded  ·  food and crystal recovered";
            return TARGET[k]+"  ·  "+new String[]{"Wood","Stone + iron","Food + herbs","","","","",
                "Crystals, ore and iron","Relic salvage","Settlement salvage","","","Landing supplies"}[k]+" collected";
        }
        if(result!=0)return result>0 && result<ERR.length?ERR[result]:"Could not complete action";
        switch(op){
            case 1:return "Open Camp for supplies and crew. Build a free hall to begin.";
            case 7:return arg==3?"Three rations prepared":"Equipment fitted";
            case 15:return "Construction started";
            case 17:return "Last plot removed  ·  materials returned";
            case 18:return "Crew member recruited";
            case 20:return "Upgrade started";
            default:return null;
        }
    }
    private final Main host;
    private FrameLayout overlay,foot,build;
    private TextView menu,run,aim,status,grid,place;
    private Stick stick;
    private volatile int axis,cursor;
    private int sent;
    boolean moving(){return axis!=0;}

    private boolean placing;
    private Dialog sheet;
    private AlertDialog prompt;
    private LinearLayout body;
    private ScrollView scroll;
    private TextView title,summary;
    private Snapshot state;
    private int page;
    private static final String[] PAGES={"Camp","Build","Supplies","Crew","Survey"};
    static final class Snapshot {
        String name;
        boolean walk,travel,inspect;
        int quarterTurns;
        final int[] f=new int[30],stock=new int[7],locks=new int[20];
        int[][] jobs;
        boolean active(){return f[0]!=0;}
        String buildStatus(){
            return LOT[f[13]]+"    /    "+(f[14]==0?"Ready":ERR[f[14]])+
                "\nTap or drag to move   ·   base +"+(f[16]*25)+" cm   ·   "+(quarterTurns*90)+"°";
        }
    }
    Expedition(Main h){host=h;}
    private static int q(int field,int index){return Main.play(0,field,index);}
    private static final String[] costs=new String[LOT.length];
    void poll(boolean walk,String name,boolean travel){
        Snapshot s=new Snapshot();s.walk=walk;s.name=name;s.travel=travel;
        if(q(0,0)==1){
            s.inspect=q(50,0)==1;
            for(int i=0;i<s.f.length;i++)s.f[i]=q(i,0);
            if(s.f[13]>=0)s.quarterTurns=q(47,0);
            for(int i=0;i<7;i++)s.stock[i]=q(22,i);
            for(int i=0;i<LOT.length;i++){
                s.locks[i]=q(37,i);
                if(costs[i]==null){
                    StringBuilder line=new StringBuilder();
                    for(int j=0;j<7;j++){
                        int n=q(30+j,i);
                        if(n!=0)line.append(n).append(" ").append(ITEM[j]).append("  ");
                    }
                    costs[i]=i==0?"Free":line.toString().trim();
                }
            }
            s.jobs=new int[s.f[12]][6];
            for(int i=0;i<s.jobs.length;i++)for(int j=0;j<6;j++)s.jobs[i][j]=q(23+j,i);
        }
        host.runOnUiThread(()->update(s));
    }
    void controls(boolean live){
        int a=live?axis:0;
        Main.play(3,(short)(a>>16),(short)a);
        int point=cursor;
        if(point!=sent && point!=0 && live){Main.play(11,(short)(point>>16),(short)point);sent=point;}
        if(point==0)sent=0;
    }
    void aim(int x,int y){cursor=(x<<16)|((y==0 && x==0?1:y)&65535);}
    void stop(){axis=cursor=0;if(stick!=null)stick.reset();}
    void resetWorld(){axis=cursor=sent=0;host.runOnUiThread(this::stop);}
    private void act(int op,int a,int b){host.playCommand(op,a,b,null);}
    private void action(int op){
        if(op==15 && cursor!=0){
            int target=cursor;cursor=0;
            act(11,(short)(target>>16),(short)target);
        }
        act(op,0,0);
    }
    private int dp(int n){return host.dp(n);}
    private GradientDrawable bg(int color,int radius){
        GradientDrawable g=new GradientDrawable();g.setColor(color);g.setCornerRadius(dp(radius));
        g.setStroke(dp(1),0x3373f0dc);return g;
    }
    private TextView text(String label,int size,int color){
        TextView v=new TextView(host);v.setText(label);v.setTextColor(color);v.setTextSize(size);
        v.setGravity(Gravity.CENTER);v.setPadding(dp(5),dp(5),dp(5),dp(5));return v;
    }
    private TextView button(String label,Runnable click){
        TextView v=text(label,13,MINT);v.setBackground(bg(SEA,16));v.setMinHeight(dp(46));
        v.setOnClickListener(view->click.run());return v;
    }
    private void attach(FrameLayout parent,View view,int gravity,int x,int y,int w,int h){
        FrameLayout.LayoutParams box=new FrameLayout.LayoutParams(w<0?w:dp(w),h<0?h:dp(h),gravity);
        box.setMargins(dp(x),dp(y),dp(x),dp(y));parent.addView(view,box);
    }
    private TextView pad(FrameLayout parent,String text,int side,int x,int y,int w,Runnable click){
        TextView b=button(text,click);attach(parent,b,side|Gravity.BOTTOM,x,y,w,48);return b;
    }
    private LinearLayout row(LinearLayout parent){
        LinearLayout line=new LinearLayout(host);line.setGravity(Gravity.CENTER);
        if(parent!=null)parent.addView(line,-1,-2);return line;
    }
    private void add(LinearLayout row,View b,float weight){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,weight);
        lp.setMargins(dp(2),dp(3),dp(2),dp(3));row.addView(b,lp);
    }
    void install(FrameLayout hud){
        overlay=new FrameLayout(host);hud.addView(overlay,-1,-1);
        foot=new FrameLayout(host);overlay.addView(foot,-1,-1);foot.setVisibility(View.GONE);
        build=new FrameLayout(host);overlay.addView(build,-1,-1);build.setVisibility(View.GONE);
        menu=button("Expedition",()->{if(state==null)return;if(state.active())open(0);else name();});
        attach(overlay,menu,Gravity.TOP|Gravity.CENTER_HORIZONTAL,0,12,106,48);
        stick=new Stick();attach(foot,stick,Gravity.START|Gravity.BOTTOM,9,71,110,110);
        run=pad(foot,"Sprint",Gravity.END,84,71,66,()->action(25));
        pad(foot,"Jump",Gravity.END,10,71,68,()->action(4));
        pad(foot,"Gather",Gravity.END,10,125,68,()->action(5));
        pad(foot,"Scan",Gravity.END,84,125,66,()->open(4));
        pad(foot,"Build",Gravity.CENTER_HORIZONTAL,0,14,86,()->open(1));
        aim=button("",()->action(26));aim.setTextSize(12);
        attach(foot,aim,Gravity.TOP|Gravity.CENTER_HORIZONTAL,0,64,-2,43);
        aim.setVisibility(View.GONE);
        status=text("",15,MINT);status.setBackground(bg(0xea102838,16));
        attach(build,status,Gravity.TOP|Gravity.CENTER_HORIZONTAL,8,9,-1,54);
        LinearLayout bar=row(null);
        add(bar,button("Exit",()->action(16)),1);
        add(bar,button("Turn",()->action(12)),1);
        grid=button("Grid",()->action(13));add(bar,grid,1);
        add(bar,button("View",()->action(23)),1);
        place=button("Place",()->action(15));add(bar,place,1.4f);
        attach(build,bar,Gravity.BOTTOM,6,5,-1,-2);
        pad(build,"Raise",Gravity.END,9,66,66,()->act(14,1,0));
        pad(build,"Lower",Gravity.START,9,66,66,()->act(14,-1,0));
    }
    private void update(Snapshot s){
        if(host.isDestroyed())return;
        Snapshot old=state;state=s;
        boolean now=s.active() && s.f[13]>=0 && !s.travel;
        if(now!=placing){placing=now;host.buildHud(now);}
        menu.setText(s.active()?"Camp":"Expedition");
        menu.setVisibility(now||s.travel?View.GONE:View.VISIBLE);
        foot.setVisibility(!now && s.active() && s.walk && !s.travel?View.VISIBLE:View.GONE);
        build.setVisibility(now?View.VISIBLE:View.GONE);
        if(!s.walk || s.travel)stop();
        int[] f=s.f;
        if(now){
            status.setText(s.buildStatus());
            status.setTextColor(f[14]==0?MINT:RED);place.setEnabled(f[14]==0);
            place.setTextColor(f[14]==0?GOLD:SOFT);grid.setText(f[15]==1?"Grid ✓":"Free");
        }
        if(s.active()){
            run.setText(f[18]==1?"Run ✓":"Sprint");
            String vitals=f[3]==1?f[4]+"% energy   "+f[5]+"% food   "+f[6]+"°C":f[17]==1?"Swimming":"";
            String target=f[19]<0?"":TARGET[f[19]]+"   "+f[20]+" m   ·   "+f[21]+"°   ›";
            aim.setText(target+(vitals.isEmpty()||target.isEmpty()?"":"\n")+vitals);
            aim.setVisibility(target.isEmpty() && vitals.isEmpty()?View.GONE:View.VISIBLE);
            aim.setEnabled(f[19]>=0);
        }
        if(sheet!=null && sheet.isShowing()){
            if(!s.active()||s.travel||now){dismiss();return;}
            if(old==null || !java.util.Arrays.deepEquals(old.jobs,s.jobs) && (page==3 || old.f[12]!=f[12])
                    || old.f[2]!=f[2] || old.f[3]!=f[3] || old.f[7]!=f[7] || old.f[8]!=f[8]){
                int y=scroll.getScrollY();page(page);scroll.post(()->scroll.scrollTo(0,y));
            }
            describe();
        }
    }
    private void name(){
        stop();
        EditText input=new EditText(host);
        input.setSingleLine();input.setFilters(new InputFilter[]{new InputFilter.LengthFilter(28)});
        input.setText(state.active()?state.name:"New Haven");input.selectAll();
        LinearLayout panel=new LinearLayout(host);panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(18),0,dp(18),0);
        panel.addView(text("Name your settlement and choose a banner",14,SOFT),-1,-2);
        panel.addView(input,-1,-2);
        RadioGroup group=new RadioGroup(host);group.setOrientation(RadioGroup.HORIZONTAL);
        String[] names={"Jade","Ember","Iris"};
        for(int i=0;i<3;i++){
            RadioButton r=new RadioButton(host);r.setId(i+1);r.setText(names[i]);
            r.setTextColor(new int[]{MINT,GOLD,0xffd8a7ff}[i]);
            group.addView(r,new RadioGroup.LayoutParams(0,dp(48),1));
        }
        group.check(state.f[1]+1);panel.addView(group);
        if(!state.active())panel.addView(text("Use the stick to walk. Drag to look. Gather nearby supplies or choose Build for a free hall. This planet will resume on launch.",13,SOFT));
        ScrollView sc=new ScrollView(host);sc.addView(panel);
        prompt=new AlertDialog.Builder(host).setTitle(state.active()?"Banner":"Start an expedition")
            .setView(sc).setNegativeButton("Cancel",null).setPositiveButton(state.active()?"Save":"Land",null).show();
        prompt.getButton(-1).setOnClickListener(v->{
            String key=input.getText().toString().trim();
            if(key.isEmpty()){input.setError("Enter a name");return;}
            host.playCommand(1,group.getCheckedRadioButtonId()-1,0,key);prompt.dismiss();
        });
    }
    void dismiss(){

        if(sheet!=null)sheet.dismiss();
        if(prompt!=null)prompt.dismiss();
    }
    private void open(int which){
        if(state==null||!state.active())return;
        stop();dismiss();
        sheet=new Dialog(host);sheet.requestWindowFeature(Window.FEATURE_NO_TITLE);

        LinearLayout panel=new LinearLayout(host);panel.setOrientation(LinearLayout.VERTICAL);
        panel.setBackground(bg(INK,21));panel.setPadding(dp(10),dp(6),dp(10),dp(8));
        LinearLayout head=row(panel);title=text("",17,WHITE);add(head,title,1);
        head.addView(button("Done",this::dismiss),dp(66),-2);
        LinearLayout nav=row(panel);
        for(int i=0;i<PAGES.length;i++){int n=i;TextView tab=button(PAGES[i],()->page(n));
            tab.setTextSize(12);tab.setPadding(0,0,0,0);add(nav,tab,n==2?1.22f:1);}
        scroll=new ScrollView(host);body=new LinearLayout(host);body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body,-1,-2);
        panel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        summary=text("",12,GOLD);panel.addView(summary,-1,-2);
        sheet.setContentView(panel);sheet.getWindow().setBackgroundDrawableResource(android.R.color.transparent);
        sheet.show();View screen=host.getWindow().getDecorView();
        sheet.getWindow().setLayout(Math.min(dp(494),screen.getWidth()-dp(12)),Math.min(dp(730),screen.getHeight()-dp(12)));
        page(which);
    }
    private void describe(){
        title.setText(state.name+"   /   "+TIER[state.f[11]]);
        int[] n=state.stock;
        summary.setText(n[0]+" wood    "+n[1]+" stone    "+n[2]+" food    "+n[3]+" iron\n"+
            n[4]+" crystals    "+n[5]+" herbs    "+n[6]+" rare ore");
    }
    private void hint(String text){body.addView(text(text,13,SOFT),-1,-2);}
    private void option(String label,Runnable click){add(row(body),button(label,click),1);}
    private void leave(int op,int arg){dismiss();act(op,arg,0);}
    private void page(int n){
        page=n;body.removeAllViews();int[] f=state.f;describe();
        body.addView(text(PAGES[n].toUpperCase(Locale.US)+"    /    "+f[8]+" residents    ·    "+f[9]+" idle",12,MINT));
        if(n==0){
            hint(GOAL[f[11]]);
            option("Return to "+(f[12]==0?"landing":state.name),()->leave(21,0));
            if(state.walk)option(state.inspect?"Exit close-up":"Inspect founder   ·   drag to orbit",()->leave(29,0));
            option(f[2]==0?"Use third person":"Use first person",()->leave(2,0));
            option("Look straight ahead",()->leave(28,0));
            option("Name and banner",()->{dismiss();name();});
            option("Orbit   ·   view your settlement",()->leave(24,0));
            option("Atlas   ·   travel or start a new planet",()->{dismiss();host.openAtlas();});
            hint("Walk with the stick and drag to look. Moving exits the close-up. Tap a scan result to face it. Use Gather within 4 m. Pinch out to fly and use Return to come home.");
        }else if(n==1){
            if(!state.walk)option("Return to ground to build",()->leave(21,0));
            hint(GOAL[f[11]]);
            if(f[12]>0){
                option("Undo last   ·   "+LOT[state.jobs[f[12]-1][0]]+"   /   refund",()->action(17));
                hint("Roads within 1.65 m of the hall or another linked route carry supplies. Turn the gold edge toward the entrance path.");
            }
            for(int i=0;i<LOT.length;i++){
                int k=i;if(k==0 && f[12]>0)continue;
                int lock=state.locks[i];
                String reason=lock==6?"Unlock at "+TIER[i<14?2:i<17?3:i<19?4:5]:ERR[lock];
                TextView item=button(LOT[i]+"    ·    "+(lock==0?costs[i]:reason),()->leave(10,k));
                if(lock!=0 || !state.walk){item.setTextColor(SOFT);item.setEnabled(false);}
                add(row(body),item,1);
            }
        }else if(n==2){
            option("Survival   ·   "+(f[3]==1?"On":"Off"),()->action(8));
            hint("Cold, heat and hunger slow stamina recovery. Rest by a fire or wear a thermal suit.");
            if(f[3]==1)option("Eat   ·   1 food",()->action(9));
            String[] recipes={"Field tools   ·   4 wood, 3 stone\nDouble harvest and longer reach",
                "Survey lens   ·   2 stone, 2 iron, 1 crystal\nExtend scans from 80 m to 150 m",
                "Thermal suit   ·   3 wood, 2 herbs\nStay comfortable in all climates",
                "Prepare 3 food   ·   1 herb"};
            for(int i=0;i<4;i++){int k=i;
                if((f[7]&(1<<i))!=0)hint("Equipped    /    "+recipes[i].split("   ·")[0]);
                else option(recipes[i],()->act(7,k,0));
            }
            hint("Shrubs grow back in 75 seconds, trees in 210 and rocks in 420. Discoveries and caches yield supplies once.");
        }else if(n==3){
            option("Recruit   ·   2 food    /    "+f[8]+" of "+f[10]+" beds",()->action(18));
            if(state.inspect)option("Exit close-up",()->leave(29,0));
            hint("Idle workers speed construction. Assign up to three people per site. Production runs every 12 seconds while here.");
            for(int i=0;i<state.jobs.length;i++){
                int k=i;int[] j=state.jobs[i];
                hint((k+1)+". "+LOT[j[0]]+"   L"+j[1]+"    /    "+j[2]+" working    ·    "+
                    (j[4]<100?"Building "+j[4]+"%":OUTPUT[j[0]]+(j[3]==1?" ×2":"")));
                LinearLayout r=row(body);add(r,button("− Job",()->act(19,k,-1)),1);
                add(r,button("+ Job",()->act(19,k,1)),1);
                if(state.walk && j[2]>0)add(r,button("View",()->leave(36,k)),1);
                add(r,button("Colour",()->act(22,k,0)),1);
                if(j[1]<3 && !(j[0]>=4&&j[0]<=6||j[0]==10||j[0]==11)){
                    int l=j[1];option("Upgrade   ·   "+(4*l)+" wood, "+(3*l)+" stone, "+l+" iron",()->act(20,k,0));}
            }
        }else{
            hint("Choose a signal. Tap the bearing to face it and follow the light. Gather at a site to record it.");
            String[] labels={"Wood   /   trees","Stone and iron   /   rocks","Food and herbs   /   bushes",
                "Unclaimed salvage   /   ruins, caves, lost villages","Observe grazers","Dry ground for a building","Landing supplies"};
            for(int i:new int[]{7,6,1,2,3,4,5})option(labels[i-1],()->{dismiss();act(6,i,0);action(26);});
            option("Clear signal",()->leave(27,0));
        }
        scroll.post(()->scroll.scrollTo(0,0));
    }
    private final class Stick extends View{
        final Paint ink=new Paint(Paint.ANTI_ALIAS_FLAG);
        float x,y;
        Stick(){super(host);setContentDescription("Walk and strafe");}
        void reset(){x=y=0;invalidate();}
        protected void onDraw(Canvas c){
            float r=getWidth()/2f;
            ink.setColor(0xa7102838);c.drawCircle(r,r,r,ink);
            ink.setColor(0x658cf2d3);ink.setStyle(Paint.Style.STROKE);ink.setStrokeWidth(dp(2));
            c.drawCircle(r,r,r-dp(2),ink);ink.setStyle(Paint.Style.FILL);
            ink.setColor(MINT);c.drawCircle(r+x*r*.6f,r+y*r*.6f,r*.31f,ink);
        }
        public boolean onTouchEvent(MotionEvent e){
            int a=e.getActionMasked();
            if(a==MotionEvent.ACTION_UP||a==MotionEvent.ACTION_CANCEL){axis=0;reset();return true;}
            float r=getWidth()/2f;
            x=(e.getX()-r)/(r*.72f);y=(e.getY()-r)/(r*.72f);
            float norm=(float)Math.hypot(x,y);
            if(norm<.12f)x=y=0;
            if(norm>1){x/=norm;y/=norm;}
            host.stickActivity();
            axis=(Math.round(x*1000)<<16)|(Math.round(-y*1000)&65535);invalidate();return true;
        }
    }
}
