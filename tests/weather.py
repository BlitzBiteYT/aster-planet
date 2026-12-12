"""Weather presets, animated fronts, fog, storm pulse and reduced detail."""
from pathlib import Path
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def advance(count):
    for _ in range(count):
        A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(50),0)

def difference(a,b):
    return sum(abs(i-j) for i,j in zip(a[1::4],b[1::4]))/(len(a)//4)

for low in (False,True):
    if low:
        for _ in range(360):
            q=A.Java_space_aster_Main_frame(None,None,8,8,F(0),F(0),F(1),F(35),1)
        assert q==55
    suffix='-low' if low else ''
    capture('reset-weather',action=6)
    clear=capture('clear'+suffix,action=21)
    cloudy=capture('cloudy'+suffix,action=22)
    advance(90)
    moved=capture('cloud-motion'+suffix)
    sky=slice(-w*4*110,None)
    assert difference(clear[sky],cloudy[sky])>3
    assert difference(cloudy[sky],moved[sky])>2
    rain=capture('rain'+suffix,action=23)
    assert difference(clear,rain)>12
    assert difference(rain[sky],capture('fall'+suffix)[sky])>.3
    storm=capture('storm'+suffix,action=24)
    advance(26)
    bolt=capture('bolt'+suffix)
    assert difference(storm,bolt)>28
    assert not A.Java_space_aster_Main_thunder(None,None)
    advance(19)
    capture('roll'+suffix)
    assert A.Java_space_aster_Main_thunder(None,None)
    fog=capture('fog'+suffix,action=25)
    assert difference(clear,fog)>10
    capture('auto'+suffix,action=20)
    print('Weather passes at', '55%' if low else '100%')
