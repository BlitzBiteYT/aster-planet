"""Replay the tour after evicting each destination and test palette separation."""
from pathlib import Path
exec(Path(__file__).with_name("landscape.py").read_text().split("capture('start'")[0])

def foreground(data):
    return tuple(round(sum(data[i:4*w*105:4])/(w*105)) for i in range(3))

names=['palm','caldera','pine','gold','mesa','ice','fire']
stops={}
for action,name in enumerate(names,6):
    stops[name]=capture(name,action=action)
    if action!=7:
        assert A.Java_space_aster_Main_clearance(None,None)==2
    print(name,foreground(stops[name]))
    capture(name+'-high',z=.27)

for action,name in enumerate(names,6):
    assert capture('revisit',action=action)==stops[name],name
r,g,b=foreground(stops['pine'])
assert g>r+20 and g>b
r,g,b=foreground(stops['gold'])
assert r>b+60 and g>b+50
r,g,b=foreground(stops['mesa'])
assert r>g+20 and g>b+40
r,g,b=foreground(stops['ice'])
assert b>r+40 and g>r+30
r,g,b=foreground(stops['fire'])
assert r>b+70
night=capture('embers',action=5)
assert foreground(night)[0]>100
# Walk across several stream boundaries, then ascend and return.
capture('savanna',action=9)
for i in range(12):
    frame=capture('walk',y=.32,x=.007)
    assert sum(frame[1::4])>w*h*35
capture('ascent-wild',z=.05)
assert capture('home-wild',action=6)==stops['palm']
print('Tour, eviction, biome colors, night glow and travel passed')
