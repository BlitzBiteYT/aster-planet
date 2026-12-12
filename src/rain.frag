#version 300 es
precision mediump float;
in highp float opacity;
out vec4 color;
void main(){color=vec4(.72,.86,1.,opacity);}
