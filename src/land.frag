#version 300 es
precision highp float;
uniform highp sampler2D ridges;
uniform vec4 view;
uniform vec4 origin;
uniform float morph;
in vec3 local;
in vec2 tex;
in vec3 biome;
out vec4 color;
void main(){
 float dist=length(local);
 vec3 dir=local/dist;
 vec3 norm=normalize(cross(dFdx(local),dFdy(local)));
 if(norm.y<0.) norm=-norm;
 vec2 anchor=origin.xy*vec2(13.,6.5);
 anchor.x*=min(1.,2.2e-6/origin.z);
 vec2 delta=local.xz*vec2(min(origin.z,2.2e-6),origin.w)*vec2(13.,6.5);
 vec2 tile=anchor+delta;
 vec4 large=texture(ridges,tile);
 vec4 mid=texture(ridges,mat2(4.,3.,-3.,4.)*tile);
 vec2 slopes=1.6*(texture(ridges,tile*.5+vec2(.522,.306)).ba-.502)+(large.ba-.502)+1.2*(texture(ridges,tile*2.).ba-.502)+.5*mat2(.8,-.6,.6,.8)*(mid.ba-.502);
 vec3 smoothN=normalize(vec3(-slopes.x*2.5,1.,-slopes.y*2.5));
 norm=normalize(mix(smoothN,norm,.08+.16*smoothstep(8.,90.,dist)));
 vec4 grit=texture(ridges,fract(anchor*137.)+delta*137.);
 vec4 rock=texture(ridges,fract(anchor*29.)+delta*29.);
 vec4 fine=vec4(.5);
 vec4 sand=vec4(.5);
 if(view.w>100. && view.z<120.){
 fine=texture(ridges,fract(anchor*1013.)+delta*1013.);
 }
 if(view.z<120.){
 sand=texture(ridges,fract(anchor*12721.)+delta*12721.);
 }
 vec2 rough=(grit.ba+rock.ba+fine.ba+sand.ba-2.008);
 vec3 N=normalize(norm+vec3(rough.x,0.,rough.y)*1.15);
 vec3 sun=normalize(vec3(-.79,.54,.52));
 float h=biome.x;
 float wet=biome.y;
 float latitude=abs(tex.y-.5)*3.14159;
 float dry=clamp(.7-wet*.65-abs(sin(latitude)-.32)*2.,0.,1.);
 float variation=.17*rock.g+.24*grit.r+.24*fine.g+.35*sand.g;
 vec3 grass=mix(vec3(.14,.34,.18),vec3(.75,.54,.27),dry);
 float stone=smoothstep(.19,.72,h+1.3*(1.-norm.y)+.22*(variation-.45));
 vec3 base=mix(grass,vec3(.49,.416,.35),stone);
 float snow=smoothstep(.625,.78,h+.24*wet+.22*(variation-.45)-.4*(1.-norm.y));
 snow=max(snow,smoothstep(.84,.91,sin(latitude)+.07*wet));
 base=mix(base,vec3(.92,.96,1.),snow);
 base=mix(vec3(.87,.75,.51),base,max(snow,smoothstep(.0,.035,h)));
 float diffuse=max(0.,dot(N,sun));
 vec3 light=vec3(.31,.37,.49)*(.65+.35*N.y)+vec3(1.17,1.04,.87)*diffuse;
 vec3 surface=base*light*(.35+1.48*variation);
 if(h<=0. && sin(latitude)+.07*wet<.87){
    vec3 wave=normalize(vec3(rough.x*.085,1.,rough.y*.085));
    float shine=pow(max(0.,dot(reflect(dir,wave),sun)),90.);
    float f=pow(1.-max(0.,-dir.y),4.);
    vec3 water=mix(vec3(.018,.15,.26),vec3(.07,.64,.61),pow(clamp(1.+h*3.6,0.,1.),3.));
    surface=mix(water,vec3(.71,.84,.96),f*.85)+shine+.10*(variation-.4);
 }
 float haze=1.-exp(-max(0.,dist-view.z)*.00022);
 haze*=1.-smoothstep(900.,9000.,view.z);
 surface=mix(surface,vec3(.78,.866,.94),haze);
 color=vec4(surface,morph);
}
