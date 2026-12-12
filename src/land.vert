void main(){
 int stride=int(view.w)+1;
 vec2 st=vec2(gl_VertexID%stride,gl_VertexID/stride)/view.w;
 float eye=view.z;
 float down=angles.x, forward=angles.y;
 float back=eye*max(0.,view.y*down-forward)*1.7;
 float span=eye*2.+7.;
 float range=max(15000.,eye*(view.y+2.));
 float z=span*(exp(st.y*log(1.+(range+back)/span))-1.)-back;
 float width=(abs(z)*forward+eye*down+min(900.,abs(z)*.7)+3.)*view.x*1.23;
 vec2 offset=mat2(angles.w,-angles.z,angles.z,angles.w)*vec2((st.x*2.-1.)*width,z);
 tex=origin.xy+offset*origin.zw;
 // Reflect over either pole and advance longitude by half a turn.
 vec2 uv=tex;
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.y=clamp(uv.y,.0005,.9995);
 biome=elevation(uv);
 float camera=elevation(origin.xy).z;
 float curvature=dot(offset,offset)/200000.;
 float y=(biome.z-camera-curvature)*morph-eye;
 local=vec3(offset.x,y,offset.y);
 float depth=z*forward-y*down;
 float nearZ=max(.12,eye*.015);
 float farZ=range*3.;
 float ndcZ=((farZ+nearZ)*depth-2.*nearZ*farZ)/(farZ-nearZ);
 gl_Position=vec4((st.x*2.-1.)*width/view.x,(z*down+y*forward)/view.y,ndcZ,depth);
}
