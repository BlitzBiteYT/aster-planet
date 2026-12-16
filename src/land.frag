uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;

uniform highp sampler2D ridges;
uniform highp sampler2D isles;
uniform highp sampler2D climateMap;
uniform highp sampler2D reflection;

uniform vec4 view;
uniform vec4 origin;
uniform vec4 passInfo;
uniform vec3 sun;
uniform float morph;
uniform float wind;
in vec3 local;
in vec2 tex;
in vec3 biome;
in float shade;
in vec3 terrainSlope;
in vec3 climate;
out vec4 color;

// Large triangular colour planes anchored in the same world as the coast.
float facets(vec2 v){
 vec2 p=vec2(v.x+.51*v.y,v.y-.27*v.x);
 vec2 cell=floor(p);
 vec2 f=fract(p);
 float side=step(1.,f.x+f.y);
 return fract(dot(cell,vec2(.613,.347))+side*.281)-.5;
}
// The same moving waterline drives swash and wet sand. Use metres of
// elevation for the tide and metres per pixel for the material detail.
float tide(float clock,vec4 waves,vec4 stone){
 return .065*sin(6.2831853*clock*121.+stone.r*15.+waves.r*2.)+.056*(waves.g-.5);
}
vec3 groundDetail(vec3 base,float height,float slope,float beach,float footprint,
                  float pixelHeight,vec4 stone,vec4 grain,vec2 m){
 if(footprint>=.52 && slope<=.106 && beach==0.)return base;
 float close=1.-smoothstep(.085,.52,footprint);
 float fine=1.-smoothstep(.014,.073,footprint);
 float rock=smoothstep(.106,.28,slope);
 // Broken mineral strata follow the contour, with erosion at two scales.
 float layer=height*.037+stone.g*.61+stone.r*.33;
 float strata=smoothstep(.21,.38,fract(layer))*(1.-smoothstep(.69,.91,fract(layer)));
 float visible=1.-smoothstep(3.,14.,pixelHeight);
 base*=1.+rock*visible*(.18*(strata-.5)+.28*(stone.r-.43));
 base*=1.+close*(.073*facets(m*.54)+.075*fine*(grain.r-.44));
 // Scattered dark mineral grains with a sunlit edge, confined to dry land.
 float grit=smoothstep(.68,.82,grain.r+.18*(grain.g-.5));
 base+=fine*grit*.56*(vec3(.16,.13,.095)*grain.b-base*.39);
 if(beach==0.)return base;
 float wet=beach*(1.-smoothstep(.012,.18,height+tide(wind,grain,stone)));
 return mix(base,base*vec3(.81,.79,.81)+vec3(.019,.027,.048),wet);
}
void main(){
 float height=biome.x;
 // passInfo.z is +1 for the mirrored mesh, -1 on the reduced surface.
 bool mirror=passInfo.z>.5;
 vec3 ray=normalize(local);
 float d=length(local);
 float day=smoothstep(-.19,.20,sun.y);
 float glow=1.-smoothstep(.015,.46,abs(sun.y));
 float low=1.-smoothstep(.03,.57,sun.y);
 vec2 m=(tex-.5)*vec2(628318.53,314159.27);
 vec2 center=(origin.xy-.5)*vec2(628318.53,314159.27);
 vec2 p=local.xz;

 vec2 rippleUV=mod(center/48.,10.)+p/48.;
 vec4 breaks=texture(ridges,rippleUV);
 vec4 stone=texture(ridges,m/1700.);

 vec4 channel=sectionAt(m);
 float bank=bankAt(m,channel);
 float footprint=max(length(dFdx(m)),length(dFdy(m)));
 float stream=riverCoverage(bank,footprint)*smoothstep(1320.,1450.,m.y);
 float pixelHeight=fwidth(height);
 float island=terrainSlope.z;
 // Broad faces read as a single color rather than a field of flecks.
 float normalLod=clamp(log2(max(1.,d/4000.)),1.15,2.25);
 vec2 slopeXZ=terrainSlope.xy;
 if(island>0.){
    vec2 grad=(textureLod(isles,m/20000.+.5,normalLod).ba*255.-128.)/80.;
    slopeXZ=mix(slopeXZ,tan(grad),island);
 }
 vec3 broad=normalize(vec3(slopeXZ.x,1.,slopeXZ.y));
 // The cross product spans the actual triangle in east/up/north metres.
 // Use unmirrored elevation in both passes. Derivatives must run before discard.
 vec3 world=vec3(local.x,biome.z,local.z);
 vec3 face=cross(dFdx(world),dFdy(world));
 face*=sign(face.y)*inversesqrt(max(dot(face,face),1.e-18));
 float facet=smoothstep(.008,.09,1.-broad.y)*(1.-smoothstep(3000.,7500.,d));
 vec3 n=normalize(mix(broad,face,.94*facet));
 vec3 sunlight=directLight(sun);
 vec3 surface;
 if(view.z<0.){
    float light=exp(.072*view.z);
    float transmission=exp(-d*.045);
    vec3 bed=mix(slate,sand,.32+.45*breaks.r);
    vec3 immersed=submergedLight(ray,-view.z,wind,day);
    bed*=vec3(.22,.71,.69)*light*(.55+.48*max(0.,dot(n,sun)));
    color=vec4(spectrum(mix(immersed,bed,transmission)),1.);
    return;
 }
 if(mirror && stream>.5)discard;
 if(height<=0.){
    if(mirror)discard;
    float t=wind*110.;
    vec2 w=textureLod(ridges,rippleUV*vec2(.7,2.)+vec2(t,-t*.4),max(0.,log2(d*.018))).ba-.502;
    vec2 rip=w+.65*(breaks.ba-.502);
    float bottom=exp(min(0.,height*.061));
    float grazing=1.-abs(ray.y);
    float fresnel=grazing*grazing*grazing;
    vec3 sea=coast(height);
    // A turquoise shelf remains visible through the low-angle reflection.
    sea+=vec3(.08,.079,.08)*bottom*bottom;
    sea=mix(sea,lagoon*.85,fresnel*.36);
    // Advect long swells separately from the fine surface normals.
    float swell=sin(dot(m,vec2(.215,.33))-wind*930.+breaks.g*2.);
    rip+=swell*vec2(.08,.22)*(.48+storm.y);
    vec3 normal=normalize(vec3(rip.x*.12,1.,rip.y*.21));
    vec3 reflected=reflect(ray,normal);
    float alignment=max(0.,dot(reflected,sun));
    vec3 sky=mix(horizonLight(reflected,sun),vec3(.082,.42,.634)*day,smoothstep(0.,.53,reflected.y));
    vec3 nightSea=vec3(.012,.054,.149)+vec3(.028,.121,.16)*bottom;
    sea=mix(mix(nightSea,sea,day),sky,.055+.138*fresnel);
    vec3 evening=mix(vec3(.265,.217,.421),lowSun(sun),.09+.58*pow(alignment,6.));
    sea=mix(sea,evening,glow*day*.94);
    sea+=vec3(.60,.86,1.)*(1.-day)*pow(max(0.,dot(reflected,-sun)),230.);
    if(passInfo.w>0.){
       vec2 uv=gl_FragCoord.xy/passInfo.xy;
       uv+=rip*vec2(.017,.090)*smoothstep(.0,.064,abs(ray.y));
       uv=clamp(uv,.005,.995)*(passInfo.z<0.?.5:1.);
       vec4 image=textureLod(reflection,uv,0.);
       sea=mix(sea,image.rgb,(.68-.41*bottom)*passInfo.w*image.a*(.18+.82*fresnel));
    }
    sea+=sunlight*day*(.22*pow(alignment,55.)+1.7*pow(alignment,1250.)*(1.-.85*smoothstep(300.,4200.,view.z)));
    sea+=vec3(.78,.91,1.)*day*smoothstep(.161,.32,rip.y)*(.52+.38*fresnel);
    sea+=vec3(.64,.76,.83)*day*smoothstep(.92,1.,swell)*smoothstep(.59,.76,breaks.r)*(.24+.7*storm.y);
    if(storm.w>0.)sea+=storm.w*.64*discharge(reflected,front.z,.012);
    if(d<52. && storm.y>.1 && (eventInfo.x<7. || eventInfo.x==12.)){
       vec2 drops=m*2.7;
       float ripple=length(fract(drops)-.5)-.46*fract(front.z*1.6+facets(floor(drops)));
       sea+=vec3(.14,.19,.23)*storm.y*(1.-smoothstep(.018,.055,abs(ripple)))*(1.-smoothstep(15.,52.,d));
    }
    float wave=height+tide(wind,breaks,stone)+min(6.,pixelHeight)*2.2*(breaks.g-.5);
    float fringe=max(.024,min(7.,pixelHeight*1.45));
    float foam=1.-smoothstep(fringe*.15,fringe*1.6,abs(wave+.065));
    float lace=smoothstep(.32,.68,breaks.r+.21*breaks.g);
    foam+=.62*lace*(1.-smoothstep(0.,fringe*1.85,abs(wave+.21)));
    foam*=.66+.34*lace;
    // A broken line of froth touches the wet sand as the outer ring recedes.
    foam+=.58*(1.-smoothstep(.0,fringe*.7,-height))*(.23+breaks.g);
    sea+=vec3(.059,.144,.115)*facets(m*.242)*day*(1.-smoothstep(.25,1.95,footprint));
    // Submerged sandbars seen through the shallow shelf.
    float shelf=bottom*(1.-fresnel)*(1.-smoothstep(.18,1.4,footprint));
    sea+=shelf*day*vec3(.21,.16,.085)*smoothstep(.41,.73,breaks.r+.15*w.x);
    if(worldInfo.w>1. && shelf>.01){
       float caustic=sin(dot(m,vec2(1.7,.7))+w.x*9.+t)*sin(dot(m,vec2(-.6,1.9))+w.y*8.-t);
       sea+=shelf*day*smoothstep(.67,.94,caustic)*vec3(.31,.24,.15);
       vec2 fish=mod(m+vec2(t*.75,sin(m.x*.4+t)*.36),vec2(8.,6.))-vec2(4.,3.);
       float mask=min(length(fish*vec2(3.,11.)),length((fish-vec2(.34,0.))*vec2(11.,8.)));
       sea*=1.-shelf*.49*(1.-smoothstep(.56,1.,mask));
    }
    // The incoming current softens the regular ocean surf at the estuary.
    float mouth=1.-smoothstep(34.,140.,length(m-vec2(channel.x,1450.)));
    foam*=1.-.76*mouth;
    surface=mix(sea,vec3(.96,.99,1.)*(.29+.71*day),clamp(foam+.15*bottom*breaks.g,0.,1.));
    surface+=vec3(.03,.66,.72)*foam*(1.-day)*(.24+.76*lace);
    surface=waterBiome(surface,m,climate,day,breaks.r+.065*sin(wind*480.+stone.r*11.));
 }else{
    float slope=1.-n.y;
    float beach=1.-smoothstep(1.3,8.5,height);
    vec3 base=terrainColor(height,slope,climate);
    if(textureSize(climateMap,0).x>256 && island>0.){
        float cover=1.-textureLod(climateMap,m/20000.+.5,max(0.,normalLod-1.15)).a;
        base=woodlandSoil(base,island*cover,height,slope,climate);
        float fleck=facets(m*.043)+.55*facets(m*.21);
        base*=1.+island*(.22*(stone.r-.45)+.098*fleck*(1.-smoothstep(2.,16.,footprint)));
    }
    base=groundDetail(base,height,slope,beach,footprint,pixelHeight,stone,breaks,m);
    float wet=max(eventInfo.x==11.?1.:0.,storm.y*float(eventInfo.x<=6.||eventInfo.x==12.));
    base*=1.-.22*wet;
    float diffuse=dot(n,sun);
    float direct=(.25*smoothstep(-.036,.088,diffuse)+.19*smoothstep(.46,.68,diffuse)+.56*max(0.,diffuse))*shade;
    vec3 shadow=mix(vec3(.25,.30,.44),vec3(.255,.344,.464),n.y);
    shadow=mix(shadow,vec3(.31,.245,.42),glow);
    vec3 lit=base*(shadow+sunlight*direct*1.035)+vec3(.034,.044,.064);
    lit+=wet*pow(max(0.,dot(reflect(ray,n),sun)),24.)*sunlight*.24;
    float facing=dot(n,-ray);
    float rim=pow(clamp(1.-facing,0.,1.),3.)*smoothstep(-.04,.55,diffuse);
    lit+=vec3(.87,.99,.68)*rim*(.091+.52*low)*shade*(1.-beach);
    float edge=pow(clamp(1.-abs(facing),0.,1.),6.);
    lit+=edge*(1.-beach)*vec3(1.,.966,.66)*low*smoothstep(-.09,.14,diffuse)*shade*.55;
    lit=min(lit,vec3(.78))+.22*(1.-exp(-max(vec3(0.),lit-.78)*3.8));
    surface=mix(nightLand(base,n,sun),lit,day);
    // Narrow rain-fed cascades follow exposed, steep strata in wet worlds.
    if(worldInfo.w>1. && eventInfo.w<0. && climate.y<.46 && height>40. && slope>.16){
       float span=(m.x+.47*m.y)/340.+stone.g*.19;
       float basin=fract(floor(span)*.618034+worldInfo.z*.143);
       float flow=smoothstep(.55,.82,basin+.18*wet);
       float stripe=abs(fract(span)-(.21+.58*fract(3.47*basin)));
       float width=.005+.013*wet;
       float ribbon=flow*(1.-smoothstep(width,width+max(.002,footprint/340.),stripe))*smoothstep(.16,.36,slope);
       float streak=.5+.5*sin(height*.86+front.z*14.+breaks.g*5.);
       vec3 foam=vec3(.6,.84,.98)*(.73+.27*streak)*(.21+.79*day);
       surface=mix(surface,foam,ribbon*smoothstep(40.,110.,height)*(1.-smoothstep(800.,1150.,height)));
    }
    float embers=climate.z*(1.-smoothstep(0.,52.,height));
    surface+=vec3(1.,.19,.02)*embers*(.16+.84*smoothstep(.52,.63,stone.r));
 }
 if(stream>0.){
    // A positive phase velocity along northing carries highlights *south*.
    vec2 flow=vec2((m.x-channel.x)*.068,(m.y+wind*2000.)*.068);
    vec2 glint=textureLod(ridges,flow*.094,clamp(log2(max(.1,footprint*3.2)),0.,8.)).rg;
    float curl=.5+.5*sin(flow.y*3.4+glint.r*6.);
    float edge=1.-smoothstep(.28,1.48+glint.y,abs(bank));
    float ripple=smoothstep(.51,.87,glint.r+.2*curl);
    float rapid=channel.w*smoothstep(.18,.89,glint.y+curl*.46);
    vec3 jade=mix(vec3(.018,.385,.501),vec3(.08,.818,.774),.27+.47*glint.y+.24*ripple);
    jade+=vec3(.037,.159,.163)*facets(flow*2.9)*(1.-smoothstep(.25,2.,footprint));
    jade=mix(jade,vec3(.375,.905,.884),smoothstep(-6.,-.5,bank)*.83);
    jade=mix(jade,vec3(.923,.986,.97),clamp(.82*edge+.94*rapid+.12*ripple,0.,1.));
    vec3 riverLight=jade*(.68+.32*shade)*mix(vec3(.17,.3,.445),vec3(1.),day);
    riverLight=mix(riverLight,apricot,.25*glow);
    surface=mix(surface,riverLight,stream);
 }
 surface=aerial(surface,ray,d,view.z,height,sun);
 // Thin veils collect over cold lakes and wet valleys near first light.
 if(worldInfo.w>1. && d>20. && view.z<3500.){
    float pool=exp(-max(0.,height)*.012)*glow*worldInfo.y;
    float mist=smoothstep(18.,430.,d)*pool*(.13+.21*stone.r);
    surface=mix(surface,horizonLight(ray,sun),mist);
 }
 if(view.z>1220.){
    float cover=storm.x;
    if(front.w<0.) cover=.66-.34*cos(front.z*.06981317-dot(m,vec2(.00034,.00016)));
    float bank=textureLod(cloudsTex,m/12566.37+front.z*vec2(3.,1.)/360.,max(0.,log2(d/10000.))).r;
    float slab=smoothstep(.85,1.02,bank+cover*.72)*smoothstep(1220.,2140.,view.z);
    slab*=1.-smoothstep(1250.,2090.,height);
    vec3 top=mix(vec3(.85,.9,.96),lowSun(sun),glow*.41)*(.19+.81*day);
    surface=mix(surface,top,slab*(.61+.27*bank));
 }
 float veil=storm.z*(1.-exp(-d*.0027))*(.42+.58*exp(-max(0.,height)*.0019));
 surface*=1.-storm.y*.42;
 surface=mix(surface,weatherColor(vec3(.68,.765,.825),eventInfo.x)*(.24+.76*day),veil);
 if(storm.w>0.){
    float angle=.54+1.4*sin(floor(front.z/9.)*17.);
    vec3 toBolt=vec3(sin(angle),.37,cos(angle))*abs(eventInfo.w)-local;
    float falloff=1./(1.+dot(toBolt,toBolt)*.000003);
    surface+=vec3(.17,.205,.29)*storm.w*(1.+2.*falloff*max(0.,dot(n,normalize(toBolt))));
 }
 color=vec4(mirror?surface:spectrum(surface),morph);
}
