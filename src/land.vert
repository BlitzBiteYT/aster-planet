uniform vec4 passInfo;
out float shade;
out vec3 terrainSlope;
void main(){
 int stride=int(view.w)+1;
 vec2 st=vec2(gl_VertexID%stride,gl_VertexID/stride)/view.w;
 float eye=view.z, down=angles.x, forward=angles.y;
 float back=eye*max(0.,view.y*down-forward)*1.7;
 float span=eye*1.8+28.;
 float range=max(14500.,eye*(view.y+2.));
 float z=span*(exp(st.y*log(1.+(range+back)/span))-1.)-back;
 float camera=elevation(origin.xy).z;
 float width=(abs(z)*forward+(eye+min(camera,abs(z)*2.+eye))*abs(down)+min(1700.,abs(z)*.25)*abs(down)+2.)*view.x*1.12;
 float x=(st.x*2.-1.)*width;
 vec2 offset=mat2(angles.w,-angles.z,angles.z,angles.w)*vec2(x,z);
 tex=origin.xy+offset*origin.zw;
 vec2 uv=tex;
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.y=clamp(uv.y,.0005,.9995);
 biome=elevationAndSlope(uv,terrainSlope);
 float bend=dot(offset,offset)/200000.;
 float signY=passInfo.z>.5?-1.:1.;
 float y=(signY*biome.z-camera-bend)*morph-eye;
 local=vec3(offset.x,y,offset.y);
 float depth=z*forward-y*down;
 float nearZ=max(.24,eye*.022);
 // A square-root depth curve gives distant shores precision on D16.
 float clipZ=depth*(1.-2.*sqrt(nearZ/max(.01,depth)));
 gl_Position=vec4(x/view.x,(z*down+y*forward)/view.y,
   clipZ,depth);
 // Sample skyline blockers along the moving light direction.
 shade=1.;
 vec2 m=metres(uv);
 if(terrainSlope.z>.5 && sun.y>-.04 && biome.x>0.){
    float horizon=-2.;
    for(int j=0;j<6;j++){
      if(j==4 && (view.w<100. || passInfo.z>.5))break;
      float stepM=36.*exp2(float(j)*1.15);
      vec2 occ=textureLod(isles,(m+stepM*sun.xz)/20000.+.5,0.).rg;
      horizon=max(horizon,(decode(occ)-biome.z-6.)/stepM);
    }
    shade=mix(.19,1.,smoothstep(horizon-.13,horizon+.085,sun.y));
 }
}
