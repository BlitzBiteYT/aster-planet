uniform float wind;
out vec3 bladeColor;
float hashCell(uvec2 id){
 uint h=id.x*1597334677u+id.y*3812015801u;
 h=(h^(h>>16))*2246822519u;
 return float(h^(h>>13))*(1./4294967296.);
}
void main(){
 int blade=gl_VertexID/3;
 int cell=blade/int(view.w);
 int point=gl_VertexID%3;
 vec2 center=(origin.xy-.5)*vec2(628318.53,314159.27)/.53;
 vec2 cellXY=vec2(cell%32,cell/32)-16.;
 uvec2 id=uvec2(ivec2(floor(center)+cellXY));
 float a=hashCell(id), b=hashCell(id+73u);
 vec2 pos=(cellXY+vec2(a,b)-fract(center))*.53;
 float distanceXZ=length(pos);
 vec2 right=vec2(angles.w,-angles.z);
 float z=dot(pos,angles.zw);
 gl_Position=vec4(2.,2.,2.,1.);
 if(z<.2||distanceXZ>8.2||abs(dot(pos,right))>view.x*z+1.||a<.18)return;
 vec2 uv=origin.xy+pos*origin.zw;
 vec3 ground=elevation(uv);
 if(ground.x<14.||ground.x>560.||abs(uv.y-.5)>.29)return;
 float size=(1.-smoothstep(6.,8.2,distanceXZ))*(1.-smoothstep(5.,10.,view.z));
 float rnd=hashCell(id+uint(blade%int(view.w))*113u+133u);
 float spread=rnd*2.-1.;
 float tip=point==2?1.:0.;
 float lean=spread*.195+.04*sin(wind*900.+b*6.);
 float x=dot(pos,right)+spread*.09+size*(tip*lean+(point==0?-.024:.024)*(1.-tip));
 float lengthY=(.21+.34*b)*(.4+.62*hashCell(id+uint(blade%int(view.w))*91u+73u))*(1.-.47*abs(spread));
 float y=ground.z-elevation(origin.xy).z-view.z+mix(-.11,lengthY*size,tip);
 float depth=z*angles.y-y*angles.x;
 float nearZ=max(.24,view.z*.022);
 gl_Position=vec4(x/view.x,(z*angles.x+y*angles.y)/view.y,depth*(1.-2.*sqrt(nearZ/max(.01,depth))),depth);
 vec3 straw=mix(vec3(.27,.38,.094),vec3(.64,.59,.28),b*b);
 bladeColor=(.06+.94*smoothstep(-.12,.46,sun.y))*straw*(.55+.58*rnd)*mix(.26,1.22,tip);
}
