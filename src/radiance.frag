#version 300 es
precision highp float;
uniform highp sampler2D scene,depthMap;
uniform vec4 sizes,solar,extent;
out vec4 color;
vec2 coord(vec2 p){return clamp(p,vec2(.5),sizes.xy-.5)/extent.xy;}
vec3 readScene(vec2 p){return textureLod(scene,coord(p),0.).rgb;}
float luminance(vec3 rgb){return dot(rgb,vec3(.23,.68,.09));}
void main(){
 vec2 uv=gl_FragCoord.xy/extent.zw;
 vec2 p=uv*sizes.xy;
 // Extract bright spots and average scene light for the exposure meter.
 vec3 glow=vec3(0.);
 float light=0.;
 for(int i=0;i<8;i++){
    float angle=float(i)*2.39996;
    vec2 dir=vec2(cos(angle),sin(angle));
    vec3 c=readScene(p+dir*sqrt(float(i))*2.2);
    glow+=c*smoothstep(.79,.99,luminance(c));
    light+=luminance(readScene((.5+.36*dir)*sizes.xy));
 }
 glow*=.125;
 vec2 sun=solar.xy;
 if(solar.w>1. && solar.z>-.08 && all(lessThan(abs(sun-.5),vec2(.62)))){
   vec2 ray=sun-uv;
   float spread=length(ray*vec2(sizes.x/sizes.y,1.));
   float scatter=0.;
   // Integrate only sky samples. Terrain and vegetation block the light.
   int steps=solar.w>3.?20:solar.w>2.?13:6;
   for(int j=0;j<20;j++){
       if(j>=steps)break;
       float t=(float(j)+.5)/float(steps);
       vec2 q=coord((uv+t*ray)*sizes.xy);
       float open=step(.99995,textureLod(depthMap,q,0.).r);
       scatter+=open*smoothstep(.44,.96,luminance(textureLod(scene,q,0.).rgb))*(1.-t);
   }
   vec3 amber=mix(vec3(1.,.49,.23),vec3(1.,.89,.61),smoothstep(.0,.42,solar.z));
   float gate=smoothstep(-.08,.055,solar.z);
   glow+=amber*scatter/float(steps)*1.6*gate*exp(-spread*2.15);
   if(solar.w>=3.){
      float visible=step(.99995,textureLod(depthMap,coord(sun*sizes.xy),0.).r);
      float disc=smoothstep(.80,.97,luminance(readScene(sun*sizes.xy)));
      vec2 d=(uv-.5)+(sun-.5)*.69;
      float spot=length(d*vec2(sizes.x/sizes.y,1.));
      glow+=vec3(.16,.36,.24)*exp(-abs(spot-.059)*130.)*visible*disc*gate;
   }
 }
 color=vec4(glow,light*.125);
}
