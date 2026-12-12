#version 300 es
precision highp float;
uniform vec4 sky;
uniform vec4 angles;
uniform vec3 sun;
uniform float wind;
uniform highp sampler2D ridges;
out vec4 color;
float hash(vec2 p){
 vec3 q=fract(p.xyx*vec3(.11369,.13787,.09987));
 q+=dot(q,q.yzx+19.19);
 return fract((q.x+q.y)*q.z);
}
void main(){
 vec2 p=(gl_FragCoord.xy/sky.xy*2.-1.)*sky.zw;
 float z=angles.y+p.y*angles.x;
 vec3 ray=normalize(vec3(p.x*angles.w+z*angles.z,p.y*angles.y-angles.x,z*angles.w-p.x*angles.z));
 float day=smoothstep(-.20,.18,sun.y);
 float twilight=exp(-abs(sun.y+.035)*6.);
 float h=max(0.,ray.y);
 float dotSun=clamp(dot(ray,sun),0.,1.);
 vec3 horizon=mix(vec3(.091,.177,.326),vec3(.48,.73,.85),day);
 horizon=mix(horizon,vec3(.98,.68,.32),twilight*(.28+.43*dotSun));
 vec3 zenith=mix(vec3(.009,.023,.094),vec3(.075,.33,.59),day);
 zenith=mix(zenith,vec3(.009,.145,.172),twilight*.68);
 vec3 air=mix(zenith,horizon,exp(-h*4.1));
 air+=vec3(.16,.147,.071)*pow(dotSun,8.)*day;
 // Sparse, stable star positions on the celestial sphere.
 vec2 grid=vec2(atan(ray.x,ray.z),asin(ray.y))*76.;
 vec2 cell=floor(grid);
 float s=hash(cell);
 vec2 jitter=vec2(hash(cell+8.),hash(cell-4.))*.6+.2;
 float star=1.-smoothstep(.027,.204,length(fract(grid)-jitter));
 air+=mix(vec3(.68,.86,1.),vec3(1.,.79,.63),hash(cell-19.))*star*smoothstep(.941,1.,s)*(.105+1.18*(1.-day))*smoothstep(.0,.15,h);
 // Sparse high-altitude brush strokes.
 vec2 cloudUV=ray.xz/(h+.17)*vec2(.042,.09)+vec2(wind,.23);
 float cirrus=texture(ridges,cloudUV).g;
 air=mix(air,vec3(1.,.95,.79),smoothstep(.70,.88,cirrus)*.105*day*smoothstep(.03,.23,h));
 float disc=1.-smoothstep(.99935,.99952,dotSun);
 float corona=.20*pow(dotSun,95.)+.54*pow(dotSun,668.);
 air+=vec3(1.,.81,.41)*corona*smoothstep(-.14,.04,sun.y);
 float luna=max(0.,dot(ray,-sun));
 air+=vec3(.35,.65,1.)*(.29*pow(luna,90.)+.50*pow(luna,510.))*(1.-day);
 air=mix(air,vec3(.81,.93,1.),smoothstep(.9992,.99938,luna)*(1.-day));
 color=vec4(mix(air,vec3(1.,.998,.9),1.-disc),1.);
}
