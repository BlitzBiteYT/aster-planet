uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;
uniform vec4 sky;
uniform vec4 angles;
uniform vec3 sun,systemSky;
uniform float wind;
uniform float submerged;
uniform highp sampler2D ridges;
out vec4 color;
float hash(vec2 p){
 vec3 q=fract(p.xyx*vec3(.11369,.13787,.09987));
 q+=dot(q,q.yzx+19.19);
 return fract((q.x+q.y)*q.z);
}
// Project a sphere in the tangent basis of the eye ray. Use the same
// planet stream for latitude, colour, orbital phase and ring inclination.
vec3 satellite(vec3 background,vec3 ray,vec3 axis,float radius,float phase,
               vec3 stone,bool rings,float dim){
 if(dim<=0. || dot(ray,axis)<=0.)return background;
 vec3 east=normalize(vec3(axis.z,0.,-axis.x));
 vec3 north=cross(axis,east);
 vec2 p=vec2(dot(ray,east),dot(ray,north))/radius;
 float r=dot(p,p);
 if(r>7.)return background;
 vec2 ring=mat2(.94,-.342,.342,.94)*p;
 float d=length(ring*vec2(1.,3.9));
 float opacity=(1.-smoothstep(2.11,2.31,d))*smoothstep(1.21,1.34,d);
 opacity*=.55+.28*sin(23.*d)+.13*cos(84.*d);
 vec3 band=stone*.88+vec3(.21,.18,.15);
 vec3 base=background;
 if(r<1.){
   vec3 n=vec3(p,sqrt(1.-r));
   float light=dot(n,normalize(vec3(cos(phase),.23,sin(phase))));
   vec2 coord=n.xy*.33+n.z*.125+worldInfo.z*.031;
   float grain=textureLod(ridges,coord,1.2).r;
   float belt=rings?.09*sin(24.*ring.y+4.*grain):0.;
   vec3 body=stone*(.14+.86*smoothstep(-.05,.68,light))*(.79+.34*grain+belt);
   body+=vec3(.22,.37,.5)*pow(1.-n.z,3.);
   base=mix(background,body,smoothstep(.0,.048,1.-r));
 }
 if(rings && (r>1. || ring.y<0.))base=mix(base,band,opacity);
 return mix(background,base,dim);
}
vec3 heavens(vec3 air,vec3 ray,float day,float h,float t){
 float seed=worldInfo.z;
 float night=(1.-day)*smoothstep(.0,.12,h);
 if(night<=0.)return air;
 float a=systemSky.x>=0.?(systemSky.y>.5?-.85:.85):.58*sin(seed*1.81);
 vec3 axis=normalize(vec3(a,.32+.08*cos(seed),1.));
 // Systems with a visible ringed neighbour already have a primary.
 bool giant=systemSky.x<0. && mod(seed,4.)<2.;
 float phase=seed*.37+eventInfo.z*1.8+t*.0174533;
 vec3 stone=mix(vec3(.94,.65,.45),vec3(.48,.73,.98),.5+.5*sin(seed));
 air=satellite(air,ray,axis,giant?.131:.057,phase,stone,giant,night*.94);
 if(mod(seed,3.)>0.){
    vec3 small=normalize(vec3(a>0.?-1.12:1.12,.23,1.));
    air=satellite(air,ray,small,.037,phase+1.3,vec3(.88,.87,1.),false,night);
 }
 if(worldInfo.w>1. && night>0.){
    float haze=textureLod(ridges,ray.xy*.8+ray.z*.54+seed*.1,2.).r;
    float belt=abs(dot(ray,vec3(.3,.82,-.47))+.22*(haze-.5));
    air+=night*vec3(.13,.049,.17)*exp(-14.*belt)*haze*haze;
    float clock=t/12.+seed*.073;
    float k=fract(clock);
    if(k<.105){
       vec2 p=vec2(atan(ray.x,ray.z),h);
       vec2 head=vec2(sin(floor(clock)*43.)*.87+.56-8.*k,.52-2.3*k);
       vec2 delta=p-head;
       float trail=length(vec2(delta.x-clamp(delta.x,0.,.27),delta.y-.2875*delta.x));
       float energy=night*sin(k*29.91);
       air+=vec3(.65,.89,1.)*energy*exp(-trail*460.-max(0.,delta.x)*11.);
       if(mod(floor(clock),5.)==1. && worldInfo.w>2.){
          for(int j=1;j<=5;j++){
             vec2 offset=vec2(sin(float(j)*3.7)*.38,cos(float(j)*2.1)*.18);
             vec2 r=delta+offset;
             float tail=length(vec2(r.x-clamp(r.x,0.,.14),r.y-.31*r.x));
             air+=vec3(.94,.79,.67)*energy*exp(-tail*390.-max(0.,r.x)*14.);
          }
       }
    }
 }
 return air;
}

