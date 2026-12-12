uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;

uniform vec3 screen;
uniform vec3 sun;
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
 // Match the local tangent plane during the orthographic handover.
 vec2 center=vec2(pose.x*.15915494,asin(clamp(pose.w,-1.,1.))*.31830989)+.5;
 vec2 regionalUV=center+p*vec2(.15915494/max(.025,pose.z),.31830989);
 uv=mix(uv,regionalUV,smoothstep(3.9,6.,screen.z));
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.x=fract(uv.x);
 float lod=max(0.,log2(326.*px/max(.15,n.z)));
 vec4 ground=vec4(0.);
 if(screen.z<3.9) ground=textureLod(globe,uv,lod);
 float region=smoothstep(1.8,6.,screen.z);
 vec3 light=normalize(mix(vec3(-.79,.52,.54),sun.xzy,region));
 vec3 moon=vec3(.024,.079,.164);
 float d=mix(dot(n,light),light.z,region);
 float day=smoothstep(-.19,.21,d);
 float ocean=smoothstep(.035,.16,ground.b-ground.r);
 vec2 wind=vec2(pose.y,0.);
 float clouds=0.;
 if(screen.z<3.9) clouds=textureLod(globe,uv+wind,lod).a;
 float shadow=clouds;
 float terrainHeight=0.;
 float detail=smoothstep(1.35,3.9,screen.z);
 // Zoom is uniform across a draw. Skip all relief fetches at orbit.
 if(screen.z>1.35){
   vec2 field=textureLod(terrain,uv,lod).rg;
   float h=(field.r*255.-128.)/110.;
   float wet=(field.g*255.-128.)/80.;
   vec2 tile=uv*vec2(13.,6.5);
   vec4 hills=textureLod(ridges,tile,max(0.,log2(1060.*px)));
   vec4 stone=textureLod(ridges,tile*2.,max(0.,log2(2120.*px)));
   float ridge=hills.r-.4;
   float spine=stone.r-.4;
   h+=ridge*.117+spine*.039;
   float peaks=textureLod(ridges,uv*vec2(7.,3.5)+vec2(.522,.306),lod).r;
   float massif=smoothstep(0.,.26,h);
   float height=h*230.+massif*(h*h*890.+pow(peaks,3.)*1130.+ridge*195.+spine*70.);
   terrainHeight=height;
   float land=smoothstep(-1.,1.,height);
   vec3 sea=mix(vec3(.022,.152,.34),vec3(.065,.63,.71),exp(min(0.,height*.06)));
   sea+=.24*exp(-abs(height)*.4);
   // Shading follows the same relief scales used on the ground.
   vec2 slope=(hills.ba-.502)+.52*(stone.ba-.502);
   vec2 stepUV=vec2(1./2048.,1./1024.);
   vec2 base=vec2(textureLod(terrain,uv+vec2(stepUV.x,0.),lod).r,
                  textureLod(terrain,uv+vec2(0.,stepUV.y),lod).r)-field.rr;
   slope=(slope*1.23+base*9.)*(.21+.79*massif);
   vec3 normal=normalize(mix(n,vec3(0.,0.,1.),region)-vec3(slope,0.));
   float hillshade=clamp(1.+1.23*(dot(normal,light)-d),.27,1.64);
   vec3 soil=terrainColor(height,1.-normalize(vec3(slope,1.)).z,climateAt(uv,wet,0.));
   vec3 bed=mix(sea,soil*hillshade,land);
   ground.rgb=mix(ground.rgb,bed,detail);
   ocean=mix(ocean,1.-land,detail);
   moon=mix(moon,nightLand(soil,normal.xzy,sun),land);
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
   vec4 data=textureLod(isles,m/20000.+.5,max(1.35,log2(5120.*px)));
   float h=mix(terrainHeight,dot(data.rg,vec2(65280.,255.))/24.-256.,local);
   vec2 slope=tan((data.ba*255.-128.)/80.);
   vec3 normal=normalize(vec3(slope,1.));
   vec3 climate=climateAt(uv,.32,local);
   vec3 soil=terrainColor(h,1.-normal.z,climate);
   local=smoothstep(0.,.20,local);
   moon=mix(moon,mix(vec3(.012,.054,.149),nightLand(soil,normal.xzy,sun),step(0.,h)),local);
   float shade=clamp(.46+1.14*dot(normal,light),.26,1.43);
   vec3 water=mix(vec3(.019,.135,.31),vec3(.12,.72,.81),exp(min(h*.054,0.)));
   water=waterBiome(water,m,climate,1.,.5);
   water+=.36*exp(-abs(h)*.16);
   float land=smoothstep(-1.,1.,h);
   ground.rgb=mix(ground.rgb,mix(water,soil*shade,land),local);
   ocean=mix(ocean,1.-land,local);
 }
 vec2 drift=front.z*vec2(3.,1.)/360.;
 float bank=textureLod(cloudsTex,m/12566.37+drift,max(0.,log2(4050.*px))).r;
 float cover=storm.x;
 if(front.w<0.) cover=.66-.34*cos(front.z*.06981317-dot(m,vec2(.00034,.00016)));
 clouds=max(clouds*(1.-.93*region)*min(1.,cover*3.),.56*smoothstep(.85,1.02,bank+cover*.72));
 shadow*=1.-region;
 vec2 weather=uv+wind;
 float curl=textureLod(ridges,weather*vec2(7.,4.),lod+1.).g;
 clouds=clamp(clouds*(.92+.38*curl),0.,1.);
 float glitter=(1.-region)*pow(max(0.,dot(n,normalize(light+vec3(0.,0.,1.)))),55.);
 vec3 surface=ground.rgb*(1.-.41*shadow)+ocean*glitter*vec3(.79,.77,.66);
 surface=mix(surface,mix(vec3(.60,.71,.83),vec3(1.,.994,.95),.45+.55*curl),.97*clouds);
 vec3 twilight=mix(vec3(.99,.44,.23),vec3(1.06,1.025,1.),smoothstep(-.045,.35,d));
 vec3 lit=surface*(vec3(.028,.045,.084)+day*twilight*(.28+.93*max(0.,d)));
 float rim=1.-n.z;
 lit+=blue*(.04+.56*rim*rim+.38*pow(rim,7.))*(.09+day);
 lit+=vec3(.83,.27,.06)*exp(-abs(d)*18.)*(.16+rim*.9);
 lit=mix(lit,moon,region*(1.-smoothstep(-.19,.20,sun.y)));
 color=vec4(lit,1.);
}
