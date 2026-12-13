// One shared cross-section per ten metres, from the lagoon to the spring.
// Interpolate explicitly. ES 3 does not promise float texture filtering.
uniform highp sampler2D riverMap;
vec4 sectionAt(vec2 m){
 if(m.x<0. || m.x>1760. || m.y<1280. || m.y>2820.)return vec4(0.);
 float row=clamp((m.y-1200.)*.1,0.,150.);
 int j=int(row);
 vec4 a=texelFetch(riverMap,ivec2(0,j),0);
 vec4 b=texelFetch(riverMap,ivec2(0,min(j+1,150)),0);
 return mix(a,b,fract(row));
}
float bankAt(vec2 m,vec4 section){
 if(section.z==0.)return 1000000.;
 return length(vec2(m.x-section.x,max(0.,m.y-2700.)))-section.z;
}
float riverCoverage(float bank,float footprint){
 // Preserve a sub-pixel channel through the 6x–8x map transition.
 float edge=clamp(footprint*.58,.12,98.);
 return 1.-smoothstep(-edge,edge,bank-.27*edge);
}
