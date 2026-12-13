uniform vec4 storm,front;
layout(location=0) in vec3 point;
layout(location=1) in vec4 face;
layout(location=2) in vec3 center;
out vec4 tint;
out vec4 water;
uniform float wind,mirrorSign;
void main(){
 vec3 root=center;
 root.xz=(center.xz-front.xy)*vec2(1./(628318.53*origin.z),1.);
 water=vec4(0.);
 root.y=root.y*mirrorSign-elevation(origin.xy).z-view.z;
 float d=length(root);
 // Reduce the silhouette to a point before the regional projection starts.
 vec3 shape=point;
 shape.y*=mirrorSign;
 if(face.w==5.)shape.x+=sin(wind*1300.-face.y*16.)*face.y*.91;
 if(face.w==7.){
    shape.y*=1.+.17*sin(1040.*wind+face.x*3.)+storm.z*.58+storm.y*.24;
    shape.x+=face.y*(4.+5.*storm.y);
 }
 vec3 p=root+shape*(1.-smoothstep(4600.,view.w,d));
 p.y-=dot(p.xz,p.xz)/200000.;
 gl_Position=projectLocal(p);

 vec3 n=face.w<5.?normalize(face.xyz):vec3(0.,1.,0.);
 float day=smoothstep(-.19,.20,sun.y);
 float low=1.-smoothstep(.03,.57,sun.y);
 float sunward=max(0.,dot(n,sun));
 vec3 base=slate;
 if(face.w==1.)base=canopy*vec3(1.22,1.06,.87);
 if(face.w==2.)base=vec3(.42,.22,.12);
 if(face.w==3.)base=vec3(.12,.46,.25);
 // Turquoise bounce from the lagoon separates the facets below the rim.
 float bounce=max(0.,dot(n,vec3(-.76,-.48,-.44)));
 float rim=max(0.,dot(n,vec3(.91,.12,-.39)));
 vec3 ambient=mix(vec3(.21,.32,.46),vec3(.57,.64,.70),.5+.5*n.y);
 vec3 light=mix(vec3(1.,.95,.78),apricot,low);
 vec3 lit=base*(ambient+light*sunward);
 if(face.w==0.)lit+=vec3(.204,.239,.268)*bounce*bounce+vec3(.08,.117,.13)*rim;
 vec3 moon=nightLand(base,n,sun)+vec3(.021,.065,.096)*bounce;
 vec3 surface=mix(moon,lit,day);
 if(face.w==4.){
    float glint=clamp(.54-.39*n.x+.18*n.z,0.,1.);
    surface=mix(vec3(.035,.269,.367),vec3(.54,1.,.91),glint*glint);
 }
 float alpha=1.;
 if(face.w>=5.){
    water=face;
    if(face.w==5.){
        float highlight=.31+.25*face.x+.33*face.z+.34*pow(abs(face.x),5.);
        surface=mix(vec3(.052,.549,.647),vec3(.711,1.,1.),clamp(highlight,0.,1.));
        surface=mix(surface,vec3(.87,.995,.989),smoothstep(.91,1.,face.y));
    }else{
        surface=mix(vec3(.649,.961,1.),vec3(.986,.998,1.),face.z);
        alpha=(1.-face.y)*(face.w==6.?1.:.76+storm.z*.17);
        gl_Position.z-=.00012*gl_Position.w;
    }
    surface*=mix(vec3(.25,.48,.59),vec3(1.),day);
 }
 float fog=1.-exp(-d*(.000083+.000243*low));
 vec3 mist=mix(vec3(.09,.173,.304),mix(horizonBlue,apricot,low),day);
 surface=mix(surface,mist,fog);
 surface*=1.-storm.y*.42;
 surface=mix(surface,vec3(.68,.765,.825)*(.24+.76*day),storm.z*(1.-exp(-d*.0027)));
 tint=vec4(surface+vec3(.17,.205,.29)*storm.w,alpha);
}
