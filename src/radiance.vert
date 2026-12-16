#version 300 es
precision highp float;
uniform highp sampler2D scene;
uniform vec4 sizes,extent;
flat out float meter;
void main(){
 vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);
 gl_Position=vec4(p*2.-1.,1.,1.);
 // The eight exposure samples are identical across the full-screen triangle.
 // Stay inside the active viewport when the dynamic resolution changes.
 float light=0.;
 for(int i=0;i<8;i++){
    float angle=float(i)*2.39996;
    vec2 dir=vec2(cos(angle),sin(angle));
    vec2 tap=clamp((.5+.36*dir)*sizes.xy,vec2(.5),sizes.xy-.5);
    light+=dot(textureLod(scene,tap/extent.xy,0.).rgb,vec3(.23,.68,.09));
 }
 meter=light*.125;
}
