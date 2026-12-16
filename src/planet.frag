uniform vec4 storm,front;
uniform highp sampler2D cloudsTex;

uniform vec3 screen;
uniform vec3 sun;
uniform vec4 pose;
uniform vec3 settlement,systemSky;
uniform highp sampler2D globe;
uniform highp sampler2D terrain;
uniform highp sampler2D ridges;
uniform highp sampler2D isles;
out vec4 color;
float hash(vec2 p){
 vec3 a=fract(p.xyx*vec3(.1031,.1030,.0973));
 a+=dot(a,a.yzx+33.33);
 return fract((a.x+a.y)*a.z);
}
// Subdivide each octant into triangles in planet space. A triangle's
// centroid supplies its lighting normal, leaving coast coordinates untouched.
vec3 facets(vec3 n,float divisions){
 vec3 a=abs(n);
 vec3 cell=floor(a*(divisions/(a.x+a.y+a.z)));
 float side=clamp(divisions-cell.x-cell.y-cell.z,1.,2.);
 return normalize((cell+side/3.)*(2.*step(vec3(0.),n)-1.));
}
void main(){
 vec2 p=(gl_FragCoord.xy-.5*screen.xy)/(.413*min(screen.x,screen.y)*screen.z);
 float r=length(p);
 float px=2.42/(min(screen.x,screen.y)*screen.z);
 vec3 blue=vec3(.19,.626,.985);
 // Use the same solar direction just inside and outside the silhouette.
 vec3 orbitSun=normalize(sun.xzy*vec3(1.36,1.36,.78));
 if(r>1.){
   vec2 cell=p*screen.z*68.;
   float s=hash(floor(cell));
   float star=smoothstep(.91,1.,s)*(1.-smoothstep(0.,.19,length(fract(cell)-.5)));
   float edgeSun=dot(normalize(p),orbitSun.xy);
   float limb=smoothstep(-.25,.24,edgeSun);
   vec3 scatter=mix(blue,lowSun(sun),exp(-abs(edgeSun)*8.));
   vec2 q=p*screen.z;
   float band=exp(-abs(q.y-q.x*.59-.7)*2.2);
   float dust=textureLod(ridges,q*.1,1.).r;
   vec3 sky=vec3(.016,.04,.103)+vec3(.043,.125,.236)*band*dust;
   // A small amber satellite sits clear of the limb in landscape.
   vec3 ice=systemSky.x<.5?vec3(.51,1.,.92):systemSky.x<1.5?vec3(1.,.68,.39):systemSky.x<2.5?vec3(.72,.53,1.):vec3(.54,.79,1.);
   if(systemSky.x>=0.){
      sky+=ice*.18*dust*exp(-abs(q.y+q.x*(systemSky.y-.5)-.68)*4.);
      float orbit=1.04+systemSky.z*.7+systemSky.y*.23;
      vec2 satellite=vec2(cos(orbit),sin(orbit))*(1.18+.22*systemSky.y);
      vec2 off=(p-satellite)/(.077+.015*systemSky.z);
      float ring=length(vec2(off.x,off.y*3.+off.x*.92));
      if(ring>1.45&&ring<1.95)sky=mix(sky,ice,.53);
      if(dot(off,off)<1.){
         vec3 nm=vec3(off,sqrt(max(0.,1.-dot(off,off))));
         sky=ice*clamp(.5+.6*dot(facets(nm,6.),orbitSun),.18,1.);
         star=0.;
      }
   }
   vec2 disk=(p-vec2(1.54,.64))/.149;
   if(dot(disk,disk)<1.){
      vec3 mn=vec3(disk,sqrt(max(0.,1.-dot(disk,disk))));
      float light=dot(facets(mn,5.),normalize(vec3(sun.x,sun.z,.24)));
      sky=mix(vec3(.26,.131,.157),vec3(1.,.766,.372),clamp(.41+.76*light,.0,1.));
      star=0.;
   }
   sky+=star*mix(vec3(.58,.75,1.),vec3(1.,.86,.68),hash(floor(cell)+17.));
   float shell=.81*exp((1.-r)*63./worldInfo.y)+.21*exp((1.-r)*11./worldInfo.y);
   if(worldInfo.x>0. && mod(worldInfo.z,4.)<2.){
     vec2 ring=mat2(.94,-.342,.342,.94)*p;
     float radius=length(ring*vec2(1.,3.9));
     float opacity=smoothstep(1.27,1.39,radius)*(1.-smoothstep(1.92,2.21,radius));
     sky=mix(sky,vec3(.64,.55,.46)*(.68+.27*limb),opacity*(.59+.23*sin(radius*78.)));
   }
   color=vec4(sky+spectrum(scatter)*(.07+.93*limb)*shell,1.);
   return;
 }
 vec3 n=vec3(p,sqrt(max(0.,1.-r*r)));
 float y=dot(n.yz,pose.zw);
 float z=dot(n.yz,vec2(-pose.w,pose.z));
 vec2 uv=vec2((atan(n.x,z)+pose.x)*.15915494,asin(clamp(y,-1.,1.))*.31830989)+.5;
 // Match the local tangent plane during the orthographic handover.
 vec2 center=vec2(pose.x*.15915494,asin(clamp(pose.w,-1.,1.))*.31830989)+.5;
 vec2 regionalUV=center+p*vec2(.15915494/max(.025,pose.z),.31830989);
 if(pose.z<.5403023){
   float a=pose.z-pose.w*p.y;
   float b=pose.w+pose.z*p.y;
   regionalUV=center;
   regionalUV.x+=atan(p.x,a)*.159154943;
   regionalUV.y=.5+atan(b,length(vec2(p.x,a)))*.318309886;
 }
 uv=mix(uv,regionalUV,smoothstep(3.9,6.,screen.z));
 if(uv.y<0.||uv.y>1.){uv.y=1.-abs(1.-abs(uv.y));uv.x+=.5;}
 uv.x=fract(uv.x);
 float lod=max(0.,log2(326.*px/max(.15,n.z)));
 float distant=1.-smoothstep(1.15,3.3,screen.z);
 vec4 ground=vec4(0.);
 if(screen.z<3.9) ground=textureLod(globe,uv,lod+.75*distant);
 vec3 lightingNormal=n;
 if(distant>0.){
    // Rotate to east/up/north and back so the facets follow a dragged globe.
    mat2 yaw=mat2(cos(pose.x),-sin(pose.x),sin(pose.x),cos(pose.x));
    vec3 world=vec3(n.x,y,z);
    world.xz=yaw*world.xz;
    vec3 plane=facets(world,11.);
    plane.xz=transpose(yaw)*plane.xz;
    plane.yz=mat2(pose.z,pose.w,-pose.w,pose.z)*plane.yz;
    lightingNormal=mix(n,plane,distant*.94);
 }
 float region=smoothstep(1.8,6.,screen.z);
 vec3 light=normalize(sun.xzy*mix(vec3(1.36,1.36,.78),vec3(1.),region));
 vec3 moon=vec3(.024,.079,.164);
 float d=mix(dot(n,light),light.z,region);
 float day=smoothstep(-.19,.21,d);
 float ocean=smoothstep(.035,.16,ground.b-ground.r);
 // Remap the baked ocean without tinting the snow caps.
 ground.rgb=mix(ground.rgb,mix(deepSea,lagoon,smoothstep(.135,.67,ground.g)),
                ocean*(1.-smoothstep(.41,.69,ground.r)));
 if(eventInfo.w<0.){
   vec3 zone=climateAt(uv,0.,0.);
   vec3 continents=terrainColor(46.,.02,zone)*(.63+ground.g*.81);
   vec3 oceanTone=waterBiome(ground.rgb,vec2(0.),zone,1.,ground.g);
   ground.rgb=mix(continents,oceanTone,ocean);
 }
 ground.rgb+=distant*vec3(.025,.117,.057)*(1.-ocean);
 vec2 wind=vec2(pose.y,0.);
 float clouds=0.;
 if(screen.z<3.9) clouds=textureLod(globe,uv+wind,lod+1.45*distant).a;
 float shadow=clouds;
 float terrainHeight=0.;
 float detail=smoothstep(1.35,3.9,screen.z);
 // Zoom is uniform across a draw. Skip all relief fetches at orbit.
 if(screen.z>1.35){
   vec2 field=textureLod(terrain,uv,lod).rg;
   float h=(field.r*255.-128.)/110.;
   float wet=(field.g*255.-128.)/80.;
   vec2 tile=uv*vec2(13.,6.5);
   vec4 hills=textureLod(ridges,tile,max(0.,log2(1060.*px)));
   vec4 stone=textureLod(ridges,tile*2.,max(0.,log2(2120.*px)));
   float ridge=hills.r-.4;
   float spine=stone.r-.4;
   h+=ridge*.117+spine*.039;
   float peaks=textureLod(ridges,uv*vec2(7.,3.5)+vec2(.522,.306),lod).r;
   float massif=smoothstep(0.,.26,h);
   float height=h*230.+massif*(h*h*890.+pow(peaks,3.)*1130.+ridge*195.+spine*70.);
   terrainHeight=height*detail;
   float land=smoothstep(-1.,1.,height);
   vec3 sea=coast(height);
   if(eventInfo.w<0.)sea=waterBiome(sea,vec2(0.),climateAt(uv,wet,0.),1.,ridge+.45);
   sea+=.24*exp(-abs(height)*.4);
   // Shading follows the same relief scales used on the ground.
   vec2 slope=(hills.ba-.502)+.52*(stone.ba-.502);
   vec2 stepUV=1./vec2(textureSize(terrain,0));
   vec2 base=vec2(textureLod(terrain,uv+vec2(stepUV.x,0.),lod).r,
                  textureLod(terrain,uv+vec2(0.,stepUV.y),lod).r)-field.rr;
   slope=(slope*1.23+base*9.)*(.21+.79*massif);
   vec3 normal=normalize(mix(n,vec3(0.,0.,1.),region)-vec3(slope,0.));
   float hillshade=clamp(1.+1.23*(dot(normal,light)-d),.27,1.64);
   vec3 soil=terrainColor(height,1.-normalize(vec3(slope,1.)).z,climateAt(uv,wet,0.));
   vec3 bed=mix(sea,soil*hillshade,land);
   ground.rgb=mix(ground.rgb,bed,detail);
   ocean=mix(ocean,1.-land,detail);
   moon=mix(moon,nightLand(soil,normal.xzy,sun),land);
   // Clouds project toward the center above the surface. Shadows track the sun.
   vec2 offset=.0016*vec2(1.,2.)/max(.36,n.z);
   float upper=textureLod(globe,uv+wind-p*offset,lod).a;
   float lower=textureLod(globe,uv+wind+light.xy*offset*1.6,lod+.35).a;
   clouds=mix(clouds,upper*(.69+.12*stone.g-.42*smoothstep(4.,12.,screen.z)),detail);
   shadow=mix(shadow,lower*1.32,detail);
 }
 // Preserve the landing geography during the transition to the curved mesh.
 vec2 m=(uv-.5)*vec2(628318.53,314159.27);
 float local=0.;
 if(length(m)<9930.){
   float warp=textureLod(ridges,m/17300.,lod).r;
   local=1.-smoothstep(6850.+warp*1610.,9860.,length(m)+warp*480.);
 }
 if(local>0.){
   vec4 data=textureLod(isles,m/20000.+.5,max(1.35,log2(5120.*px)));
   float h=mix(terrainHeight,dot(data.rg,vec2(65280.,255.))/24.-256.,local);
   vec2 slope=tan((data.ba*255.-128.)/80.);
   vec3 normal=normalize(vec3(slope,1.));
   vec3 climate=climateAt(uv,.32,local);
   vec3 soil=terrainColor(h,1.-normal.z,climate);
   if(textureSize(climateMap,0).x>256){
     float cover=1.-textureLod(climateMap,m/20000.+.5,max(0.,log2(2560.*px))).a;
     soil=woodlandSoil(soil,local*cover,h,1.-normal.z,climate);
   }
   // The landing atlas has finer shading and different shoreline data.
   // Feather the lighting boundary over the outer islands at globe scale.
   local=mix(smoothstep(0.,.20,local),local*(1.-smoothstep(4700.,9000.,length(m))),distant);
   moon=mix(moon,mix(vec3(.012,.054,.149),nightLand(soil,normal.xzy,sun),step(0.,h)),local);
   float shade=clamp(.46+1.14*dot(normal,light),.26,1.43);
   vec3 water=coast(h);
   water=waterBiome(water,m,climate,1.,.5);
   water+=.36*exp(-abs(h)*.16);
   float land=smoothstep(-1.,1.,h);
   float bankDistance=bankAt(m,sectionAt(m));
   float channel=riverCoverage(bankDistance,px*100000.)*smoothstep(1280.,1430.,m.y);
   land*=1.-channel;
   water=mix(water,vec3(.09,.83,.84),channel);
   moon=mix(moon,vec3(.045,.205,.295),channel*local);
   ground.rgb=mix(ground.rgb,mix(water,soil*shade,land),local);
   ocean=mix(ocean,1.-land,local);
 }
 vec2 drift=front.z*vec2(3.,1.)/360.;
 float bank=textureLod(cloudsTex,m/12566.37+drift,max(0.,log2(4050.*px))).r;
 float cover=storm.x;
 if(front.w<0.) cover=.66-.34*cos(front.z*.06981317-dot(m,vec2(.00034,.00016)));
 clouds=max(clouds*(1.-.93*region)*min(1.,cover*3.),region*.56*smoothstep(.85,1.02,bank+cover*.72));
 shadow*=1.-region;
 vec2 weather=uv+wind;
 float curl=textureLod(ridges,weather*vec2(7.,4.),lod+1.).g;
 clouds=mix(clamp(clouds*(.92+.38*curl),0.,1.),smoothstep(.22,.65,clouds),distant*.83);
 float glitter=(1.-region)*pow(max(0.,dot(lightingNormal,normalize(light+vec3(0.,0.,1.)))),55.);
 vec3 surface=ground.rgb*(1.-.41*shadow)+ocean*glitter*vec3(.55,.56,.46);
 surface=mix(surface,mix(vec3(.60,.71,.83),vec3(1.,.994,.95),.45+.55*curl),.97*clouds);
 vec3 twilight=mix(lowSun(sun),vec3(1.06,1.025,1.),smoothstep(-.045,.35,d));
 // Only the ground catches faceted light. The atmosphere and day/night
 // boundary stay smooth all the way around the limb.
 float diffuse=mix(dot(lightingNormal,light),light.z,region);
 vec3 lit=surface*(vec3(.047,.082,.128)+day*twilight*(.28+.93*max(0.,diffuse)));
 lit+=distant*vec3(.015,.045,.081)*(1.-day);
 float rim=1.-n.z;
 // Extinguish surface detail on grazing rays before adding the bright rim.
 float grazing=pow(rim,5.);
 lit*=1.-.64*grazing;
 lit+=blue*(.46*rim*rim+.52*grazing)*(.075+.95*day);
 lit+=lowSun(sun)*exp(-abs(d)*14.)*(.18+rim*.77);
 lit=mix(lit,moon,region*(1.-smoothstep(-.19,.20,sun.y)));
 lit=mix(lit,aerial(lit,vec3(0.,-1.,0.),18344.,18344.,0.,sun),region);
 color=vec4(spectrum(lit),1.);
 if(settlement.z>0.){
   vec2 v=abs(m-settlement.xy)*(.413*min(screen.x,screen.y)*screen.z/100000.);
   float k=v.x+v.y;
   vec3 flag=settlement.z<1.5?vec3(.26,1.,.83):(settlement.z<2.5?vec3(1.,.65,.17):vec3(.91,.58,1.));
   color.rgb=mix(color.rgb,vec3(.04,.09,.18),1.-smoothstep(9.,10.,k));
   color.rgb=mix(color.rgb,flag,(1.-smoothstep(7.,8.,k))*max(smoothstep(4.,5.,k),1.-smoothstep(1.,3.,k)));
 }
}
