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
void main(){
 int stride=int(view.w)+1;
 vec2 st=vec2(gl_VertexID%stride,gl_VertexID/stride)/view.w;
 float eye=view.z;
 float down=angles.x, forward=angles.y;
 float back=eye*max(0.,view.y*down-forward)*1.7;
 float span=eye*2.+7.;
 float range=max(15000.,eye*(view.y+2.));
 float z=span*(exp(st.y*log(1.+(range+back)/span))-1.)-back;
 float width=(abs(z)*forward+eye*down+min(900.,abs(z)*.7)+3.)*view.x*1.23;
 vec2 offset=mat2(angles.w,-angles.z,angles.z,angles.w)*vec2((st.x*2.-1.)*width,z);
 tex=origin.xy+offset*origin.zw;
 // Reflect over either pole and advance longitude by half a turn.
 vec2 uv=tex;
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.y=clamp(uv.y,.0005,.9995);
 biome=elevation(uv);
 float camera=elevation(origin.xy).z;
 float curvature=dot(offset,offset)/200000.;
 float y=(biome.z-camera-curvature)*morph-eye;
 local=vec3(offset.x,y,offset.y);
 float depth=z*forward-y*down;
 float nearZ=max(.12,eye*.015);
 float farZ=range*3.;
 float ndcZ=((farZ+nearZ)*depth-2.*nearZ*farZ)/(farZ-nearZ);
 gl_Position=vec4((st.x*2.-1.)*width/view.x,(z*down+y*forward)/view.y,ndcZ,depth);
}
