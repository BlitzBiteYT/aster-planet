#version 300 es
precision highp float;
uniform vec3 screen;
uniform vec4 pose;
uniform sampler2D globe;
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
 float detail=smoothstep(1.5,6.,screen.z);
 vec4 grain=textureLod(globe,fract(uv*vec2(13.,23.)),0.);
 uv+=detail*(grain.ga-vec2(.32,.22))*vec2(.00067,.0012);
 vec4 ground=textureLod(globe,uv,max(0.,log2(326.*px/max(.15,n.z))));
 float clouds=textureLod(globe,uv+vec2(pose.y,0.),0.).a;
 vec3 light=normalize(vec3(-.79,.52,.54));
 float d=dot(n,light);
 float day=smoothstep(-.19,.21,d);
 float ocean=smoothstep(.035,.16,ground.b-ground.r);
 ground.rgb*=1.+detail*(1.-ocean)*(.4*grain.a+.28*grain.g-.15);
 float glitter=pow(max(0.,dot(n,normalize(light+vec3(0.,0.,1.)))),55.);
 vec3 surface=ground.rgb*(1.-.28*ground.a)+ocean*glitter*vec3(.79,.77,.66);
 surface=mix(surface,vec3(.99,1.,1.),.91*clouds);
 vec3 lit=surface*(.055+day*(.26+.92*max(0.,d)));
 float rim=1.-n.z;
 lit+=blue*(.04+.56*rim*rim+.38*pow(rim,7.))*(.09+day);
 lit+=vec3(.62,.21,.07)*exp(-abs(d)*14.)*(.22+rim);
 color=vec4(lit,1.);
}
