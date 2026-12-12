// Shared enamel-like land colors, in display space.
vec3 terrainColor(float h, float slope, float moisture, float latitude, float isles){
 float meadow=smoothstep(90.,315.,h);
 float alpine=smoothstep(340.,680.,h);
 vec3 leaf=mix(vec3(.46,.722,.193),vec3(.118,.562,.226),meadow);
 leaf=mix(leaf,vec3(.056,.381,.241),alpine);
 float dry=smoothstep(.32,.84,.48-moisture*.59-abs(latitude-.17));
 leaf=mix(leaf,vec3(.76,.541,.223),dry*(1.-isles)*.68);
 vec3 rock=mix(vec3(.54,.365,.271),vec3(.35,.296,.34),meadow);
 vec3 base=mix(leaf,rock,smoothstep(.192,.309,slope+.044*alpine));
 float grassline=smoothstep(6.+15.*isles,23.+38.*isles,h);
 vec3 sand=mix(vec3(.526,.393,.205),vec3(.82,.592,.236),smoothstep(.012,.31,h));
 base=mix(sand,base,grassline);
 float snow=smoothstep(1320.,1490.,h-430.*slope+1320.*smoothstep(.35,.48,latitude));
 return mix(base,vec3(.885,.951,1.),snow);
}

// Moonlit valleys stay readable even on the dark side of the cycle.
vec3 nightLand(vec3 base,vec3 n,vec3 sun){
 float light=max(0.,dot(n,-sun));
 return vec3(.019,.041,.097)+base*vec3(.098,.194,.32)*(.38+light)
       +vec3(.054,.114,.175)*light*light;
}
