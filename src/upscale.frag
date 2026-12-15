#version 300 es
precision highp float;
uniform highp sampler2D scene;
uniform vec4 sizes; // rendered rectangle, window and backing texture dimensions
out vec4 color;
vec3 sampleAt(vec2 p){
 // Never sample the unused part of the backing store after a scale change.
 return textureLod(scene,clamp(p,vec2(.5),sizes.xy-.5)/sizes.zw,0.).rgb;
}
void main(){
 vec2 p=gl_FragCoord.xy*sizes.xy/sizes.zw;
 vec3 mid=sampleAt(p);
 vec3 l=sampleAt(p-vec2(1.,0.)),r=sampleAt(p+vec2(1.,0.));
 vec3 t=sampleAt(p-vec2(0.,1.)),b=sampleAt(p+vec2(0.,1.));
 vec3 lo=min(min(l,r),min(t,b)),hi=max(max(l,r),max(t,b));
 const vec3 weights=vec3(.25,.625,.125);
 float gx=abs(dot(l-r,weights)),gy=abs(dot(t-b,weights));
 // Smooth along hard edges, sharpening only low and mid contrast detail.
 vec3 along=mix(l+r,t+b,smoothstep(-.05,.05,gx-gy))*.5;
 float edge=smoothstep(.14,.46,dot(hi-lo,weights));
 vec3 crisp=mid+.39*(mid-.25*(l+r+t+b));
 color=vec4(mix(clamp(crisp,min(mid,lo),max(mid,hi)),mix(mid,along,.25),edge),1.);
}
