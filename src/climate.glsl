#ifndef WORLD_INFO
#define WORLD_INFO
uniform highp vec4 worldInfo,eventInfo;
#endif
uniform highp sampler2D climateMap;
vec3 climateAt(vec2 uv,float wet,float island){
 vec2 m=(uv-.5)*vec2(628318.53,314159.27);
 float latitude=abs(uv.y-.5);
 vec3 climate=vec3(1.-latitude*2.15,clamp(.43-wet*.65,0.,1.),0.);
 // Custom temperature is global. Preserve the original local maps as they blend.
 if(worldInfo.x>0. && eventInfo.w<0.){
   int zone=int(worldInfo.x);
   climate.x=vec4(.04,.30,.64,.94)[min(zone,4)-1]-latitude*.55;
   climate.y=zone==5?.96:zone==6?.64:.22;
   climate.z=zone==6?.94:0.;
 }
 if(island>0.)climate=mix(climate,textureLod(climateMap,m/20000.+.5,0.).rgb,island);
 return climate;
}
