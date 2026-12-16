#version 300 es
precision highp float;
uniform highp sampler2D scene,depthMap,lightMap;
uniform vec4 sizes,extent,solar,lens,film,weather;
out vec4 color;
vec2 coord(vec2 p){return clamp(p,vec2(.5),sizes.xy-.5)/extent.xy;}
vec3 sampleAt(vec2 p){return textureLod(scene,coord(p),0.).rgb;}
float depth(vec2 p){return textureLod(depthMap,coord(p),0.).r;}
vec3 sharpen(vec2 p,vec3 mid){
 vec3 l=sampleAt(p-vec2(1.,0.)),r=sampleAt(p+vec2(1.,0.));
 vec3 t=sampleAt(p-vec2(0.,1.)),b=sampleAt(p+vec2(0.,1.));
 vec3 lo=min(min(l,r),min(t,b)),hi=max(max(l,r),max(t,b));
 const vec3 weights=vec3(.25,.625,.125);
 float gx=abs(dot(l-r,weights)),gy=abs(dot(t-b,weights));
 vec3 along=mix(l+r,t+b,smoothstep(-.05,.05,gx-gy))*.5;
 float edge=smoothstep(.14,.46,dot(hi-lo,weights));
 vec3 crisp=mid+.39*(mid-.25*(l+r+t+b));
 return mix(clamp(crisp,min(mid,lo),max(mid,hi)),mix(mid,along,.25),edge);
}
void main(){
 vec2 uv=gl_FragCoord.xy/sizes.zw;
 float ratio=sizes.z/sizes.w;
 if(film.z>0. && (abs(uv.x-.5)*ratio>.5*film.z || abs(uv.y-.5)*film.z>.5*ratio)){
    color=vec4(.015,.025,.04,1.);return;
 }
 vec2 p=uv*sizes.xy;
 if(weather.x==5. && solar.w>1. && weather.z<180.){
    float heat=exp(-abs(uv.y-.43)*16.)*smoothstep(.1,.6,solar.z);
    p.y+=heat*1.7*sin(uv.x*91.+weather.y*3.+sin(uv.y*250.+weather.y));
 }
 vec3 mid=sampleAt(p);
 if(film.w>.5)mid=sharpen(p,mid);
 if(sizes.x>2.5*sizes.z){
    // Integrate a 3x3 pixel box with four bilinear taps.
    vec2 q=vec2(.666667);
    mid=(sampleAt(p+q)+sampleAt(p-q)+sampleAt(p+vec2(q.x,-q.y))+sampleAt(p+vec2(-q.x,q.y)))*.25;
 }
 if(solar.w<1.){color=vec4(mid,1.);return;}
 float z=depth(p);
 if(film.x>0. && weather.z<7300.){
    // Invert projectLocal's square-root depth encoding.
    float d=film.y/max(.0000001,(1.-z)*(1.-z));
    float blur=clamp(abs(d-film.x)/max(d,film.x),0.,1.);
    if(blur>.075){
       vec3 total=mid;
       for(int i=0;i<12;i++){
          float a=float(i)*2.39996;
          total+=sampleAt(p+vec2(cos(a),sin(a))*sqrt(float(i)+.5)*blur*min(sizes.x,sizes.y)*.0042);
       }
       mid=total/13.;
    }
 }
 // Local contact occlusion only for nearby geometry. Exclude the sky.
 if(solar.w>=3. && z<.93 && weather.z<500.){
    vec2 o=vec2(2.35,0.);
    vec4 dz=z-vec4(depth(p-o),depth(p+o),depth(p-o.yx),depth(p+o.yx));
    vec4 occ=smoothstep(vec4(.002),vec4(.024),dz)*(1.-smoothstep(vec4(.04),vec4(.13),dz));
    mid*=1.-.044*dot(occ,vec4(1.));
 }
 vec4 light=textureLod(lightMap,uv,0.);
 float day=smoothstep(-.12,.34,solar.z);
 float meter=1.+(.125*(1.-smoothstep(.15,.42,light.a))-.11*smoothstep(.67,.94,light.a))*day;
 vec3 c=mid*(lens.x>0.?lens.x:meter);
 c+=light.rgb*lens.z*.255*(1.-.54*mid);
 float dusk=(1.-smoothstep(.01,.38,abs(solar.z)));
 c*=mix(vec3(.96,.99,1.046),vec3(1.07,1.,.956),day)*dusk+(1.-dusk);
 c*=vec3(1.+lens.y*.24,1.+lens.y*.025,1.-lens.y*.26);
 float y=dot(c,vec3(.25,.65,.10));
 if(lens.w==1.)c=(c-.41)*1.12+.41+mix(vec3(-.03,.035,.071),vec3(.07,.014,-.04),y);
 if(lens.w==2.)c=mix(c,vec3(y),.17)+light.rgb*.26+vec3(.094,.057,.089);
 if(lens.w==3.)c=mix(vec3(y),c,1.18)*1.26-.108;
 if(lens.w==4.)c=mix(vec3(y),c,.69)*vec3(.98,.87,.71)+vec3(.082,.067,.078);
 c*=1.-dot(uv-.5,uv-.5)*(lens.w>0.?.32:0.);
 color=vec4(c,1.);
}
