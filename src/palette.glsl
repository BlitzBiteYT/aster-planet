#ifndef WORLD_INFO
#define WORLD_INFO
uniform highp vec4 worldInfo,eventInfo;
#endif
// Display-space swatches shared by the map, terrain, vegetation and sky.
const vec3 lagoon = vec3(.13,.746,.706);
const vec3 deepSea = vec3(.031,.265,.467);
const vec3 canopy = vec3(.502,.725,.31);
const vec3 slate = vec3(.263,.345,.443);
const vec3 sand = vec3(.965,.812,.518);
const vec3 horizonBlue = vec3(.605,.863,.948);
const vec3 apricot = vec3(1.,.59,.365);
vec3 coast(float height){
 return mix(deepSea,lagoon,exp(min(0.,height*.036)));
}
float iceCover(vec3 climate){return 1.-smoothstep(.12,.21,climate.x);}
float lavaBasin(vec2 m,vec3 climate){
 if(worldInfo.x==6. && eventInfo.w<0.)return climate.z;
 return climate.z*(1.-smoothstep(680.,820.,length(m-vec2(4920.,-1050.))));
}
vec3 waterBiome(vec3 water,vec2 m,vec3 climate,float day,float vein){
 vec3 ice=mix(vec3(.34,.7,.83),vec3(.75,.94,1.),smoothstep(.38,.68,vein));
 vec3 lava=mix(vec3(.21,.064,.089),vec3(.99,.17,.022),smoothstep(.29,.42,vein));
 lava=mix(lava,vec3(1.,.84,.12),smoothstep(.41,.56,vein));
 return mix(mix(water,ice*(.28+.72*day),iceCover(climate)),lava,lavaBasin(m,climate));
}
// Shared enamel-like land colors, in display space.
vec3 terrainColor(float h, float slope, vec3 climate){
 float meadow=smoothstep(90.,315.,h);
 float alpine=smoothstep(340.,680.,h);
 vec3 leaf=mix(canopy,vec3(.153,.545,.322),meadow);
 leaf=mix(leaf,vec3(.094,.385,.321),alpine);
 float heat=climate.x-h*.00029;
 float pine=1.-smoothstep(.35,.58,heat);
 float gold=smoothstep(.43,.59,climate.y)*smoothstep(.29,.57,heat);
 float desert=smoothstep(.73,.87,climate.y)*smoothstep(.29,.56,heat);
 leaf=mix(leaf,vec3(.105,.39,.265),pine*.85);
 leaf=mix(leaf,vec3(.91,.64,.16),gold);
 vec3 rock=mix(vec3(.52,.444,.362),slate,meadow);
 vec3 base=mix(leaf,rock,smoothstep(.192,.309,slope+.044*alpine));
 float strata=smoothstep(.44,.52,fract(h/48.));
 vec3 red=mix(vec3(.72,.235,.115),vec3(.95,.425,.16),strata);
 base=mix(base,mix(vec3(.94,.56,.25),red,smoothstep(.018,.17,slope)),desert);
 base=mix(base,mix(vec3(.195,.157,.219),vec3(.35,.22,.224),slope),climate.z);
 float grassline=smoothstep(1.3,8.5,h);
 vec3 shore=mix(vec3(.57,.397,.244),sand*vec3(.96,.823,.834),smoothstep(.012,.33,h));
 base=mix(shore,base,max(grassline,climate.z));
 float snow=max(smoothstep(1320.,1490.,h-430.*slope),1.-smoothstep(.09,.23,heat+.17*slope));
 return mix(base,mix(vec3(.775,.857,.955),vec3(.235,.287,.394),smoothstep(.22,.45,slope)),snow);
}

// Aerial stand shadows continue beyond the last individual tree.
// The climate atlas carries the same forest field as the CPU root sampler.
vec3 woodlandSoil(vec3 base,float cover,float h,float slope,vec3 zone){
 float dry=smoothstep(.5,.86,zone.y);
 float strength=smoothstep(.04+.42*dry,.90,cover);
 strength*=smoothstep(1.,8.,h)*(1.-smoothstep(680.,870.,h))*(1.-smoothstep(.08,.19,slope));
 return mix(base,base*vec3(.42,.63,.66)+vec3(.014,.036,.035),strength);
}

// Moonlit valleys stay readable even on the dark side of the cycle.
vec3 nightLand(vec3 base,vec3 n,vec3 sun){
 float light=max(0.,dot(n,-sun));
 return vec3(.019,.041,.097)+base*vec3(.098,.194,.32)*(.38+light)
       +vec3(.077,.145,.216)*light*light;
}

// An immersed ray is extinguished by water before it reaches distant terrain.
// The sky and ground use the same limit so no silhouette survives the haze.
vec3 submergedLight(vec3 ray,float depth,float clock,float day){
 float light=exp(-.064*depth)*(.22+.78*day);
 vec2 p=ray.xz/max(.14,ray.y);
 float caustic=sin(19.*p.x+7.*p.y+clock*500.)*sin(23.*p.y-9.*p.x+clock*390.);
 float window=smoothstep(.48,.81,ray.y+caustic*.04);
 vec3 scatter=mix(vec3(.012,.104,.169),vec3(.112,.54,.555),light*(.53+.42*ray.y));
 return mix(scatter,vec3(.42,.908,.875),light*window*(.83+.13*caustic));
}

