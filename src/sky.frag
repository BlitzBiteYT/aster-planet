#version 300 es
precision highp float;
uniform vec4 sky;
uniform vec4 angles;
uniform highp sampler2D globe;
out vec4 color;
void main(){
 vec2 p=(gl_FragCoord.xy/sky.xy*2.-1.)*sky.zw;
 float z=angles.y+p.y*angles.x;
 vec3 ray=normalize(vec3(p.x*angles.w+z*angles.z,p.y*angles.y-angles.x,z*angles.w-p.x*angles.z));
 float alt=max(ray.y,0.);
 vec3 atmosphere=mix(vec3(.78,.866,.94),vec3(.085,.35,.68),1.-exp(-alt*3.6));
 vec2 uv=ray.xz/max(.09,alt)*.033;
 float vapor=texture(globe,uv+vec2(.3,.5)).a;
 atmosphere=mix(atmosphere,vec3(.98,.97,.96),vapor*smoothstep(.02,.23,alt)*.68);
 float sun=max(0.,dot(ray,normalize(vec3(-.79,.54,.52))));
 color=vec4(atmosphere+vec3(1.,.85,.52)*(.37*pow(sun,17.)+pow(sun,850.)),1.);
}
