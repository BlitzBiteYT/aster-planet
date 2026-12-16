package space.aster;

import android.app.AlertDialog;
import android.app.Dialog;
import android.content.SharedPreferences;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.widget.*;

/** UI-thread preferences. Publish an immutable snapshot to the GL thread. */
final class Options {
    static final String[] SKY={"Auto","Clear","Clouds","Rain","Storm","Fog","Calm","Snow","Blizzard","Sandstorm","Volcanic ash","After rain","Light rain"};
    private static final String[] KEYS={"preset","distance","resolution","models","reflection","shadow","cloud","fps","flash","weather","ambience","weatherVolume","upscale","fov","motion","bob","score"};
    private static final String[] LABELS={"Quality","Loading distance","Resolution","Plants & rocks","Reflections","Shadows","Weather detail","Frame limit","Lightning & thunder","Sky","Ambience","Weather volume","Upscaling","Field of view","Flight response","Walk sway","Music"};
    private static final String[][] CHOICES={
        {"Auto","Light","Balanced","High","Ultra"},
        {"Preset","Near · 160 m","Medium · 255 m","Far · 360 m","Wide · 640 m"},
        {"Preset","55%","70%","85%","Native"},
        {"Preset","Simple","Balanced","Detailed"},
        {"Preset","Off","Terrain","Terrain & falls"},
        {"Preset","Contact","Full"},
        {"Preset","Light","Full"},
        {"60 fps","30 fps","30 when idle","Battery saver"},{"On","Off"},SKY,null,null,{"Linear","Sharp + smooth"},
        {"Default","40°","65°","80°","100°"},{"Smooth","Direct"},{"Off","On"},{"On","Off"}
    };
    private final Main host;
    private final SharedPreferences store;
    private final int[] values=new int[KEYS.length];
    private final TextView[] buttons=new TextView[LABELS.length];
    String skyName(){return SKY[values[9]];}
    void cycle(){change(9,(values[9]+1)%SKY.length);}
    void previewSky(int sky){
        int[] temporary=values.clone();
        temporary[9]=sky;
        host.applySettings(temporary);
    }
    void restoreSky(){publish();}
    private Dialog dialog;

