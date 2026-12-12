uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;

uniform highp sampler2D ridges;
uniform highp sampler2D isles;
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

void main(){
 float height=biome.x;
 // passInfo.z is +1 for the mirrored mesh, -1 on the reduced surface.
 bool mirror=passInfo.z>.5;
 vec3 ray=normalize(local);
 float d=length(local);
 float day=smoothstep(-.19,.20,sun.y);
 float glow=exp(-abs(sun.y)*6.);
 float low=1.-smoothstep(.03,.57,sun.y);
 vec2 m=(tex-.5)*vec2(628318.53,314159.27);
 vec2 center=(origin.xy-.5)*vec2(628318.53,314159.27);
 vec2 p=local.xz;

 vec2 rippleUV=mod(center/48.,10.)+p/48.;
 vec4 breaks=texture(ridges,rippleUV);
 vec4 stone=texture(ridges,m/1700.);

 float pixelHeight=fwidth(height);
 float island=terrainSlope.z;
 // Broad faces read as a single color rather than a field of flecks.
 float normalLod=clamp(log2(max(1.,d/4000.)),1.15,2.25);
 vec2 grad=(textureLod(isles,m/20000.+.5,normalLod).ba*255.-128.)/80.;
 vec2 slopeXZ=mix(terrainSlope.xy,tan(grad),island);
 vec3 n=normalize(vec3(slopeXZ.x,1.,slopeXZ.y));
 vec3 sunlight=mix(vec3(1.,.91,.75),vec3(1.,.74,.32),low);
 vec3 mist=mix(vec3(.09,.173,.304),vec3(.42,.686,.83),day);
 mist=mix(mist,vec3(.32,.55,.59),glow*.72);

 vec3 surface;
 if(height<=0.){
    if(mirror)discard;
    float t=wind*110.;
    vec2 w=textureLod(ridges,rippleUV*vec2(.7,2.)+vec2(t,-t*.4),max(0.,log2(d*.018))).ba-.502;
    vec2 rip=w+.65*(breaks.ba-.502);
    float bottom=exp(min(0.,height*.061));
    float fresnel=pow(1.-abs(ray.y),3.);
    vec3 deep=mix(vec3(.026,.182,.393),vec3(.022,.568,.691),bottom);
    vec3 sea=mix(deep,vec3(.045,.135,.24),fresnel);
    sea+=vec3(.28,.094,.024)*bottom*bottom;
    sea*=1.-.38*bottom*fresnel;
    vec3 normal=normalize(vec3(rip.x*.12,1.,rip.y*.21));
    vec3 reflected=reflect(ray,normal);
    float alignment=max(0.,dot(reflected,sun));
    vec3 sky=mix(mist,vec3(.053,.267,.52)*day,smoothstep(0.,.53,reflected.y));
    vec3 nightSea=vec3(.012,.054,.149)+vec3(.028,.121,.16)*bottom;
    sea=mix(mix(nightSea,sea,day),sky,.08+.225*fresnel);
    sea+=vec3(.60,.86,1.)*(1.-day)*pow(max(0.,dot(reflected,-sun)),230.);
    if(passInfo.w>0.){
       vec2 uv=gl_FragCoord.xy/passInfo.xy;
       uv+=rip*vec2(.017,.090)*smoothstep(.0,.064,abs(ray.y));
       uv=clamp(uv,.005,.995)*(passInfo.z<0.?.5:1.);
       vec4 image=textureLod(reflection,uv,0.);
       sea=mix(sea,image.rgb,.74*passInfo.w*image.a*(.13+.87*fresnel));
    }
    sea+=sunlight*day*(.22*pow(alignment,55.)+1.7*pow(alignment,1250.)*(1.-.85*smoothstep(300.,4200.,view.z)));
    sea+=vec3(.86,.96,1.)*day*smoothstep(.124,.288,rip.y)*(.55+.45*fresnel);
    float wave=height+min(6.,pixelHeight)*2.2*(breaks.g-.5)+.034*sin(1100.*wind+stone.r*18.)+.09*breaks.g;
    float fringe=max(.024,min(7.,pixelHeight*1.45));
    float foam=1.-smoothstep(fringe*.15,fringe*1.6,abs(wave+.065));
    foam+=.35*(1.-smoothstep(0.,fringe,abs(wave+.145)));
    // A broken line of froth touches the wet sand as the outer ring recedes.
    foam+=.58*(1.-smoothstep(.0,fringe*.7,-height))*(.23+breaks.g);
    surface=mix(sea,vec3(.96,.99,1.)*(.29+.71*day),clamp(foam+.15*bottom*breaks.g,0.,1.));
    surface=waterBiome(surface,m,climate,day,breaks.r+.065*sin(wind*480.+stone.r*11.));
 }else{
    float slope=1.-n.y;
    float beach=1.-smoothstep(1.3,8.5,height);
    vec3 base=terrainColor(height,slope,climate);
    float diffuse=dot(n,sun);
    float direct=(.25*smoothstep(-.036,.088,diffuse)+.19*smoothstep(.46,.68,diffuse)+.56*max(0.,diffuse))*shade;
    vec3 shadow=mix(vec3(.11,.12,.18),vec3(.18,.275,.33),n.y);
    vec3 lit=base*(shadow+sunlight*direct*1.12)+vec3(.022,.025,.054);
    float rim=pow(clamp(1.-dot(n,-ray),0.,1.),3.)*smoothstep(-.04,.55,diffuse);
    lit+=vec3(.87,.99,.68)*rim*(.29+.82*low)*shade*(1.-beach);
    float edge=pow(clamp(1.-abs(dot(n,-ray)),0.,1.),6.);
    lit+=edge*(1.-beach)*vec3(1.,.966,.66)*low*smoothstep(-.09,.14,diffuse)*shade*.87;
    lit=min(lit,vec3(.78))+.22*(1.-exp(-max(vec3(0.),lit-.78)*3.8));
    surface=mix(nightLand(base,n,sun),lit,day);
    float embers=climate.z*(1.-smoothstep(0.,52.,height));
    surface+=vec3(1.,.19,.02)*embers*(.16+.84*smoothstep(.52,.63,stone.r));
 }
 float fog=1.-exp(-max(0.,d-view.z)*(.000083+.000243*low));
 fog*=1.-smoothstep(1100.,11000.,view.z);
 surface=mix(surface,mist,fog);
 surface+=vec3(.92,.58,.22)*glow*pow(max(0.,dot(ray,sun)),14.)*.24*fog;
 if(view.z>1600.){
    float cover=storm.x;
    if(front.w<0.) cover=.66-.34*cos(front.z*.06981317-dot(m,vec2(.00034,.00016)));
    float bank=textureLod(cloudsTex,m/12566.37+front.z*vec2(3.,1.)/360.,max(0.,log2(d/10000.))).r;
    surface=mix(surface,vec3(.85,.9,.96)*(.19+.81*day),.56*smoothstep(1600.,3500.,view.z)*smoothstep(.85,1.02,bank+cover*.72));
 }
 float veil=storm.z*(1.-exp(-d*.0027))*(.42+.58*exp(-max(0.,height)*.0019));
 surface*=1.-storm.y*.42;
 surface=mix(surface,vec3(.68,.765,.825)*(.24+.76*day),veil);
 surface+=vec3(.17,.205,.29)*storm.w;
 color=vec4(surface,morph);
}
