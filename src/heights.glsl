#version 300 es
precision highp float;
uniform highp sampler2D terrain;
uniform highp sampler2D ridges;
uniform vec4 view; // tangent half widths, eye clearance, grid size
uniform vec4 origin; // UV and metres to UV
uniform vec4 angles; // sin/cos of tilt and heading
uniform float morph;
out vec3 local;
out vec2 tex;
out vec3 biome;

// Explicit interpolation keeps metre-scale displacements smooth on UNORM textures.
vec2 sampleMap(highp sampler2D map,vec2 uv,ivec2 size){
 // At altitude hardware filtering is accurate enough and avoids four fetches.
 if(view.z>300.) return textureLod(map,uv,0.).rg;
 vec2 p=fract(uv)*vec2(size)-.5;
 ivec2 a=ivec2(floor(p)), m=size-1;
 vec2 t=fract(p);
 return mix(mix(texelFetch(map,a&m,0).rg,texelFetch(map,(a+ivec2(1,0))&m,0).rg,t.x),
            mix(texelFetch(map,(a+ivec2(0,1))&m,0).rg,texelFetch(map,(a+1)&m,0).rg,t.x),t.y);
}
vec3 elevation(vec2 uv){
 vec2 b=sampleMap(terrain,uv,ivec2(2048,1024));
 float h=(b.x*255.-128.)/110.;
 vec2 tile=uv*vec2(13.,6.5);
 vec2 a=sampleMap(ridges,tile,ivec2(512));
 vec2 f=sampleMap(ridges,mat2(4.,3.,-3.,4.)*tile,ivec2(512));
 float mountain=smoothstep(.03,.46,h);
 h+=((a.x-.41)+.18*(f.x-.41))*mix(.085,.21,mountain)+.018*(a.y-.5)+.009*(f.y-.5);
 float peaks=sampleMap(ridges,tile*2.0,ivec2(512)).r;
 float crest=sampleMap(ridges,tile*.5+vec2(.522,.306),ivec2(512)).r;
 h+=(.55*(peaks-.41)+1.65*pow(max(crest-.32,0.),1.6))*mountain;
 float small=textureLod(ridges,tile*29.,0.).r-.41;
 float micro=textureLod(ridges,tile*137.,0.).r-.41;
 h+=(small*.024+micro*.002)*(.25+.75*mountain);
 return vec3(h,(b.y*255.-128.)/80.,max(h,0.)*(155.+665.*mountain));
}