    Options(Main activity){
        host=activity;
        store=host.getSharedPreferences("aster-visuals",0);
        for(int i=0;i<KEYS.length;i++){
            int max=CHOICES[i]!=null ? CHOICES[i].length-1 : 100;
            values[i]=Math.min(max,Math.max(0,store.getInt(KEYS[i],CHOICES[i]!=null?0:75)));
        }
        publish();
    }
    private void publish(){
        host.applySettings(values.clone());
    }
    private void change(int i,int value){
        values[i]=value;
        store.edit().putInt(KEYS[i],value).apply();
        if(i<buttons.length && buttons[i]!=null) buttons[i].setText(CHOICES[i][value]+"  ›");
        publish();
    }
    private int dp(int n){return Math.round(host.getResources().getDisplayMetrics().density*n);}
    private GradientDrawable panel(int color,int radius){
        GradientDrawable bg=new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(radius));
        return bg;
    }
    private TextView text(String name,int size,int color){
        TextView t=new TextView(host);
        t.setText(name);
        t.setTextSize(size);
        t.setTextColor(color);
        t.setGravity(Gravity.CENTER_VERTICAL);
        return t;
    }
    private TextView button(String name){
        TextView t=text(name,14,0xffa3f6dd);
        t.setGravity(Gravity.CENTER);
        t.setBackground(panel(0xff214457,12));
        t.setMinHeight(dp(48));
        t.setPadding(dp(8),0,dp(8),0);
        return t;
    }
    private LinearLayout row(LinearLayout parent){
        LinearLayout box=new LinearLayout(host);
        box.setGravity(Gravity.CENTER_VERTICAL);
        box.setPadding(0,dp(3),0,dp(3));
        parent.addView(box,-1,-2);
        return box;
    }
    private void section(LinearLayout parent,String name){
        TextView t=text(name,12,0xff6de5ce);
        t.setLetterSpacing(.14f);
        t.setPadding(0,dp(18),0,dp(7));
        parent.addView(t,-1,-2);
    }
    private void addChoice(LinearLayout parent,int i){
        LinearLayout line=row(parent);
        TextView label=text(LABELS[i],15,0xffedf7fa);
        line.addView(label,new LinearLayout.LayoutParams(0,-2,1));
        TextView value=button(CHOICES[i][values[i]]+"  ›");
        buttons[i]=value;
        value.setId(android.view.View.generateViewId());
        value.setOnClickListener(v->new AlertDialog.Builder(host)
            .setTitle(LABELS[i]).setSingleChoiceItems(CHOICES[i],values[i],(dlg,which)->{
                change(i,which);
                dlg.dismiss();
            }).show());
        line.addView(value,new LinearLayout.LayoutParams(0,-2,1.05f));
        label.setLabelFor(value.getId());
        line.setOnClickListener(v->value.performClick());
    }
    private void volume(LinearLayout parent,int i,String label){
        LinearLayout line=row(parent);
        TextView t=text(label+"   "+values[i]+"%",14,0xffffffff);
        line.addView(t,new LinearLayout.LayoutParams(0,-2,1));
        SeekBar bar=new SeekBar(host);
        bar.setMax(100);
        bar.setProgress(values[i]);
        bar.setContentDescription(label);
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            public void onProgressChanged(SeekBar b,int value,boolean fromUser){
                if(fromUser){
                    change(i,value);
                    t.setText(label+"   "+value+"%");
                }
            }
            public void onStartTrackingTouch(SeekBar b){}
            public void onStopTrackingTouch(SeekBar b){}
        });
        line.addView(bar,new LinearLayout.LayoutParams(0,dp(48),1.2f));
    }
    void show(){
        if(dialog!=null && dialog.isShowing())return;
        dialog=new Dialog(host);
        dialog.requestWindowFeature(android.view.Window.FEATURE_NO_TITLE);
        LinearLayout sheet=new LinearLayout(host);
        sheet.setOrientation(LinearLayout.VERTICAL);
        sheet.setPadding(dp(19),dp(9),dp(19),dp(14));
        sheet.setBackground(panel(0xff102838,22));
        LinearLayout top=row(sheet);
        top.addView(text("Settings",22,0xfff4fbff),new LinearLayout.LayoutParams(0,-2,1));
        TextView done=button("Done");
        done.setOnClickListener(v->dialog.dismiss());
        top.addView(done,dp(78),-2);
        ScrollView scroll=new ScrollView(host);
        LinearLayout body=new LinearLayout(host);
        body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body,-1,-2);
        sheet.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        section(body,"GRAPHICS");
        addChoice(body,0);
        addChoice(body,1);
        TextView hint=text("Distance shows the tree range. Stones, grass and wildlife scale with it. Choose Preset to follow quality.",13,0xffb0cbd6);
        hint.setPadding(0,dp(6),0,dp(9));
        body.addView(hint);
        for(int i=2;i<=7;i++) addChoice(body,i);
        addChoice(body,12);
        section(body,"CAMERA");
        for(int i=13;i<=15;i++)addChoice(body,i);
        section(body,"WEATHER & SOUND");
        addChoice(body,9);
        addChoice(body,8);
        body.addView(text("Calm keeps moving rain without lightning or thunder.",13,0xffb0cbd6));
        addChoice(body,16);
        volume(body,10,"Ambience");
        volume(body,11,"Weather");
        TextView restore=button("Restore defaults");
        restore.setOnClickListener(v->{
            for(int i=0;i<KEYS.length;i++) values[i]=CHOICES[i]!=null?0:75;
            store.edit().clear().apply();
            publish(); dialog.dismiss(); show();
        });
        restore.setTextColor(0xffefcc94);
        row(body).addView(restore,-1,-2);
        dialog.setContentView(sheet);
        android.view.Window win=dialog.getWindow();
        win.setBackgroundDrawableResource(android.R.color.transparent);
        win.setDimAmount(.43f);
        dialog.show();
        win.setLayout(Math.min(dp(446),host.getWindow().getDecorView().getWidth()-dp(24)),
                      Math.min(dp(700),host.getWindow().getDecorView().getHeight()-dp(32)));
    }
    boolean visible(){return dialog!=null && dialog.isShowing();}
    void dismiss(){if(dialog!=null)dialog.dismiss();}
}
