#version 300 es
precision highp float;
uniform vec4 storm,front,sky,eventInfo;
out vec4 tint;
float rand(uint i){
 i=(i^(i>>16))*2246822519u;
 return float(i^(i>>13))/4294967296.;
}
void main(){
 uint id=uint(gl_VertexID/3)+1u;
 int k=gl_VertexID%3;
 float a=rand(id*15731u),b=rand(id*789221u),size=rand(id*1376312589u);
 float kind=eventInfo.x;
 bool ash=kind==10.,dust=kind==9.,snow=kind==7.||kind==8.;
 float speed=snow?.12:ash?-.08:dust?.04:1.;
 float fall=fract(b+front.z*(1.12+1.85*size)*speed);
 float gust=dust?.8:kind==8.?.46:ash?.14:snow?.06:0.;
 float drift=gust*(front.z*(.7+size)+.075*sin(b*20.+front.z*2.));
 vec2 p=vec2(fract(a+.085*fall+drift),1.-fall)*2.-1.;
 float len=.016+.081*size*size;
 float opacity=storm.y*(k==2?0.:.18+.48*size);
 tint=vec4(.72,.86,1.,opacity);
 if(snow||ash||dust){
    float r=.65+size*size*3.4;
    p+=r*(k==2?vec2(gust*3.,1.):vec2(k==0?-1.:1.,-.7))/sky.xy;
    vec3 c=ash?(size>.87?vec3(1.,.36,.08):vec3(.22,.16,.16)):dust?vec3(1.,.67,.21):vec3(.93,.97,1.);
    tint=vec4(c,storm.y*(.32+.66*size));
 }else p+=k==2?vec2(-len*.19*sky.y/sky.x,len):vec2((k==0?-1.:1.)*(.65+size)/sky.x,0.);
 gl_Position=vec4(p,0.,1.);
}
