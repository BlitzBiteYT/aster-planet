uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;
uniform vec4 sky;
uniform vec4 angles;
uniform vec3 sun;
uniform float wind;
uniform float submerged;
uniform highp sampler2D ridges;
out vec4 color;
float hash(vec2 p){
 vec3 q=fract(p.xyx*vec3(.11369,.13787,.09987));
 q+=dot(q,q.yzx+19.19);
 return fract((q.x+q.y)*q.z);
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
 float disc=1.-smoothstep(.99935,.99952,dotSun);
 float corona=.20*pow(dotSun,95.)+.54*pow(dotSun,668.);
 air+=vec3(1.,.81,.41)*corona*smoothstep(-.14,.04,sun.y);
 float luna=max(0.,dot(ray,-sun));
 air+=vec3(.35,.65,1.)*(.29*pow(luna,90.)+.50*pow(luna,510.))*(1.-day);
 air=mix(air,vec3(.81,.93,1.),smoothstep(.9992,.99938,luna)*(1.-day));
 air=mix(air,vec3(1.,.998,.9),1.-disc);
 if(storm.x>0.){
    // Perspective projection onto a moving cloud deck with a softer upper layer.
    vec2 uv=(front.xy+ray.xz*(1980./(h+.102)))/vec2(12566.37,12566.37)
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
    air=mix(air,base,density*smoothstep(.005,.12,h));
    air=mix(air,vec3(.39,.51,.66)*(.24+.76*day),storm.y*.28);
 }
 // A rippling polar curtain above Glacier Lake, strongest at twilight.
 float aurora=(1.-smoothstep(590.,1950.,length(front.xy-vec2(5660.,3320.))))*(1.-storm.y);
 if(aurora>0.){
    float az=atan(ray.x,ray.z);
    float arc=.445+.073*sin(5.*az+wind*125.)+.024*sin(14.*az-wind*237.);
    float curtain=smoothstep(arc-.024,arc+.014,h)*exp(-max(h-arc,0.)*12.);
    vec3 polar=mix(vec3(.02,.98,.637),vec3(.49,.24,1.),smoothstep(.0,.18,h-arc));
    air+=polar*curtain*aurora*(.78+.22*sin(82.*az+wind*413.))*(.79-.64*day);
 }
 vec3 haze=vec3(.68,.765,.825)*(.24+.76*day);
 air=mix(air,haze,storm.z*exp(-h*2.6));
 if(storm.w>0.){
    float cycle=floor(front.z/9.);
    float az=atan(ray.x,ray.z);
    float target=.54+1.4*sin(cycle*17.);
    float dx=atan(sin(az-target),cos(az-target));
    float bend=.045*sin(h*36.)+.013*sin(h*117.)+.006*sin(h*271.);
    float bolt=abs(dx-bend);
    float fork=abs(dx-bend*.66-(.32-h)*.56);
    float width=max(.002,1.4/sky.y);
    float core=1.-smoothstep(width*.36,width,bolt);
    core+=.77*(1.-smoothstep(.0,width,fork))*smoothstep(.14,.22,h)*(1.-smoothstep(.31,.33,h));
    air+=storm.w*vec3(.57,.72,1.)*(.095+.33*exp(-abs(dx)*6.)+
        (1.7*core+.43*exp(-bolt*85.))*(1.-smoothstep(.46,.58,h)));
 }
 color=vec4(spectrum(air),1.);
}