// Keep highlights and value contrast, recolour the dominant pigments of
// other bodies. Use the same transform from the globe down to individual leaves.
// x = family, yzw = foliage, air/water and mineral variation.
uniform highp vec4 prism;
vec3 pigment(vec3 c){
 int family=int(prism.x);
 if(family==0)return c;
 float leaf=max(0.,c.g-max(c.r,c.b));
 float sky=max(0.,c.b-c.r);
 float warm=max(0.,c.r-c.b);
 // Compute masks before recolouring so snow, foam and specular whites
 // remain neutral. The mirror is transformed once, at the water surface.
 c+=leaf*prism.y*vec3(.39,.09,-.32)
   +sky*prism.z*vec3(.24,-.16,.065)
   +warm*prism.w*vec3(-.09,.23,.32);
 if(family==1)return c+leaf*vec3(1.04,-.61,.67)+sky*vec3(.56,-.18,.04);
 if(family==2)return c+leaf*vec3(.04,-.14,.99)+sky*vec3(-.09,.20,-.18)+warm*vec3(0.,-.18,.41);
 if(family==3)return c+leaf*vec3(1.22,-.29,-.11)+sky*vec3(.73,-.08,-.27);
 if(family==4)return c+leaf*vec3(.68,-.42,1.12)+sky*vec3(.11,.07,-.13)+warm*vec3(-.32,-.14,.65);
 return c+leaf*vec3(.79,-.11,.34)+sky*vec3(.30,-.31,0.)+warm*vec3(.03,-.28,.08);
}

// Keep the stellar tint on designed worlds while preserving material cues.
vec3 spectrum(vec3 c){
 vec3 tinted=pigment(c);
 if(eventInfo.w>=0.)return tinted;
 float temp=worldInfo.x;
 vec3 balance=temp<3.?vec3(.894,.986,1.055):temp>4.?vec3(1.06,.961,.861):vec3(1.);
 return mix(c,tinted,.32)*balance;
}

// The sun travels through positive X at sunset and negative X at dawn.
// A cooler dawn and a copper sunset share the same six-minute clock.
vec3 lowSun(vec3 light){
 return mix(vec3(1.,.47,.19),vec3(1.,.63,.49),smoothstep(.1,.6,-light.x));
}
vec3 directLight(vec3 light){
 return mix(lowSun(light)*vec3(1.16,1.13,1.18),vec3(1.,.94,.79),
            smoothstep(.035,.56,light.y));
}
vec3 horizonLight(vec3 ray,vec3 light){
 float day=smoothstep(-.20,.18,light.y);
 float twilight=1.-smoothstep(.015,.44,abs(light.y));
 float forward=max(dot(ray,light),0.);
 vec3 sky=mix(vec3(.064,.128,.256),horizonBlue,day);
 vec3 belt=mix(vec3(.65,.415,.59),lowSun(light),.24+.76*forward);
 return mix(sky,belt,twilight*.92)+twilight*vec3(.21,.122,.048)*forward*forward;
}
// Approximate integrated density along the sightline with an exponential
// scale height. Short wavelengths scatter out first. Fade to the same thin
// vertical air column as the regional map during the orthographic handover.
vec3 aerial(vec3 surface,vec3 ray,float distanceM,float eye,float height,vec3 light){
 float low=1.-smoothstep(.02,.53,light.y);
 float density=exp(-max(0.,eye+height)*.00026);
 float path=max(0.,distanceM-max(eye,0.))*(.000068+.000222*low)*density;
 float column=.055*smoothstep(400.,10500.,eye);
 vec3 transmission=exp(-vec3(.77,1.,1.26)*(path+column));
 return mix(horizonLight(ray,light),surface,pow(transmission,vec3(worldInfo.y)));
}

// The ocean samples the same bolt silhouette as the sky. Positive height
// traces the trunk from the horizon, alternate strikes bridge two clouds.
vec3 discharge(vec3 ray,float seconds,float width){
 float cycle=floor(seconds/9.);
 float target=.54+1.4*sin(cycle*17.);
 float az=atan(ray.x,ray.z)-target;
 float dx=atan(sin(az),cos(az));
 bool bridge=mod(cycle,3.)==1.;
 float h=bridge?dx+.24:ray.y;
 float u=bridge?ray.y-.31:dx;
 float seed=cycle*7.63;
 float bend=.033*sin(h*18.+seed)+.014*sin(h*71.-seed)+.007*sin(h*176.+seed);
 bend+=.006*sin(379.*h-2.*seed)+.003*sin(h*813.);
 float dist=abs(u-bend);
 float branch=0.;
 if(worldInfo.w>1.){
   for(int i=0;i<4;i++){
     float root=.16+float(i)*.082;
     float k=root-h;
     float split=(mod(float(i),2.)*2.-1.)*k*(.87+float(i)*.127);
     float f=abs(u-bend-split+(.016*sin(k*86.)+.006*sin(k*270.))*smoothstep(0.,.04,k));
     branch+=step(0.,k)*(1.-smoothstep(.055,.183,k))*(1.-smoothstep(0.,width*1.26,f)+.28*exp(-f*110.));
   }
 }
 float core=1.-smoothstep(width*.26,width,dist);
 float envelope=(1.-smoothstep(.43,.59,h))*smoothstep(-.04,.01,h);
 float glow=exp(-dist*80.);
 return vec3(.63,.77,1.)*(.112+.37*exp(-abs(dx)*4.)+envelope*(2.*core+glow+.95*branch));
}
vec3 weatherColor(vec3 haze,float kind){
 if(kind==9.)return vec3(.87,.524,.251);
 if(kind==10.)return vec3(.385,.269,.284);
 if(kind==8.)return vec3(.855,.925,1.);
 return haze;
}
