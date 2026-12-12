float iceCover(vec3 climate){return 1.-smoothstep(.12,.21,climate.x);}
float lavaBasin(vec2 m,vec3 climate){
 return climate.z*(1.-smoothstep(680.,820.,length(m-vec2(4920.,-1050.))));
}
vec3 waterBiome(vec3 water,vec2 m,vec3 climate,float day,float vein){
 vec3 ice=mix(vec3(.34,.7,.83),vec3(.75,.94,1.),smoothstep(.38,.68,vein));
 vec3 lava=mix(vec3(.21,.064,.089),vec3(.99,.17,.022),smoothstep(.29,.42,vein));
 lava=mix(lava,vec3(1.,.84,.12),smoothstep(.41,.56,vein));
 return mix(mix(water,ice*(.28+.72*day),iceCover(climate)),lava,lavaBasin(m,climate));
}
// Shared enamel-like land colors, in display space.
vec3 terrainColor(float h, float slope, vec3 climate){
 float meadow=smoothstep(90.,315.,h);
 float alpine=smoothstep(340.,680.,h);
 vec3 leaf=mix(vec3(.46,.722,.193),vec3(.118,.562,.226),meadow);
 leaf=mix(leaf,vec3(.056,.381,.241),alpine);
 float heat=climate.x-h*.00029;
 float pine=1.-smoothstep(.35,.58,heat);
 float gold=smoothstep(.43,.59,climate.y)*smoothstep(.29,.57,heat);
 float desert=smoothstep(.73,.87,climate.y)*smoothstep(.29,.56,heat);
 leaf=mix(leaf,vec3(.105,.39,.265),pine*.85);
 leaf=mix(leaf,vec3(.91,.64,.16),gold);
 vec3 rock=mix(vec3(.54,.365,.271),vec3(.35,.296,.34),meadow);
 vec3 base=mix(leaf,rock,smoothstep(.192,.309,slope+.044*alpine));
 float strata=smoothstep(.44,.52,fract(h/48.));
 vec3 red=mix(vec3(.72,.235,.115),vec3(.95,.425,.16),strata);
 base=mix(base,mix(vec3(.94,.56,.25),red,smoothstep(.018,.17,slope)),desert);
 base=mix(base,mix(vec3(.195,.157,.219),vec3(.35,.22,.224),slope),climate.z);
 float grassline=smoothstep(1.3,8.5,h);
 vec3 sand=mix(vec3(.526,.393,.205),vec3(.82,.592,.236),smoothstep(.012,.31,h));
 base=mix(sand,base,max(grassline,climate.z));
 float snow=max(smoothstep(1320.,1490.,h-430.*slope),1.-smoothstep(.09,.23,heat+.17*slope));
 return mix(base,mix(vec3(.775,.857,.955),vec3(.235,.287,.394),smoothstep(.22,.45,slope)),snow);
}

// Moonlit valleys stay readable even on the dark side of the cycle.
vec3 nightLand(vec3 base,vec3 n,vec3 sun){
 float light=max(0.,dot(n,-sun));
 return vec3(.019,.041,.097)+base*vec3(.098,.194,.32)*(.38+light)
       +vec3(.054,.114,.175)*light*light;
}
