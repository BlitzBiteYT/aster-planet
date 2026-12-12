layout(location=0) in vec3 point;
layout(location=1) in vec4 face;
layout(location=2) in vec4 root;
uniform float wind;
out vec4 tint;
void main(){
 vec2 pos=root.xy;
 bool tall=root.z<0.;
 float a=tall?-1.-root.z:root.z,b=root.w;
 float d=length(pos);
 vec2 uv=origin.xy+pos*origin.zw;
 vec3 slope;
 vec3 ground=elevationAndSlope(uv,slope);
 float h=ground.x;
 bool grass=face.w>2.5,tree=abs(face.w)<1.5,shadow=face.w<0.;
 gl_Position=vec4(2.,2.,2.,1.);
 tint=vec4(0.);
 if(h<.035||h>1120.)return;
 if(slope.z>.5)slope.xy=(textureLod(isles,metres(uv)/20000.+.5,0.).ba*255.-128.)/80.;
 float grade=length(slope.xy);
 if(tree && (h<.16||h>720.||grade>.54||ground.y<-.24))return;
 if(grass && (grade>.63||h>840.||h<.23|| (h<6. && b>.23+.11*h)))return;
 if(tall && (h<3.||d<5.))return;
 float range=tree?132.:(grass?(tall?34.:13.):48.);
 float ceiling=tree?100.:(grass?12.:36.);
 float fade=(1.-smoothstep(grass?.56:.74,1.,d/range))*(1.-smoothstep(.6,1.,view.z/ceiling));
 float size=fade*(tree?.73+.75*b:(grass?.68+.66*a:.22+1.25*b*b));
 if(tall) size*=1.42*smoothstep(5.,12.,d);
 float angle=a*6.2831853;
 float sn=sin(angle),cs=cos(angle);
 mat2 rot=mat2(cs,sn,-sn,cs);
 vec3 p=point;
 vec3 n=normalize(face.xyz);
 vec3 base;
 if(shadow){
    // Feather a contact patch under the canopy or stone. The fan's y stores radius.
    p.xz-=sun.xz*(tree?1.8:.56);
    p.y=0.;
    base=vec3(0.);
 }else if(grass){
    if(tall)p.xz*=1.85;
    p.xz+=max(0.,p.y)*vec2(.16*sin(960.*wind+6.*b),.075);
    p.xz=mat2(angles.w,-angles.z,angles.z,angles.w)*p.xz;
    base=mix(vec3(.22,.51,.095),vec3(.66,.79,.19),b);
    if(h<9.)base=mix(base,vec3(.85,.68,.24),.48);
    base*=p.y<0.?.49:1.03;
    base=mix(base,vec3(.54,.74,.17),smoothstep(4.,13.,d)*.48);
    n=vec3(0.,1.,0.);
 }else{
    p.xz=rot*p.xz;
    n.xz=rot*n.xz;
    if(tree){
        base=face.w<.5?vec3(.42,.22,.12):mix(vec3(.082,.46,.24),vec3(.54,.78,.135),a*a);
        base*=.86+.32*max(n.y,0.)+.21*max(n.z,0.);
        p.y*=.82+.43*a;
        base+=vec3(.058,.095,.021)*smoothstep(2.8,5.,point.y);
    }else{
        base=mix(vec3(.29,.265,.32),vec3(.61,.49,.39),a);
        p.y*=.55+.85*a;
    }
 }
 p*=size;
 if(shadow)p.y=elevation(uv+p.xz*origin.zw).z-ground.z+.036;
 p.xz+=pos;
 p.y+=ground.z-elevation(origin.xy).z-view.z-dot(pos,pos)/200000.;
 float z=dot(p.xz,angles.zw);
 float x=dot(p.xz,vec2(angles.w,-angles.z));
 float depth=z*angles.y-p.y*angles.x;
 float nearZ=max(.24,view.z*.022);
 gl_Position=vec4(x/view.x,(z*angles.x+p.y*angles.y)/view.y,depth-2.*sqrt(nearZ*max(nearZ,depth)),depth);
 float day=smoothstep(-.19,.2,sun.y);
 float low=1.-smoothstep(.03,.57,sun.y);
 float diffuse=max(0.,dot(n,sun));
 vec3 light=mix(vec3(1.,.94,.8),vec3(1.,.68,.34),low);
 vec3 lit=base*(vec3(.34,.43,.52)+light*(.75*diffuse+.24*smoothstep(.12,.26,diffuse)))+vec3(.02,.025,.045);
 tint=vec4(mix(nightLand(base,n,sun),lit,day),1.);
 if(shadow)tint=vec4(.055,.078,.13,(1.-point.y)*(.32+.38*day)*fade);
}
