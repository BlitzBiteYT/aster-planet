#version 300 es
precision highp float;
in vec4 tint;
in vec4 water;
uniform float wind;
out vec4 color;
void main(){
 color=tint;
 if(water.w==5.){
    // Gravity stretches the streaks at the bottom of the fall.
    float streak=fract(water.y*5.-wind*920.+water.x*.36+water.z*.52);
    float fleck=smoothstep(.78,1.,streak)*smoothstep(.04,.46,water.z);
    color.rgb+=vec3(.24,.18,.115)*fleck*tint.g;
 }else if(water.w==6.){
    float ripple=fract(water.y*3.1-wind*357.+water.z*.16);
    color.a*=.43+.57*smoothstep(.52,.92,ripple);
 }
}
