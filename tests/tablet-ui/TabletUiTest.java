package space.aster;

import android.graphics.*;
import android.view.*;
import android.widget.*;
import org.robolectric.*;
import org.robolectric.annotation.*;
import org.junit.*;
import org.junit.runner.RunWith;
import java.io.*;
import java.lang.reflect.Method;
import static org.junit.Assert.*;

/** The activity never resumes. The test owns the host JNI state on the test thread. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest=Config.NONE,sdk=34,qualifiers="w800dp-h432dp-land-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public class TabletUiTest {
    @SuppressWarnings("unchecked")
    static <T>T get(Object owner,String key)throws Exception{
        java.lang.reflect.Field f=owner.getClass().getDeclaredField(key);
        f.setAccessible(true);
        return (T)f.get(owner);
    }
    private Main h;
    private Atlas a;
    private TabletFrame root;
    private Bitmap landscape;
    private void page(int app)throws Exception{
        Method target=Atlas.class.getDeclaredMethod("page",int.class);
        target.setAccessible(true);target.invoke(a,app);
    }
    private TextView find(View v,String name){
        if(v instanceof TextView && ((TextView)v).getText().toString().startsWith(name))return (TextView)v;
        if(v instanceof ViewGroup){
            ViewGroup g=(ViewGroup)v;
            for(int i=0;i<g.getChildCount();i++){
                TextView match=find(g.getChildAt(i),name);if(match!=null)return match;
            }
        }
        return null;
    }
    private void tap(String name){
        TextView button=find(root,name);assertNotNull(name,button);assertTrue(button.performClick());
    }
    private void save(String file)throws Exception{save(file,860,438);}
    private void save(String file,int w,int b)throws Exception{
        root.measure(View.MeasureSpec.makeMeasureSpec(w,View.MeasureSpec.EXACTLY),
                     View.MeasureSpec.makeMeasureSpec(b,View.MeasureSpec.EXACTLY));
        root.layout(0,0,w,b);
        Bitmap image=Bitmap.createBitmap(w,b,Bitmap.Config.ARGB_8888);
        Canvas c=new Canvas(image);
        c.drawBitmap(landscape,null,new Rect(0,0,w,b),null);c.drawColor(0x3d000000);
        root.draw(c);
        try(FileOutputStream out=new FileOutputStream(file+".png")){
            image.compress(Bitmap.CompressFormat.PNG,100,out);
        }
        TextView[] tabs=get(a,"tabs");
        for(TextView t:tabs)assertTrue(t.getWidth()>=48 && t.getHeight()>=48);
    }
    @Test public void tablet() throws Exception {
        h=Robolectric.buildActivity(Main.class).create().get();
        a=get(h,"atlas");
        FieldLog log=get(h,"log");log.prefs.edit().putBoolean("reduce",true).commit();
        Expedition e=get(h,"expedition");
        Main.play(1,0,0);e.poll(true,"New Haven",false);
        Method chart=Main.class.getDeclaredMethod("makeChart",int.class);chart.setAccessible(true);
        Bitmap map=(Bitmap)chart.invoke(null,0),region=(Bitmap)chart.invoke(null,8192);
        Journal j=new Journal();j.here().camera[3]=200;
        j.here().game=new int[]{1};j.here().camp="New Haven";
        landscape=BitmapFactory.decodeFile(System.getProperty("aster.background"));
        assertNotNull(landscape);
        java.lang.reflect.Field time=Main.class.getDeclaredField("minute");
        time.setAccessible(true);time.setInt(h,17*60+6);
        a.show(j,map,region,get(h,"options"),Atlas.HOME,1|(24<<8),2,e.current());
        root=get(a,"frame");
        save("globe");
        a.setScene(landscape);save("home");
        TextView clock=get(a,"clock");assertEquals("17:06",clock.getText().toString());
        save("phone",320,680);
        root.flip();save("back");root.performClick();assertFalse(root.reversed());
        for(int k=0;k<8;++k){
            page(k);save("app"+k);save("small"+k,640,320);
        }
        page(Atlas.SCAN);
        int token=get(a,"serial");
        long berry=(2L<<56)|(4850L<<28)|3200L;
        a.result(0,3,token-1,berry);assertNull(get(a,"signal"));
        a.result(0,3,token,berry);save("berry");
        assertEquals(4,log.known(0));assertEquals(0,log.known(1));
        tap("Map");
        PlanetChart local=get(a,"activeChart");
        local.detail((Bitmap)chart.invoke(null,16384));
        save("near");
        for(int action:new int[]{MotionEvent.ACTION_DOWN,MotionEvent.ACTION_UP}){
            MotionEvent touch=MotionEvent.obtain(1,2,action,local.getWidth()*.75f,local.getHeight()*.35f,0);
            assertTrue(local.dispatchTouchEvent(touch));touch.recycle();
        }
        Field.Pin cursor=get(a,"cursor");
        assertEquals("Waypoint",cursor.label);
        assertTrue(cursor.x>0 && cursor.z>0);
        tap("Globe");save("planet");
        tap("Home");a.result(0,9,token,(75L<<56)|(16000L<<28)|3600L);save("ridge");
        tap("Worlds");tap("◆  New Haven");assertFalse(a.visible());
        a.result(0,3,token,berry);assertFalse(a.visible());
        a.show(j,map,region,get(h,"options"),Atlas.BUILD,3|(20<<8),4,e.current());
        root=get(a,"frame");assertNotNull(find(root,"Founding hall"));
        save("build");tap("Supplies");assertNotNull(find(root,"Survival"));
        tap("Crew");assertNotNull(find(root,"Recruit"));tap("Stow");assertFalse(a.visible());
        a.show(j,map,region,get(h,"options"),Atlas.SCAN,1|(24<<8),2,e.current());
        root=get(a,"frame");a.result(0,3,get(a,"serial"),berry);
        tap("Track");assertFalse(a.visible());
        assertEquals("Berry bush",log.pin(0).label);
        assertNull(log.pin(1));
        a.show(j,map,region,get(h,"options"),Atlas.HOME,1|(24<<8),2,e.current());
        root=get(a,"frame");tap("Stop tracking");assertNull(log.pin(0));
        a.dismiss();
    }
}
