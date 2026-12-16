package space.aster;

import android.app.Dialog;
import android.graphics.drawable.ColorDrawable;
import android.view.*;
import android.widget.*;
import java.util.Locale;

/** A narrow live inspector. Only complete snapshots cross to the GL thread. */
final class Studio {
    private final Main host;
    private Dialog dialog;
    private int[] values;
    private LinearLayout panel;
    static final int[] FOV={0,40,65,80,100};
    static final float[] ASPECT={0,16f/9,21f/9,1};
    Studio(Main activity){host=activity;}
    void reset(int fov){
        values=new int[]{fov,0,0,0,0,100,0,0,0,0};
        host.applyLens(values.clone());
    }
    void dismiss(){if(dialog!=null)dialog.dismiss();}
    private TextView label(String text){
        TextView v=new TextView(host);
        v.setTextColor(0xfff2f7fa);
        v.setTextSize(14);
        v.setPadding(0,host.dp(4),0,0);
        v.setText(text);
        panel.addView(v,-1,-2);
        return v;
    }
    private String formatted(int index,int value){
        if(index<0)return String.format(Locale.US,"%02d:%02d",value/60,value%60);
        if(index==3 && value==0)return "Auto";
        if(index==6)return value==0?"Off":value+" m";
        return value+(index<=2?"°":index==4?"":"%");
    }
    private void slider(int index,String title,int low,int high,int initial){
        TextView name=label(title+"    "+formatted(index,initial));
        SeekBar bar=new SeekBar(host);
        bar.setContentDescription(title);bar.setMax(high-low);bar.setProgress(initial-low);
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            public void onProgressChanged(SeekBar b,int p,boolean user){
                if(!user)return;
                int value=low+p;
                name.setText(title+"    "+formatted(index,value));
                if(index<0)host.setMinute(value);
                else{values[index]=value;host.applyLens(values.clone());}
            }
            public void onStartTrackingTouch(SeekBar b){}
            public void onStopTrackingTouch(SeekBar b){}
        });
        panel.addView(bar,-1,host.dp(42));
    }
    private void cycle(int index,String title,String... names){
        TextView button=label(title+"    "+names[values[index]]+"  ›");
        button.setMinHeight(host.dp(48));button.setGravity(Gravity.CENTER_VERTICAL);
        button.setTextColor(0xff8ef2d5);
        button.setOnClickListener(v->{
            values[index]=(values[index]+1)%names.length;
            button.setText(title+"    "+names[values[index]]+"  ›");
            host.applyLens(values.clone());
        });
    }
    void show(int minute){
        dismiss();
        dialog=new Dialog(host);dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        ScrollView scroll=new ScrollView(host);
        panel=new LinearLayout(host);panel.setOrientation(LinearLayout.VERTICAL);
        int p=host.dp(16);panel.setPadding(p,p,p,p);
        scroll.addView(panel,-1,-2);
        TextView done=label("Photo   /   Done    ✓");
        done.setTextColor(0xff8ef2d5);done.setTextSize(18);done.setMinHeight(host.dp(46));
        done.setOnClickListener(v->dismiss());
        cycle(7,"Grade","Natural","Cinematic","Dreamy","Dramatic","Vintage");
        cycle(8,"Frame","Native","16:9","21:9","Square");
        cycle(9,"Movement","Normal","Slow");
        slider(-1,"Time",0,1439,minute);
        slider(1,"Sun direction",-180,180,values[1]);
        slider(2,"Camera tilt",-35,35,values[2]);
        slider(0,"Field of view",20,100,values[0]==0?55:values[0]);
        slider(6,"Focus",0,300,values[6]);
        slider(3,"Exposure",0,200,values[3]);
        slider(4,"Warmth",-100,100,values[4]);
        slider(5,"Bloom",0,200,values[5]);
        TextView reset=label("Reset lens");
        reset.setMinHeight(host.dp(48));reset.setOnClickListener(v->{reset(0);show(host.currentMinute());});
        dialog.setContentView(scroll);
        Window win=dialog.getWindow();
        win.setDimAmount(0);win.setGravity(Gravity.END);
        win.setBackgroundDrawable(new ColorDrawable(0xeb102838));
        dialog.show();
        win.setLayout(Math.min(host.dp(288),host.getWindow().getDecorView().getWidth()*2/3),-1);
    }
}
