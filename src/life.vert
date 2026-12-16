uniform vec4 storm,front;
layout(location=0) in vec3 point;
layout(location=1) in vec4 face;
out vec4 tint;
void main(){
 vec3 p=point;
 p.xz=(p.xz-front.xy)*vec2(1./(628318.53*origin.z),1.);
 p.y-=cameraSurface()+view.z+dot(p.xz,p.xz)/200000.;
 gl_Position=projectLocal(p);
 vec3 n=face.xyz*inversesqrt(max(1.e-16,dot(face.xyz,face.xyz)));
 float day=smoothstep(-.19,.20,sun.y);
 int k=int(face.w);
 const vec3 paint[23]=vec3[23](
   vec3(.23,.28,.37), vec3(.38,.64,.17), vec3(.72,.355,.127), vec3(.956,.69,.294),
   vec3(.068,.34,.45),vec3(.29,.91,.855),vec3(.58,.18,.085),vec3(.63,.882,1.),
   vec3(.14,.096,.211),vec3(1.,.43,.052),vec3(1.,.821,.24),vec3(.976,.906,.71),
   vec3(.224,.105,.055),vec3(.79,.317,.058),vec3(.118,.79,.722),vec3(.918,.975,1.),
   vec3(.46,.48,.54),vec3(.065,.233,.33),vec3(.21,.55,.23),vec3(.066,.077,.12),
   vec3(.76,.43,.94),vec3(.355,.201,.524),vec3(1.,.155,.14));
 vec3 base=paint[k];
 float light=max(0.,dot(n,sun));
 vec3 lit=base*(vec3(.43,.49,.61)+directLight(sun)*.87*light)+vec3(.057,.053,.064);
 vec3 color=mix(nightLand(base,n,sun),lit,day);
 if(k==0 || k==6 || k==8)color+=vec3(.18,.15,.14)*(.19+.81*day)*max(0.,-.57*n.z-.86*n.x);
 if(k==5 || k==9 || k==10 || k==22)color=base*(.93+.34*abs(n.y));
 float d=length(p);
 color=aerial(color,normalize(p),d,view.z,point.y,sun);
 vec3 haze=vec3(.68,.765,.825)*(.24+.76*day);
 color=mix(color,haze,1.-exp(-d*storm.z*.0028));
 tint=vec4(color*(1.-storm.y*.42)+vec3(.17,.205,.29)*storm.w,1.);
 tint.rgb=spectrum(tint.rgb);
}
