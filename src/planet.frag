#version 300 es
precision highp float;
uniform vec3 screen;
uniform vec4 pose;
uniform highp sampler2D globe;
uniform highp sampler2D terrain;
uniform highp sampler2D ridges;
uniform highp sampler2D isles;
out vec4 color;
float hash(vec2 p){
 vec3 a=fract(p.xyx*vec3(.1031,.1030,.0973));
 a+=dot(a,a.yzx+33.33);
 return fract((a.x+a.y)*a.z);
}
void main(){
 vec2 p=(gl_FragCoord.xy-.5*screen.xy)/(.413*min(screen.x,screen.y)*screen.z);
 float r=length(p);
 float px=2.42/(min(screen.x,screen.y)*screen.z);
 vec3 blue=vec3(.21,.62,1.);
 if(r>1.){
   vec2 cell=p*screen.z*68.;
   float s=hash(floor(cell));
   float star=smoothstep(.91,1.,s)*(1.-smoothstep(0.,.19,length(fract(cell)-.5)));
   float sun=max(0.,.38+dot(normalize(p),vec2(-.54,.47)));
   vec2 q=p*screen.z;
   float band=exp(-abs(q.y-q.x*.59-.7)*2.2);
   float dust=textureLod(ridges,q*.1,1.).r;
   vec3 sky=vec3(.003,.008,.028)+vec3(.082,.098,.18)*band*dust;
   sky+=star*mix(vec3(.58,.75,1.),vec3(1.,.86,.68),hash(floor(cell)+17.));
   color=vec4(sky+blue*sun*(.46*exp((1.-r)*70.)+.13*exp((1.-r)*10.)),1.);
   return;
 }
 vec3 n=vec3(p,sqrt(max(0.,1.-r*r)));
 float y=dot(n.yz,pose.zw);
 float z=dot(n.yz,vec2(-pose.w,pose.z));
 vec2 uv=vec2((atan(n.x,z)+pose.x)*.15915494,asin(clamp(y,-1.,1.))*.31830989)+.5;
 float lod=max(0.,log2(326.*px/max(.15,n.z)));
 vec4 ground=vec4(0.);
 if(screen.z<3.9) ground=textureLod(globe,uv,lod);
 vec3 light=normalize(vec3(-.79,.52,.54));
 float d=dot(n,light);
 float day=smoothstep(-.19,.21,d);
 float ocean=smoothstep(.035,.16,ground.b-ground.r);
 vec2 wind=vec2(pose.y,0.);
 float clouds=0.;
 if(screen.z<3.9) clouds=textureLod(globe,uv+wind,lod).a;
 float shadow=clouds;
 float detail=smoothstep(1.35,3.9,screen.z);
 // Zoom is uniform across a draw. Skip all relief fetches at orbit.
 if(screen.z>1.35){
   vec2 field=textureLod(terrain,uv,lod).rg;
   float h=(field.r*255.-128.)/110.;
   float wet=(field.g*255.-128.)/80.;
   vec2 tile=uv*vec2(13.,6.5);
   vec4 hills=textureLod(ridges,tile,max(0.,log2(1060.*px)));
   vec4 stone=textureLod(ridges,mat2(4.,3.,-3.,4.)*tile,max(0.,log2(5300.*px)));
   float massif=smoothstep(.03,.46,h);
   float ridge=(hills.r-.41)+.26*(stone.r-.41);
   h+=ridge*mix(.093,.28,massif)+.018*(hills.g-.5)+.027*(stone.g-.5);
   float ice=smoothstep(.84,.91,abs(y)+.07*wet);
   float land=smoothstep(-.009,.009,h);
   float dry=clamp(.7-wet*.65-abs(abs(y)-.32)*2.+.25*(hills.g-.5),0.,1.);
   vec3 soil=mix(vec3(.096,.29,.18),vec3(.78,.57,.30),dry);
   soil=mix(soil,vec3(.46,.40,.33),smoothstep(.29,.69,h+.09*stone.g));
   soil=mix(soil,vec3(.94,.97,1.),smoothstep(.78,.91,h+.24*wet));
   soil=mix(vec3(.88,.78,.54),soil,smoothstep(.002,.035,h));
   soil*=.86+.23*stone.g+.16*ridge;
   vec3 sea=mix(vec3(.018,.128,.28),vec3(.055,.68,.68),pow(clamp(1.+h*3.6,0.,1.),3.));
   sea+=vec3(.33,.29,.22)*smoothstep(-.013,0.,h);
   // Two scales of filtered slopes. Undo the fine tile rotation before lighting.
   vec2 slope=(hills.ba-.502)+.78*mat2(.8,-.6,.6,.8)*(stone.ba-.502);
   vec2 stepUV=vec2(1./2048.,1./1024.);
   vec2 base=vec2(textureLod(terrain,uv+vec2(stepUV.x,0.),lod).r,
                  textureLod(terrain,uv+vec2(0.,stepUV.y),lod).r)-field.rr;
   slope=(slope*3.65+base*10.)*(.26+.74*massif);
   vec3 normal=normalize(n-vec3(slope,0.));
   float hillshade=clamp(1.+1.23*(dot(normal,light)-d),.27,1.64);
   vec3 bed=mix(sea,soil*hillshade,land);
   ground.rgb=mix(ground.rgb,mix(bed,vec3(.88,.94,.99)*hillshade,ice),detail);
   ocean=mix(ocean,(1.-land)*(1.-ice),detail);
   // Clouds project toward the center above the surface. Shadows track the sun.
   vec2 offset=.0016*vec2(1.,2.)/max(.36,n.z);
   float upper=textureLod(globe,uv+wind-p*offset,lod).a;
   float lower=textureLod(globe,uv+wind+light.xy*offset*1.6,lod+.35).a;
   clouds=mix(clouds,upper*(.69+.12*stone.g-.42*smoothstep(4.,12.,screen.z)),detail);
   shadow=mix(shadow,lower*1.32,detail);
 }
 // Preserve the landing geography during the transition to the curved mesh.
 vec2 m=(uv-.5)*vec2(628318.53,314159.27);
 float local=0.;
 if(length(m)<9930.){
   float coast=textureLod(ridges,m/17300.,lod).r;
   local=1.-smoothstep(6850.+coast*1610.,9860.,length(m)+coast*480.);
 }
 if(local>0.){
   vec4 data=textureLod(isles,m/20000.+.5,max(0.,log2(5120.*px)));
   float h=dot(data.rg,vec2(65280.,255.))/24.-256.;
   vec2 slope=tan((data.ba*255.-128.)/80.);
   vec3 normal=normalize(vec3(slope,1.));
   float high=smoothstep(100.,420.,h);
   vec3 leaf=mix(vec3(.59,.75,.16),vec3(.15,.64,.22),high);
   leaf=mix(leaf,vec3(.044,.44,.205),smoothstep(280.,880.,h));
   vec3 soil=mix(leaf,vec3(.39,.286,.28),smoothstep(.18,.41,1.-normal.z+.075*high));
   soil=mix(vec3(.90,.68,.32),soil,smoothstep(30.,137.,h));
   soil=mix(soil,vec3(.94,.97,1.),smoothstep(1360.,1580.,h-410.*(1.-normal.z)));
   float shade=clamp(.46+1.14*dot(normal,light),.26,1.43);
   vec3 water=mix(vec3(.019,.135,.31),vec3(.12,.72,.81),exp(min(h*.054,0.)));
   water+=.36*exp(-abs(h)*.16);
   float land=smoothstep(-2.,2.,h);
   ground.rgb=mix(ground.rgb,mix(water,soil*shade,land),local);
   ocean=mix(ocean,1.-land,local);
 }
 vec2 weather=uv+wind;
 float curl=textureLod(ridges,weather*vec2(7.,4.),lod+1.).g;
 clouds=clamp(clouds*(.92+.38*curl),0.,1.);
 float glitter=pow(max(0.,dot(n,normalize(light+vec3(0.,0.,1.)))),55.);
 vec3 surface=ground.rgb*(1.-.41*shadow)+ocean*glitter*vec3(.79,.77,.66);
 surface=mix(surface,mix(vec3(.60,.71,.83),vec3(1.,.994,.95),.45+.55*curl),.97*clouds);
 vec3 twilight=mix(vec3(.99,.44,.23),vec3(1.06,1.025,1.),smoothstep(-.045,.35,d));
 vec3 lit=surface*(vec3(.028,.045,.084)+day*twilight*(.28+.93*max(0.,d)));
 float rim=1.-n.z;
 lit+=blue*(.04+.56*rim*rim+.38*pow(rim,7.))*(.09+day);
 lit+=vec3(.83,.27,.06)*exp(-abs(d)*18.)*(.16+rim*.9);
 color=vec4(lit,1.);
}
