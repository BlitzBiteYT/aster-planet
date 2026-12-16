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
 const vec3 paint[47]=vec3[47](
   vec3(.23,.28,.37), vec3(.38,.64,.17), vec3(.72,.355,.127), vec3(.956,.69,.294),
   vec3(.068,.34,.45),vec3(.29,.91,.855),vec3(.58,.18,.085),vec3(.63,.882,1.),
   vec3(.14,.096,.211),vec3(1.,.43,.052),vec3(1.,.821,.24),vec3(.976,.906,.71),
   vec3(.224,.105,.055),vec3(.79,.317,.058),vec3(.118,.79,.722),vec3(.918,.975,1.),
   vec3(.46,.48,.54),vec3(.065,.233,.33),vec3(.21,.55,.23),vec3(.066,.077,.12),
   vec3(.76,.43,.94),vec3(.355,.201,.524),vec3(1.,.155,.14),
   vec3(1.,.936,.781),vec3(.735,.596,.424),vec3(.102,.083,.096),vec3(.209,.191,.201),
   vec3(.323,.178,.113),vec3(.55,.301,.158),vec3(.972,.614,.118),vec3(.057,.333,.347),
   vec3(.035,.648,.438),vec3(.21,.853,.81),vec3(.031,.129,.209),vec3(.33,.687,.895),
   vec3(.861,.403,.062),vec3(1.,.628,.048),vec3(.386,.561,.216),vec3(.211,.348,.12),
   vec3(.561,.305,.639),vec3(.3,.149,.342),vec3(.974,.753,.445),vec3(.774,.493,.25),
   vec3(.588,.828,.149),vec3(.32,.239,.224),vec3(1.,.861,.451),vec3(.71,1.,.99));
 vec3 base=paint[k];
 float light=max(0.,dot(n,sun));
 vec3 lit=base*(vec3(.43,.49,.61)+directLight(sun)*.87*light)+vec3(.057,.053,.064);
 vec3 color=mix(nightLand(base,n,sun),lit,day);
 if(k==0 || k==6 || k==8)color+=vec3(.18,.15,.14)*(.19+.81*day)*max(0.,-.57*n.z-.86*n.x);
 if(k==5 || k==9 || k==10 || k==22)color=base*(.93+.34*abs(n.y));
 if(k>=23){
    // A warm key and soft sky fill keep curved facets legible against sand.
    vec3 eye=-normalize(p);
    float wrap=clamp(dot(n,sun)*.48+.52,.0,1.);
    float edge=pow(1.-clamp(dot(n,eye),0.,1.),3.);
    vec3 cloth=base*(vec3(.629,.611,.619)+.385*wrap+.133*n.y);
    cloth+=vec3(.063,.077,.093)*edge;
    if(k==33){
       float skyShine=smoothstep(-.74,.62,reflect(-eye,n).y);
       cloth=base*(.81+1.05*skyShine)+vec3(.01,.066,.14)*edge;
       cloth+=vec3(.018,.068,.101)*smoothstep(-.13,.9,dot(n,normalize(vec3(.8,.5,-.2))));
    }
    if(k==34)cloth=base*(.59+.27*wrap);
    if(k==29||k==45)cloth+=vec3(.22,.16,.074)*pow(max(0.,dot(n,normalize(sun+eye))),8.);
    if(k==44)cloth=base;
    color=cloth*mix(vec3(.26,.34,.55),vec3(1.),day);
 }
 float d=length(p);
 color=aerial(color,normalize(p),d,view.z,point.y,sun);
 vec3 haze=vec3(.68,.765,.825)*(.24+.76*day);
 color=mix(color,haze,1.-exp(-d*storm.z*.0028));
 tint=vec4(color*(1.-storm.y*.42)+vec3(.17,.205,.29)*storm.w,1.);
 if(k<23)tint.rgb=spectrum(tint.rgb);
 if(k==46)tint.a=.56;
 if(k==44)tint.a=0.51*clamp(length(face.xyz),0.,1.);
}
