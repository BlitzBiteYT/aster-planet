#version 300 es
precision highp float;
uniform vec4 storm;
uniform vec4 front;
uniform vec4 sky;
out float opacity;
float rand(uint i){
 i=(i^(i>>16))*2246822519u;
 return float(i^(i>>13))/4294967296.;
}
void main(){
 uint id=uint(gl_VertexID/3)+1u;
 int k=gl_VertexID%3;
 float a=rand(id*15731u),b=rand(id*789221u),size=rand(id*1376312589u);
 float fall=fract(b+front.z*(1.12+1.85*size));
 vec2 p=vec2(fract(a+.085*fall),1.-fall)*2.-1.;
 float len=.016+.081*size*size;
 p+=k==2?vec2(-len*.19*sky.y/sky.x,len):vec2((k==0?-1.:1.)*(.65+size)/sky.x,0.);
 gl_Position=vec4(p,0.,1.);
 opacity=storm.y*(k==2?0.:.18+.48*size);
}
