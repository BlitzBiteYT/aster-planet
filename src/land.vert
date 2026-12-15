uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;
uniform vec4 passInfo;
uniform int shadows;
uniform float firstCell;
out float shade;
out vec3 terrainSlope;
out vec3 climate;
void main(){
 int stride=int(view.w)+1;
 int layer=gl_VertexID/(stride*stride);
 vec2 node=vec2(gl_VertexID%stride,(gl_VertexID/stride)%stride)-view.w*.5;
 float cell=firstCell*exp2(float(layer));
 // The local height atlas is sampled at texel centres. Keep the lattice
 // fixed in world space when yaw, field of view or altitude changes.
 vec2 center=((origin.xy-.5)/origin.zw-9.765625)/cell;
 vec2 index=floor(center)+node;
 vec2 rel=index-center;
 // Collapse odd vertices onto their parents at the outside edge. Even
 // vertices then have exactly the same coordinates in adjacent rings.
 float border=smoothstep(view.w*.393,view.w*.5-1.,max(abs(rel.x),abs(rel.y)));
 vec2 offset=(rel-mod(index,2.)*border)*cell;
 float eye=view.z, down=angles.x, forward=angles.y;
 float x=dot(offset,vec2(angles.w,-angles.z));
 float z=dot(offset,angles.zw);
 // For a visible vertex z >= depth*(forward - abs(down)*view.y).
 // This bounds both sides of the frustum without a height fetch. Keep
 // four cells of guard band for triangles that touch a stitched edge.
 float edge=forward-abs(down)*view.y;
 if(edge>0. && eye<7300. && z+4.*cell < max(0.,abs(x)-4.*cell)*edge/view.x){
   gl_Position=vec4(x/view.x,z*down/view.y,z*forward,z*forward);
   return;
 }
 float camera=max(0.,elevation(origin.xy).z);
 tex=groundUV(offset);
 vec2 uv=tex;
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.x=fract(uv.x);
 uv.y=clamp(uv.y,.0005,.9995);
 biome=elevationAndSlope(uv,terrainSlope);
 climate=climateAt(uv,biome.y,terrainSlope.z);
 float bend=dot(offset,offset)/200000.;
 float signY=passInfo.z>.5?-1.:1.;
 float y=signY*biome.z-camera-bend-eye;
 local=vec3(offset.x,y,offset.y);
 float depth=z*forward-y*down;
 // Keep the regional projection on the same scale as the orbital map.
 float regional=smoothstep(7300.,18344.,eye);
 float projection=mix(depth,eye,regional);
 float nearZ=max(.24,eye*.022);
 // A square-root depth curve gives distant shores precision on D16.
 float clipZ=depth-2.*sqrt(nearZ*max(nearZ,depth));
 clipZ=mix(clipZ,(depth-eye)*.00001*eye,regional);
 gl_Position=vec4(x/view.x,(z*down+y*forward)/view.y,
   clipZ,projection);
 // Sample skyline blockers along the moving light direction.
 shade=1.;
 vec2 m=metres(uv);
 if(shadows>1 && terrainSlope.z>.5 && sun.y>-.04 && biome.x>0.){
    float horizon=-2.;
    for(int j=0;j<6;j++){
      if(j==4 && passInfo.z>.5)break;
      float stepM=36.*exp2(float(j)*1.15);
      vec2 occ=textureLod(isles,(m+stepM*sun.xz)/20000.+.5,0.).rg;
      horizon=max(horizon,(decode(occ)-biome.z-6.)/stepM);
    }
    shade=mix(.19,1.,smoothstep(horizon-.13,horizon+.085,sun.y));
 }
 if(shadows>1 && abs(front.w)>.5 && storm.x>.1 && sun.y>0.){
    vec2 uvCloud=(m+sun.xz*1980.)/12566.37+front.z*vec2(3.,1.)/360.;
    float bank=textureLod(cloudsTex,uvCloud,1.).r;
    shade*=1.-.38*smoothstep(.85,1.02,bank+storm.x*.72);
 }
}