void main(){
 vec2 p=(gl_FragCoord.xy/sky.xy*2.-1.)*sky.zw;
 float z=angles.y+p.y*angles.x;
 vec3 ray=normalize(vec3(p.x*angles.w+z*angles.z,p.y*angles.y-angles.x,z*angles.w-p.x*angles.z));
 if(submerged>0.){
    color=vec4(spectrum(submergedLight(ray,submerged,wind,smoothstep(-.19,.2,sun.y))),1.);
    return;
 }
 float day=smoothstep(-.20,.18,sun.y);
 float twilight=1.-smoothstep(.015,.46,abs(sun.y));
 float h=max(0.,ray.y);
 float dotSun=clamp(dot(ray,sun),0.,1.);
 vec3 horizon=horizonLight(ray,sun);
 vec3 zenith=mix(vec3(.008,.017,.068),vec3(.055,.345,.735),day);
 vec3 violet=mix(vec3(.31,.166,.445),vec3(.245,.276,.585),smoothstep(.1,.6,-sun.x));
 zenith=mix(zenith,violet,twilight*.92);
 // Rayleigh phase and a narrower forward lobe around the solar disc.
 float mu=dot(ray,sun);
 vec3 air=mix(zenith,horizon,exp(-h*4.75));
 air+=vec3(.034,.077,.105)*(1.+mu*mu)*day*(1.-twilight);
 air+=mix(vec3(.18,.147,.085),vec3(.395,.145,.044),twilight)*pow(dotSun,7.)*day;
 air+=vec3(.155,.048,.078)*twilight*exp(-abs(h-.21)*9.);
 if(day<.98){
 // A star-dust band projected onto the sphere, independent of camera yaw.
 float band=dot(ray,vec3(.41,.79,-.455));
 float dust=textureLod(ridges,ray.xz*.87+ray.y*.43,1.).r;
 air+=vec3(.122,.119,.218)*exp(-abs(band+.12*(dust-.5))*8.)
      *(.24+1.4*dust)*(1.-day)*smoothstep(.02,.26,h);
 // Sparse, stable star positions on the celestial sphere.
 vec2 grid=vec2(atan(ray.x,ray.z),asin(ray.y))*76.;
 vec2 cell=floor(grid);
 float s=hash(cell);
 vec2 jitter=vec2(hash(cell+8.),hash(cell-4.))*.6+.2;
 float star=1.-smoothstep(.027,.204,length(fract(grid)-jitter));
 air+=mix(vec3(.68,.86,1.),vec3(1.,.79,.63),hash(cell-19.))*star*smoothstep(.941,1.,s)*(.105+1.18*(1.-day))*smoothstep(.0,.15,h);
 }
 air=heavens(air,ray,day,h,front.z);
 float disc=1.-smoothstep(.99935,.99952,dotSun);
 float corona=.20*pow(dotSun,95.)+.54*pow(dotSun,668.);
 air+=vec3(1.,.81,.41)*corona*smoothstep(-.14,.04,sun.y);
 float luna=max(0.,dot(ray,-sun));
 air+=vec3(.35,.65,1.)*(.29*pow(luna,90.)+.50*pow(luna,510.))*(1.-day);
 // The primary has a 360-second synodic period. Keep its halo at night.
 float lunarPhase=worldInfo.z*.71+front.z*.0174533;
 float shadow=1.-smoothstep(.001,.009,abs(fract(lunarPhase/6.2831853)-.75));
 air=satellite(air,ray,-sun,.044,lunarPhase, mix(vec3(.83,.93,1.),vec3(.82,.25,.09),shadow),false,1.-day);
 if(systemSky.x>=0.){
    vec3 accent=systemSky.x<.5?vec3(.51,1.,.92):systemSky.x<1.5?vec3(1.,.68,.39):systemSky.x<2.5?vec3(.72,.53,1.):vec3(.54,.79,1.);
    air+=accent*pow(dotSun,16.)*.105;
    // Keep the ring in sky coordinates as the player turns and pitches.
    vec3 axis=normalize(vec3(systemSky.y-.5,.38+.06*systemSky.z,1.));
    if(dot(ray,axis)>.92){
       vec3 right=normalize(cross(vec3(0.,1.,0.),axis));
       vec2 m=vec2(dot(ray,right),dot(ray,cross(axis,right)))/(.069+.013*systemSky.z);
       float d=dot(m,m);
       float ring=length(vec2(m.x,3.*m.y+.92*m.x));
       float bands=smoothstep(1.38,1.46,ring)*(1.-smoothstep(1.89,2.,ring));
       if(d<1.){
          vec3 n=vec3(m,sqrt(1.-d));
          vec3 lit=accent*clamp(dot(n,normalize(vec3(sun.x,.46,.35)))+.17,.09,1.);
          air=mix(air,lit,(1.-smoothstep(.93,1.,d))*(.93-.41*day));
       }
       if(d>1.||m.y<-.306*m.x)air=mix(air,accent,(.52+.13*cos(ring*42.))*bands);
    }
 }
 air=mix(air,vec3(1.,.998,.9),1.-disc);
 // A rare transit, phase locked to this planet's sky.
 float transit=fract(front.z/360.+worldInfo.z*.073);
 if(transit<.028 && day>.3){
   vec3 moon=normalize(sun+vec3((transit-.014)*10.,.005,0.));
   air=mix(air,vec3(.079,.085,.144),smoothstep(.99925,.99946,dot(ray,moon)));
 }
 float altitude=eventInfo.y;
 air=mix(air,horizon*.96,(worldInfo.y-.59)*.22*exp(-h*4.));
 if(storm.x>0. && altitude<3000.){
    // Perspective projection onto a moving cloud deck with a softer upper layer.
    vec2 uv=(front.xy+ray.xz*(max(0.,1980.-altitude)/(h+.102)))/vec2(12566.37,12566.37)
             +front.z*vec2(3.,1.)/360.;
    vec2 bank=texture(cloudsTex,uv).rg;
    float detail=abs(front.w)>.5?texture(cloudsTex,uv*3.-front.z/90.).r:.5;
    float mass=bank.x+.34*(detail-.5);
    float density=smoothstep(.79,.947,mass+storm.x*.72);
    float rim=smoothstep(.08,.31,bank.x-bank.y);
    vec3 base=mix(vec3(.639,.762,.877),vec3(.996,.984,.953),.38+rim*.62);
    base=mix(base,mix(violet,lowSun(sun),.29+.52*dotSun)+rim*vec3(.26,.39,.24),twilight*.93);
    base=mix(base,vec3(.12,.175,.28)+.29*bank.y,storm.y*.93);
    base*=.19+.81*day;
    // Sample offset slices along the ray through the deck. At steep angles
    // these stack up, at low angles they form separate sunlit ridgelines.
    if(worldInfo.w>=2. && abs(front.w)>.5){
       vec2 drift=ray.xz*.012/(h+.19);
       float layer=textureLod(cloudsTex,uv+drift,1.).r;
       float billow=textureLod(cloudsTex,uv+2.1*drift,1.6).r;
       float upper=smoothstep(.83,.99,.66*layer+.34*billow+storm.x*.65);
       float rimLight=max(0.,layer-bank.x)+.16*upper;
       base*=.84+.18*layer;
       base+=directLight(sun)*rimLight*(.46+.83*dotSun)*day*(1.-storm.y);
       density=max(density,.71*upper);
       if(worldInfo.w>3.){
          float back=textureLod(cloudsTex,uv+3.4*drift,2.).r;
          density=max(density,.48*smoothstep(.77,.98,back+.64*storm.x));
       }
    }
    float inside=smoothstep(1320.,1990.,altitude);
    air=mix(air,base,density*mix(smoothstep(.005,.12,h),1.,inside)*(1.-smoothstep(1990.,3000.,altitude)));
    if(worldInfo.w>1.)air+=lowSun(sun)*day*twilight*pow(dotSun,12.)*(1.-density)*.27;
    air=mix(air,vec3(.39,.51,.66)*(.24+.76*day),storm.y*.28);
 }
 // A rippling polar curtain above Glacier Lake, strongest at twilight.
 float aurora=(1.-smoothstep(590.,1950.,length(front.xy-vec2(5660.,3320.))))*(1.-storm.y);
 if((worldInfo.x>0. && worldInfo.x<=2.) || abs(front.y)>112000.)aurora=max(aurora,(1.-day)*(1.-storm.y));
 if(aurora>0.){
    float az=atan(ray.x,ray.z);
    float arc=.445+.073*sin(5.*az+wind*125.)+.024*sin(14.*az-wind*237.);
    float curtain=smoothstep(arc-.024,arc+.014,h)*exp(-max(h-arc,0.)*12.);
    vec3 polar=mix(vec3(.02,.98,.637),vec3(.49,.24,1.),smoothstep(.0,.18,h-arc));
    air+=polar*curtain*aurora*(.78+.22*sin(82.*az+wind*413.))*(.79-.64*day);
 }
 vec3 haze=vec3(.68,.765,.825)*(.24+.76*day);
 air=mix(air,weatherColor(vec3(.68,.765,.825),eventInfo.x)*(.24+.76*day),storm.z*exp(-h*2.6));
 if(eventInfo.x==11. && h>.01){
    float radius=acos(clamp(dot(ray,-sun),-1.,1.));
    vec3 bands=.5+.5*cos((radius-.734)*117.+vec3(0.,2.1,4.2));
    air+=bands*exp(-abs(radius-.735)*71.)*.37*day;
 }
 if(storm.w>0.)air+=storm.w*discharge(ray,front.z,max(.002,1.4/sky.y));
 color=vec4(spectrum(air),1.);
}
