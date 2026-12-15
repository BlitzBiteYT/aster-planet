uniform highp sampler2D terrain;
uniform highp sampler2D ridges;
uniform highp sampler2D isles;
uniform vec4 view;
uniform vec4 origin;
uniform vec4 angles;
uniform float morph;
uniform vec3 sun;
out vec3 local;
out vec2 tex;
out vec3 biome;

vec2 metres(vec2 uv){return (uv-.5)*vec2(628318.53,314159.27);}
// Inverse tangent projection near the poles. Use atan with the horizontal
// radius instead of asin to retain precision for the last metres.
vec2 groundUV(vec2 offset){
 if(abs(origin.y-.5)<.31830989)return origin.xy+offset*origin.zw;
 float lat=(origin.y-.5)*3.141592654;
 vec2 sc=vec2(sin(lat),cos(lat));
 float a=sc.y*100000.-sc.x*offset.y;
 float b=sc.x*100000.+sc.y*offset.y;
 return vec2(fract(origin.x+atan(offset.x,a)*.159154943),clamp(.5+atan(b,length(vec2(offset.x,a)))*.318309886,.0005,.9995));
}
float islandWeight(vec2 m){
 float d=length(m);
 if(d<6900.)return 1.;
 if(d>9930.)return 0.;
 float coast=textureLod(ridges,m/17300.,0.).r;
 return 1.-smoothstep(6850.+coast*1610.,9860.,d+coast*480.);
}
float decode(vec2 v){return dot(v,vec2(65280.,255.))/24.-256.;}
// Decode each texel before interpolation. This avoids banding at byte boundaries.
float islandHeight(vec2 m){
 vec2 uv=m/20000.+.5;
 int width=textureSize(isles,0).x;
 vec2 p=uv*float(width)-.5;
 ivec2 i=clamp(ivec2(floor(p)),ivec2(0),ivec2(width-2));
 vec2 t=fract(p);
 float a=decode(texelFetch(isles,i,0).rg);
 float b=decode(texelFetch(isles,i+ivec2(1,0),0).rg);
 float c=decode(texelFetch(isles,i+ivec2(0,1),0).rg);
 float d=decode(texelFetch(isles,i+1,0).rg);
 return mix(mix(a,b,t.x),mix(c,d,t.x),t.y);
}
// Filter in high precision before scaling elevation to metres. Fixed-point
// texture filtering alone can turn one 8-bit interval into a visible terrace.
vec4 fieldAt(highp sampler2D src, vec2 uv, ivec2 size, out vec2 slope){
 vec2 p=uv*vec2(size)-.5;
 ivec2 i=ivec2(floor(p));
 ivec2 mask=size-1;
 vec2 t=fract(p);
 vec4 a=texelFetch(src,i&mask,0);
 vec4 b=texelFetch(src,(i+ivec2(1,0))&mask,0);
 vec4 c=texelFetch(src,(i+ivec2(0,1))&mask,0);
 vec4 d=texelFetch(src,(i+1)&mask,0);
 slope=vec2(mix(a.r-b.r,c.r-d.r,t.y),mix(a.r-c.r,b.r-d.r,t.x));
 return mix(mix(a,b,t.x),mix(c,d,t.x),t.y);
}
vec3 elevationAndSlope(vec2 uv, out vec3 terrainSlope){
 vec2 m=metres(uv);
 float weight=islandWeight(m);
 float height=0.;
 float wet=.32;
 terrainSlope=vec3(0.,0.,weight);
 if(weight<1.){
   vec2 base,unused;
   vec2 field=fieldAt(terrain,uv,textureSize(terrain,0),base).rg;
   float h=(field.r*255.-128.)/110.;
   vec2 t=uv*vec2(13.,6.5);
   vec4 summit=fieldAt(ridges,uv*vec2(7.,3.5)+vec2(.522,.306),ivec2(512),unused);
   float peaks=summit.r;
   vec4 hills=fieldAt(ridges,t,ivec2(512),unused);
   float fold=hills.r-.4;
   vec4 outcrop=fieldAt(ridges,t*2.,ivec2(512),unused);
   float spine=outcrop.r-.4;
   h+=fold*.117+spine*.039;
   float land=smoothstep(.0,.26,h);
   height=h*230.+land*(h*h*890.+pow(peaks,3.)*1130.+fold*195.+spine*70.);
   float dh=230.+land*1780.*h;
   vec2 normal=base*(dh*.00756);
   normal-=(hills.ba-.502)*(dh*.117+195.*land)/311.;
   normal-=(outcrop.ba-.502)*(dh*.039+70.*land)/156.;
   normal-=(summit.ba-.502)*peaks*peaks*land*5.86;
   terrainSlope.xy=normal;
   wet=(field.g*255.-128.)/80.;
 }
 if(weight>0.) height=mix(height,islandHeight(m),weight);
 float surface=max(height,0.);
 vec4 channel=sectionAt(m);
 if(channel.z>0.){
    float bank=bankAt(m,channel);
    float fade=smoothstep(1360.,1480.,m.y)*(1.-smoothstep(6.,25.,bank));
    height=mix(height,channel.y+clamp(bank*.28,-4.,12.),fade);
    surface=max(height,0.);
    if(bank<=0.)surface=max(surface,channel.y);
 }
 // The offline free camera renders the submerged bed instead of the surface.
 return vec3(height,wet,view.z<0.?height:surface);
}
vec3 elevation(vec2 uv){
 vec3 unused;
 return elevationAndSlope(uv,unused);
}

// In the landing atlas the CPU knows the same surface height already.
// Keep the full shader path for water channels, mixed grids and dive probes.
uniform float eyeGround;
float cameraSurface(){
 if(eyeGround>=0.)return eyeGround;
 return elevation(origin.xy).z;
}

// Same perspective and square-root depth as the ground below 7300 m.
vec4 projectLocal(vec3 p){
 float z=dot(p.xz,angles.zw);
 float x=dot(p.xz,vec2(angles.w,-angles.z));
 float depth=z*angles.y-p.y*angles.x;
 float nearZ=max(.24,view.z*.022);
 return vec4(x/view.x,(z*angles.x+p.y*angles.y)/view.y,depth-2.*sqrt(nearZ*max(nearZ,depth)),depth);
}
