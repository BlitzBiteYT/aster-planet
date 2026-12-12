#version 300 es
precision highp float;
uniform vec4 sky;
uniform vec4 angles;
uniform highp sampler2D globe;
uniform highp sampler2D ridges;
uniform float wind;
out vec4 color;
void main(){
 vec2 p=(gl_FragCoord.xy/sky.xy*2.-1.)*sky.zw;
 float z=angles.y+p.y*angles.x;
 vec3 ray=normalize(vec3(p.x*angles.w+z*angles.z,p.y*angles.y-angles.x,z*angles.w-p.x*angles.z));
 vec3 light=normalize(vec3(-.875,.472,.108));
 float mu=max(dot(ray,light),0.);
 float alt=max(0.,ray.y);
 vec3 horizon=vec3(.91,.867,.792);
 vec3 blue=mix(vec3(.35,.62,.82),vec3(.035,.19,.42),smoothstep(.04,.88,alt));
 vec3 air=mix(horizon,blue,1.-exp(-alt*7.));
 air+=vec3(.46,.29,.12)*pow(mu,8.);
 // Curved cloud deck, with warm sunward edges and cool shadowed bases.
 vec2 uv=ray.xz/(alt+.19)*.085+vec2(.23+wind,.36);
 vec2 f=texture(ridges,uv).rg;
 vec2 g=texture(ridges,uv*3.7+vec2(wind,0.)).rg;
 float wisps=texture(globe,uv*.87+.27).a;
 float density=.59*f.g+.24*g.g+.17*f.r+.095*wisps;
 float cover=smoothstep(.478,.623,density)*smoothstep(.008,.14,alt);
 float side=texture(ridges,uv+light.xz*.008).g;
 float edge=clamp(.36+(f.g-side)*2.8+.36*g.r,0.,1.);
 vec3 vapor=mix(vec3(.51,.59,.71),vec3(1.,.96,.87),edge);
 vapor=mix(vapor,horizon,.53*exp(-alt*5.));
 air=mix(air,vec3(.96,.93,.87),wisps*.3);
 air=mix(air,vapor,cover*.93);
 float glow=pow(mu,60.)*.48+pow(mu,750.)*.67+smoothstep(.99977,.99994,mu);
 color=vec4(air+vec3(1.,.82,.51)*glow*(1.-.78*cover),1.);
}
