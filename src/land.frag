#version 300 es
precision highp float;
uniform highp sampler2D ridges;
uniform highp sampler2D isles;
uniform highp sampler2D reflection;
uniform highp sampler2DArray albedo;
uniform highp sampler2DArray normals;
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
 vec2 detail=fract(center/5.2)+p/5.2;
 vec2 rippleUV=fract(center/48.)+p/48.;
 vec4 breaks=texture(ridges,rippleUV);
 vec4 stone=texture(ridges,m/1700.);
 vec4 hill=texture(ridges,m/5700.);
 float pixelHeight=fwidth(height);
 float island=terrainSlope.z;
 vec2 grad=(texture(isles,m/20000.+.5).ba*255.-128.)/80.;
 vec2 slopeXZ=mix(terrainSlope.xy,tan(grad),island);
 vec3 n=normalize(vec3(slopeXZ.x,1.,slopeXZ.y));
 vec3 sunlight=mix(vec3(1.,.91,.75),vec3(1.,.74,.32),low);
 vec3 mist=mix(vec3(.012,.023,.05),vec3(.42,.686,.83),day);
 mist=mix(mist,vec3(.32,.55,.59),glow*.72);
 vec3 surface;
 if(height<=0.){
    if(mirror)discard;
    float t=wind*110.;
    vec2 w=textureLod(ridges,rippleUV*vec2(.7,2.)+vec2(t,-t*.4),max(0.,log2(d*.018))).ba-.502;
    vec2 rip=w+.65*(breaks.ba-.502);
    float bottom=exp(min(0.,height*.054));
    float fresnel=pow(1.-abs(ray.y),3.);
    vec3 deep=mix(vec3(.019,.141,.33),vec3(.019,.51,.65),bottom);
    vec3 sea=mix(deep,vec3(.045,.135,.24),fresnel);
    sea+=vec3(.28,.094,.024)*bottom*bottom;
    sea*=1.-.38*bottom*fresnel;
    vec3 normal=normalize(vec3(rip.x*.12,1.,rip.y*.21));
    vec3 reflected=reflect(ray,normal);
    float alignment=max(0.,dot(reflected,sun));
    vec3 sky=mix(mist,vec3(.053,.267,.52)*day,smoothstep(0.,.53,reflected.y));
    sea=mix(sea*(.035+.965*day),sky,.08+.225*fresnel);
    if(passInfo.w>0.){
       vec2 uv=gl_FragCoord.xy/passInfo.xy;
       uv+=rip*vec2(.017,.090)*smoothstep(.0,.064,abs(ray.y));
       uv=clamp(uv,.005,.995)*(passInfo.z<0.?.5:1.);
       vec4 image=textureLod(reflection,uv,0.);
       sea=mix(sea,image.rgb,.74*passInfo.w*image.a*(.13+.87*fresnel));
    }
    sea+=sunlight*day*(.22*pow(alignment,55.)+1.7*pow(alignment,1250.));
    sea+=vec3(.86,.96,1.)*day*smoothstep(.104,.252,rip.y)*(.55+.45*fresnel);
    float wave=height+min(6.,pixelHeight)*2.2*(breaks.g-.5)+.034*sin(1100.*wind+stone.r*18.)+.09*breaks.g;
    float fringe=max(.024,min(7.,pixelHeight*1.45));
    float foam=1.-smoothstep(fringe*.15,fringe*1.6,abs(wave+.065));
    foam+=.35*(1.-smoothstep(0.,fringe,abs(wave+.145)));
    // A broken line of froth touches the wet sand as the outer ring recedes.
    foam+=.58*(1.-smoothstep(.0,fringe*.7,-height))*(.23+breaks.g);
    surface=mix(sea,vec3(.96,.99,1.)*(.12+.88*day),clamp(foam+.15*bottom*breaks.g,0.,1.));
 }else{
    float slope=1.-n.y;
    float grain=hill.r*.6+stone.g*.4-.45;
    float ledge=height+grain*105.;
    float beach=1.-smoothstep(7.+23.*island,28.+109.*island,height+grain*(9.+40.*island));
    float high=smoothstep(100.,420.,ledge);
    vec3 lime=mix(vec3(.59,.75,.16),vec3(.15,.64,.22),high);
    vec3 leaf=mix(lime,vec3(.044,.44,.205),smoothstep(280.,880.,ledge));
    float dry=smoothstep(.16,.85,.53-biome.y*.68-abs(abs(tex.y-.5)-.17));
    leaf=mix(leaf,vec3(.76,.53,.21),dry*(1.-island)*.83);
    vec3 rock=mix(vec3(.52,.35,.255),vec3(.335,.254,.31),high);
    float cliff=smoothstep(.18,.41,slope+.18*grain+.075*high);
    vec3 base=mix(leaf,rock,cliff);
    float drySand=smoothstep(.015,.315,height+.026*breaks.g);
    vec3 sand=mix(vec3(.49,.38,.217),vec3(.765,.538,.211),drySand);
    base=mix(base,sand,beach);
    float snow=smoothstep(1360.,1580.,ledge-410.*slope+1280.*smoothstep(.71,.98,abs(tex.y-.5)*2.));
    base=mix(base,vec3(.88,.949,1.),snow);
    base*=.92+.15*stone.g+.14*grain;
    if(!mirror && d<145.){
       float layer=snow>.6?3.:(beach>.52?1.:(cliff>.42?2.:(biome.y>.54?4.:0.)));
       float near=1.-smoothstep(5.,130.,d);
       float level=clamp(log2(max(1.,d*.32)),0.,10.);
       vec3 material=textureLod(albedo,vec3(detail,layer),level).rgb;
       vec2 bump=textureLod(normals,vec3(detail,layer),level).rg-.5;
       base*=1.+near*(dot(material,vec3(.24,.6,.16))-.36)*.54;
       n=normalize(n+vec3(bump.x,0.,-bump.y)*.45*near);
    }
    float diffuse=dot(n,sun);
    float direct=(.27*smoothstep(-.04,.085,diffuse)+.73*max(0.,diffuse))*shade;
    vec3 shadow=mix(vec3(.11,.12,.18),vec3(.18,.275,.33),n.y);
    vec3 lit=base*(shadow+sunlight*direct*1.12)+vec3(.022,.025,.054);
    float rim=pow(clamp(1.-dot(n,-ray),0.,1.),3.)*smoothstep(-.04,.55,diffuse);
    lit+=vec3(.87,.99,.68)*rim*(.29+.82*low)*shade*(1.-beach);
    float edge=pow(clamp(1.-abs(dot(n,-ray)),0.,1.),6.);
    lit+=edge*(1.-beach)*vec3(1.,.966,.66)*low*smoothstep(-.09,.14,diffuse)*shade*.87;
    lit=min(lit,vec3(.78))+.22*(1.-exp(-max(vec3(0.),lit-.78)*3.8));
    surface=lit*(.022+.978*day);
 }
 float fog=1.-exp(-max(0.,d-view.z)*(.000071+.000268*low));
 fog*=1.-smoothstep(1100.,11000.,view.z);
 surface=mix(surface,mist,fog);
 surface+=vec3(.92,.58,.22)*glow*pow(max(0.,dot(ray,sun)),14.)*.24*fog;
 color=vec4(surface,morph);
}
