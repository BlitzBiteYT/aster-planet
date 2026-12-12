#version 300 es
precision highp float;
in vec3 bladeColor;
out vec4 color;
void main(){
 color=vec4(bladeColor,1.);
}
