uniform highp sampler2D climateMap;
vec3 climateAt(vec2 uv,float wet,float island){
 vec2 m=(uv-.5)*vec2(628318.53,314159.27);
 float latitude=abs(uv.y-.5);
 vec3 climate=vec3(1.-latitude*2.15,clamp(.43-wet*.65,0.,1.),0.);
 if(island>0.)climate=mix(climate,textureLod(climateMap,m/20000.+.5,0.).rgb,island);
 return climate;
}
