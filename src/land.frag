#version 300 es
precision highp float;
uniform highp sampler2D ridges;
uniform highp sampler2DArray albedo;
uniform highp sampler2DArray normals;
uniform vec4 view;
uniform vec4 origin;
uniform float morph;
uniform float wind;
in vec3 local;
in vec2 tex;
in vec3 biome;
out vec4 color;

const vec3 sun=vec3(-.875,.472,.108);
const vec3 horizon=vec3(.91,.867,.792);
const mat2 rot=mat2(.8,.6,-.6,.8);
vec3 palette(vec3 v){
 // Soft shoulder above the range of diffuse surfaces.
 vec3 excess=max(v-.74,0.);
 return min(v,vec3(.74))+.26*excess/(excess+.26);
}
void main(){
 float d=length(local);
 vec3 ray=local/d;
 vec3 face=normalize(cross(dFdx(local),dFdy(local)));
 if(face.y<0.)face=-face;
 vec2 tile=tex*vec2(13.,6.5);
 vec4 crest=texture(ridges,tile*.5+vec2(.522,.306));
 vec4 peaks=texture(ridges,tile*2.);
 vec4 ridge=texture(ridges,tile);
 vec2 slope=2.3*(crest.ba-.502)+(ridge.ba-.502)+1.3*(peaks.ba-.502);
 vec3 n=normalize(mix(normalize(vec3(-slope.x*2.8,1.,-slope.y*2.8)),face,.12));
 // Camera-relative metres keep the fine texture phase stable at high zoom.
 vec2 center=(origin.xy-.5)*vec2(628318.53,314159.27);
 vec2 p=local.xz;
 vec2 patchUV=fract(center/116.)+p/116.+.36*peaks.rg;
 vec4 patchMap=texture(ridges,patchUV);
 vec2 broad=fract(center/870.)+p/870.+.14*ridge.rg;
 vec2 med=fract(rot*center/28.)+rot*p/28.+.13*patchMap.rg;
 vec2 closeUV=fract(center/2.65)+p/2.65;
 vec3 farRock=texture(albedo,vec3(broad,4.)).rgb;
 vec3 massif=texture(albedo,vec3(rot*broad+vec2(.15,.62),2.)).rgb;
 vec3 rock=texture(albedo,vec3(med,2.)).rgb;
 vec3 moss=texture(albedo,vec3(med,4.)).rgb;
 vec3 turf=moss;
 if(view.z<75.) turf=texture(albedo,vec3(closeUV,0.)).rgb;
 vec3 gravel=texture(albedo,vec3(closeUV,1.)).rgb;
 vec3 ice=texture(albedo,vec3(med,3.)).rgb;
 float farMix=smoothstep(34.,230.,d);
 rock=mix(rock,massif,farMix);
 float wet=biome.y;
 float h=biome.x;
 float lat=sin(abs(tex.y-.5)*3.141593);
 float crag=1.-n.y;
 float dry=clamp(.42-.7*wet-abs(lat-.32)*.8,0.,1.);
 float trail=smoothstep(.265,.735,patchMap.g-.018*dry+.34*(gravel.g-.45));
 float rockMask=smoothstep(.33,.61,h-.12+.72*crag+.45*(patchMap.r-.5)+.5*(rock.r-.46));
 float frost=max(smoothstep(.59,.705,h+.19*wet-.66*crag+.86*(rock.r-.4)+.28*(peaks.g-.5)),smoothstep(.84,.91,lat+.07*wet));
 float nearMix=1.-smoothstep(9.,64.,d);

 vec3 meadow=mix(turf*vec3(1.3,1.38,1.31),gravel*vec3(1.13,1.14,1.12),trail);
 vec3 field=mix(moss*vec3(.82,.99,.74),meadow,nearMix);
 field*=mix(vec3(.8,1.1,.92),vec3(1.06,1.12,.91),dry);
 vec3 cliff=rock*vec3(.87,.97,1.06);
 cliff*=mix(vec3(1.),gravel*2.25,nearMix*.78);
 vec3 base=mix(field,cliff,rockMask);
 vec3 slab=base;
 if(view.w>100. && view.z<75.) slab=texture(albedo,vec3(fract(center/6.)+p/6.,4.)).rgb;
 base=mix(base,slab*vec3(1.04,1.02,1.12),nearMix*.46);
 base=mix(base,mix(farRock*vec3(.72,.82,.66),rock*vec3(.95,1.,1.08),rockMask),farMix);
 base=mix(gravel*vec3(1.63,1.5,1.31),base,smoothstep(.001,.04,h));
 base=mix(base,ice*vec3(1.42,1.46,1.53),frost);
 // Decode normal maps in the frame used by each material.
 vec2 grain=vec2(0.);
 if(view.z<75.) grain=texture(normals,vec3(closeUV,1.)).rg-.5;
 vec2 cliffN=texture(normals,vec3(med,2.)).rg-.5;
 if(view.w>100. && view.z<75.){
    grain=mix(texture(normals,vec3(closeUV,0.)).rg-.5,grain,trail);
    cliffN=mix(texture(normals,vec3(med,4.)).rg-.5,cliffN,rockMask);
 }
 cliffN=mix(cliffN,texture(normals,vec3(rot*broad+vec2(.15,.62),2.)).rg-.5,farMix);
 vec2 detailN=transpose(rot)*cliffN+grain*nearMix;
 vec3 N=normalize(n+vec3(detailN.x,0.,-detailN.y)*(1.8-1.52*frost));
 float diffuse=max(0.,dot(N,sun));
 float sky=.55+.45*N.y;
 float basin=clamp(.52+.45*crest.r+.23*ridge.g,.51,1.);
 float shade=smoothstep(.24,.8,texture(ridges,tile*.26+vec2(wind,0.)).g);
 vec3 bounce=vec3(.21,.30,.475)*sky*basin+vec3(.084,.052,.036)*(1.-N.y);
 vec3 direct=vec3(1.65,1.49,1.22)*diffuse*(1.-.38*shade);
 vec3 surface=base*sqrt(bounce+direct)*1.12;
 if(h<=0. && lat+.07*wet<.87){
    // Band-limit short waves with distance to avoid sparkling at the horizon.
    vec2 flow=vec2(wind*36.,wind*15.);
    float lod=clamp(log2(max(d*.24,1.)),0.,9.);
    vec2 waves=textureLod(ridges,med*vec2(.8,1.7)+flow,lod).ba-.502;
    vec2 chop=textureLod(ridges,closeUV*vec2(.75,1.9)-flow*1.5,lod+1.).ba-.502;
    vec2 capillary=textureLod(ridges,rot*closeUV*3.+flow*3.,lod+2.).ba-.502;
    vec2 ripple=waves*.22+chop*.39+capillary*.47;
    vec3 wave=normalize(vec3(ripple.x,1.,ripple.y));
    vec3 reflected=reflect(ray,wave);
    float f=.055+.945*pow(1.-clamp(-dot(ray,wave),0.,1.),4.);
    float shallow=pow(clamp(1.+h*3.4,0.,1.),3.);
    vec3 water=mix(vec3(.014,.145,.22),vec3(.045,.6,.58),shallow);
    vec3 skyColor=mix(horizon,vec3(.14,.38,.65),smoothstep(.0,.5,reflected.y));
    vec2 cloudUV=reflected.xz/(max(.0,reflected.y)+.19)*.085+vec2(.23+wind,.36);
    float cloud=textureLod(ridges,cloudUV,2.).g;
    skyColor=mix(skyColor,vec3(.98,.93,.84),.46*smoothstep(.54,.75,cloud));
    surface=mix(water,skyColor,f)+vec3(1.,.82,.54)*3.*pow(max(0.,dot(reflected,sun)),220.);
    surface+=vec3(.16,.48,.46)*max(0.,dot(ripple,sun.xz))*(1.-f);
    surface+=smoothstep(-.013,0.,h)*(.2+.55*patchMap.g);
 }
 float haze=1.-exp(-max(0.,d-view.z)*.00023);
 haze*=1.-smoothstep(900.,9000.,view.z);
 vec3 mist=mix(vec3(.44,.62,.83),horizon,smoothstep(1200.,7200.,d));
 surface=mix(palette(surface),mist,haze);
 color=vec4(surface,morph);
}
