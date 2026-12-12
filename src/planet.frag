#version 300 es
precision highp float;
uniform vec3 screen;
uniform vec4 pose;
uniform highp sampler2D globe;
uniform highp sampler2D terrain;
uniform highp sampler2D ridges;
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
 vec3 blue=vec3(.19,.57,1.);
 if(r>1.){
   vec2 cell=p*screen.z*68.;
   float s=hash(floor(cell));
   float star=smoothstep(.94,1.,s)*(1.-smoothstep(0.,.19,length(fract(cell)-.5)));
   float sun=max(0.,.38+dot(normalize(p),vec2(-.54,.47)));
   vec3 sky=vec3(.009,.016,.043)+star*vec3(.78,.87,1.);
   color=vec4(sky+blue*sun*(.34*exp((1.-r)*66.)+.09*exp((1.-r)*10.)),1.);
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
 float glitter=pow(max(0.,dot(n,normalize(light+vec3(0.,0.,1.)))),55.);
 vec3 surface=ground.rgb*(1.-.28*shadow)+ocean*glitter*vec3(.79,.77,.66);
 surface=mix(surface,vec3(.99,1.,1.),.91*clouds);
 vec3 lit=surface*(.055+day*(.26+.92*max(0.,d)));
 float rim=1.-n.z;
 lit+=blue*(.04+.56*rim*rim+.38*pow(rim,7.))*(.09+day);
 lit+=vec3(.62,.21,.07)*exp(-abs(d)*14.)*(.22+rim);
 color=vec4(lit,1.);
}
