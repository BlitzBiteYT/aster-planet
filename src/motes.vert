// A 32 m repeating cell in world space. Fade at its edges before recycling.
uniform vec4 front,worldInfo,eventInfo,storm;
out vec4 tint;
float random1(float x){return fract(52.982*fract(x*.06711056));}
void main(){
 float id=float(gl_VertexID/3)+worldInfo.z;
 int corner=gl_VertexID%3;
 float a=random1(id*13.),b=random1(id*31.),c=random1(id*17.);
 float t=front.z;
 float day=smoothstep(-.15,.2,sun.y);
 bool fire=worldInfo.x==6.;
 bool cold=worldInfo.x==1. || worldInfo.x==2. || eyeGround>700.;
 bool dry=worldInfo.x==5.;
 bool leaf=a>.79 && !cold && !fire && !dry && day>.5;
 vec3 center=vec3(front.x,cameraSurface()+view.z,front.y);
 vec3 p=vec3(32.*b,32.*c,32.*a);
 p+=vec3(t*(dry||cold?3.2:1.15)+.54*sin(t+a*61.),.37*cos(t*1.3+b*42.),t*.39);
 p.y+=t*(leaf?-.85:fire?1.3:cold?-.65:.07);
 p=mod(p-center+16.,32.)-16.;
 if(dry && a>.54){
   // Helical dust column on a drifting axis.
   float theta=3.5*t+42.*c;
   p.xz=mod(vec2(16.*sin(.13*t),8.)-front.xy+16.,32.)-16.+vec2(cos(theta),sin(theta))*(.7+.072*p.y);
 }
 float r=leaf?.095:.022+.026*c;
 float fade=(1.-smoothstep(8.,15.9,length(p)))*smoothstep(.4,2.,length(p));
 vec2 offsets=corner==0?vec2(-1.,-.66):corner==1?vec2(.95,-.3):vec2(.3,1.);
 p.xz+=vec2(angles.w,-angles.z)*offsets.x*r*(leaf?cos(t*4.+b):1.);
 p.y+=offsets.y*r;
 gl_Position=projectLocal(p);
 vec3 hue=mix(vec3(.55,1.,.53),vec3(1.,.91,.58),day);
 if(leaf)hue=vec3(.94,.54,.15);
 if(cold)hue=vec3(.89,.96,1.);
 if(fire)hue=vec3(1.,.36,.06);
 if(dry)hue=vec3(.91,.65,.31);
 tint=vec4(hue,fade*(.63+.31*sin(t*3.+a*50.))*(leaf||fire?1.:.86-.35*day));
}
