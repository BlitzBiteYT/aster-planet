uniform vec4 storm,front;
layout(location=0) in vec3 point;
layout(location=1) in vec4 face;
layout(location=2) in vec4 root;
layout(location=3) in vec4 site;
uniform float wind;
uniform vec4 ranges;
out vec4 tint;
void main(){
 vec2 pos=root.xy;
 bool tall=root.z<0.;
 float a=tall?-1.-root.z:root.z,b=root.w;
 float d=length(pos);
 vec2 uv=groundUV(pos);
 bool farTree=face.w>3.5;
 bool grass=face.w==3.,tree=abs(face.w)<1.5||farTree,shadow=face.w<0.;
 int kind=int(site.y);
 bool bush=kind==12;
 float h=site.x,grade=site.z;
 gl_Position=vec4(2.,2.,2.,1.);
 tint=vec4(0.);
 if(h<.035||h>1120.)return;
 if(tree && (h<.16||h>875.||grade>.65))return;
 float range=bush?ranges.y:tree?ranges.x:(grass?(tall?ranges.w:ranges.z):ranges.y);
 float ceiling=bush?36.:tree?215.:(grass?12.:36.);
 float fade=(1.-smoothstep(grass?.56:.74,1.,d/range))*(1.-smoothstep(.6,1.,view.z/ceiling));
 float size=fade*(tree?.73+.75*b:(grass?.68+.66*a:.22+1.25*b*b));
 if(tall) size*=1.42*smoothstep(5.,12.,d);
 float angle=a*6.2831853;
 float sn=sin(angle),cs=cos(angle);
 mat2 rot=mat2(cs,sn,-sn,cs);
 vec3 p=point;
 vec3 n=normalize(face.xyz);
 vec3 base;
 // Travelling waves use the root, never the billboard or the camera.
 // Whole cycles keep the 500-second clock wrap continuous.
 float gust=0.;
 float flutter=0.;
 if(!shadow && (grass || (tree && kind!=6))){
    vec2 field=metres(uv);
    float clock=wind*6.2831853;
    gust=.61*sin(dot(field,vec2(.184,.092))-clock*107.);
    // At distance only the travelling front is resolvable. Fade out
    // secondary wind before the first billboard transition.
    if(!farTree){
        float localWind=1.-smoothstep(48.,80.,d);
        gust+=localWind*.39*sin(dot(field,vec2(.31,.26))-clock*192.);
        flutter=localWind*sin(clock*397.+6.2831853*b+point.y*1.7);
    }
    gust*=1.+.83*storm.y;
 }
 if(shadow){
    // Feather a contact patch under the canopy or stone. The fan's y stores radius.
    // Keep the fan center at the trunk. Only the outer rim leans away from the light.
    vec2 castDir=sun.y<-.13?-sun.xz:sun.xz;
    float reach=mix(1.,2.64,1.-smoothstep(.04,.57,abs(sun.y)));
    p.xz-=castDir*reach*point.y*(tree?(kind==6?.75:1.45):.56);
    p.y=0.;
    base=vec3(0.);
 }else if(grass){
    if(tall)p.xz*=1.85;
    p.xz=mat2(angles.w,-angles.z,angles.z,angles.w)*p.xz;
    p.xz+=max(0.,p.y)*vec2(.12+.36*gust+.103*flutter,.08+.18*gust);
    base=mix(vec3(.22,.51,.095),vec3(.66,.79,.19),b);
    if(h<9.)base=mix(base,vec3(.86,.72,.27),.58);
    base*=p.y<0.?.66:1.03;
    base=mix(base,vec3(.54,.74,.17),smoothstep(4.,13.,d)*.48);
    base*=.92+.17*n.x+.105*gust;
    n=vec3(0.,1.,0.);
    if(kind==5)base*=vec3(1.55,.94,.79);
    if(kind==4)base*=vec3(.47,.71,1.15);
 }else{
    // Distant crowns are billboards. Rotating them into the depth axis
    // and then discarding depth would turn some trees edge-on.
    if(!farTree){
        p.xz=rot*p.xz;
        n.xz=rot*n.xz;
    }
    if(tree){
        bool wood=face.w<.5||face.w==4.;
        // Stable crown proportions per root, carried into the distant mesh.
        float spread=.81+.36*fract(7.31*b+2.17*a);
        if(!wood){
            vec2 pivot=kind==3 && !farTree?rot*vec2(.9,0.):vec2(0.);
            p.xz=mix(pivot,p.xz,spread);
            n.xz/=spread;
            n=normalize(n);
        }
        if(farTree){
            if(kind==9){p.x*=1.23;p.y*=1.33;}
            if(kind==10){p.x*=.63*(1.-smoothstep(3.,6.7,p.y)*.9);p.y*=1.8;}
            if(kind==11){p.x*=1.48;p.y=wood?p.y:3.1+p.y*.68;}
            if(kind==4){p.x*=1.-smoothstep(3.,6.6,p.y)*.88;p.y*=1.32;}
            if(kind==5){p.x*=1.4;p.y=p.y>2.?3.+p.y*.38:p.y;}
            if(kind==6){p.x*=.28;p.y*=.53;}
            if(kind==3 && !wood)p.y=3.1+p.y*.46;
            p.xz=p.x*vec2(angles.w,-angles.z);
            n=vec3(.0,.47,-.88);
        }
        base=wood?vec3(.64,.368,.19):mix(vec3(.082,.46,.24),vec3(.54,.78,.135),a*a);
        if(!wood){
            if(kind==3){
                base=mix(vec3(.043,.378,.22),canopy,a*.82);
                n.y=abs(n.y);
                p.xz+=vec2(.051,.032)*flutter*length(p.xz-rot*vec2(.9,0.));
                base*=.84+.13*b;
            }
            if(kind==4)base=mix(vec3(.035,.24,.194),vec3(.13,.55,.37),a);
            if(kind==5)base=mix(vec3(.27,.43,.08),vec3(.68,.66,.11),a);
            if(kind==6)base=vec3(.17,.53,.32);
            if(kind==9)base=mix(vec3(.075,.36,.16),vec3(.67,.84,.24),a*.74+.21*b);
            if(kind==10)base=mix(vec3(.035,.20,.19),vec3(.16,.59,.45),b);
            if(kind==11)base=mix(vec3(.27,.44,.09),vec3(.97,.55,.13),a);
            if(bush){
                base=mix(vec3(.028,.33,.21),vec3(.49,.72,.12),a);
                base*=.68+.48*smoothstep(0.,1.,p.y);
                if(face.w>1.2)base=vec3(1.,.27,.12);
            }
            if((kind==4||kind==10) && h>480. && n.y>.24)base=vec3(.77,.87,.96);
        }
        base*=.86+.32*max(n.y,0.)+.21*max(n.z,0.);
        p.y*=site.w>0.?site.w:.82+.43*a;
        // Bend continuously from a fixed foot through trunk and crown.
        // Both mesh tiers and the distant impostor use the same gust.
        float bend=max(0.,p.y)*smoothstep(0.,bush?.9:5.,p.y);
        p.xz+=bend*vec2(1.,.49)*((bush?.092:.037)*gust+(wood?0.:.009)*flutter);
        base+=vec3(.044,.054,.021)*smoothstep(2.8,5.,point.y);
    }else{
        base=mix(vec3(.29,.265,.32),vec3(.61,.49,.39),a);
        if(kind==6)base=vec3(.77,.27,.14);
        if(kind==8)base=vec3(.19,.15,.20);
        p.y*=.55+.85*a;
        base+=vec3(.097,.108,.135)*max(0.,n.y)+vec3(.035,.039,.056)*n.z;
    }
 }
 p*=size;
 if(shadow)p.y=elevation(groundUV(pos+p.xz)).z-h+.036;
 p.xz+=pos;
 p.y+=h-cameraSurface()-view.z-dot(pos,pos)/200000.;
 gl_Position=projectLocal(p);
 float day=smoothstep(-.19,.2,sun.y);
 float diffuse=max(0.,dot(n,sun));
 vec3 light=directLight(sun);
 vec3 lit=base*(vec3(.34,.43,.52)+light*(.75*diffuse+.24*smoothstep(.12,.26,diffuse)))+vec3(.02,.025,.045);
 if(tree && face.w==0.)lit+=vec3(.25,.135,.052)*(.16+max(0.,-n.z)*.6+max(0.,-n.x)*.9);
 if(tree && face.w==1.)lit+=vec3(.107,.14,.043)*max(0.,-n.z);
 tint=vec4(mix(nightLand(base,n,sun),lit,day),1.);
 if(farTree)tint.rgb=aerial(tint.rgb*.86,normalize(p),d,view.z,h,sun);
 tint.rgb*=1.-storm.y*.42;
 tint.rgb=mix(tint.rgb,vec3(.68,.765,.825)*(.24+.76*day),storm.z*(1.-exp(-d*.0027)));
 tint.rgb+=vec3(.17,.205,.29)*storm.w;
 if(bush && face.w>1.2)tint.rgb+=vec3(.16,.73,.58)*(1.-day);
 if(tree && worldInfo.x>0. && worldInfo.x<=2. && n.y>.28)tint.rgb=mix(tint.rgb,vec3(.78,.88,1.)*(.31+.69*day),.56);
 if(tree && kind==10)tint.rgb+=vec3(.03,.17,.14)*(1.-day)*smoothstep(.83,1.,b);
 tint.rgb=spectrum(tint.rgb);
 if(shadow)tint=vec4(.055,.078,.13,(1.-point.y)*(.35+.36*day)*fade);
}
