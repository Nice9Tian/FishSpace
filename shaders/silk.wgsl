// The four coordinates of a patch are (longitudinal, transverse, cut, side).
// x runs head-to-tail; y is dorsal; z points out through the right gill.
struct Joint { p:vec4f, side:vec4f, dorsal:vec4f }
struct Rig { dye:vec4f, shape:vec4f, spine:array<Joint,17> }
@group(0) @binding(1) var<storage,read> rigs:array<Rig>;

struct Silk {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec4f,
    @location(1) local:vec3f,
    @location(2) point:vec3f,
    @location(3) normal:vec3f,
    @location(4) @interpolate(flat) dye:vec4f,
    @location(5) @interpolate(flat) shape:vec4f,
}

fn width(s:f32)->f32 {
    let x=clamp(s/0.681,0.,1.);
    let swell=pow(max(0.,sin(PI*pow(x,0.84))),0.71);
    return (0.114-0.073*x)*swell + 0.007*smoothstep(0.47,0.59,s)*(1.-smoothstep(0.626,0.681,s));
}

fn cut(uv:vec4f,phase:f32,seed:f32,kind:f32,effort:f32)->vec3f {
    let u=uv.x;
    let v=uv.y;
    let j=uv.w;
    let flow=phase-u*2.41;
    // Different families cut from the same pattern: kingfisher streamers,
    // swallowtail, sun fan and a pair of softer, round-edged silvery petals.
    let stream=kind==0.;
    let split=kind==1.;
    let petal=kind==3.;
    let silk=(0.81+0.32*seed)*(1.08-0.13*effort);
    let flutter=sin(flow+v*4.3);
    if uv.z<0.5 {
        let s=0.681*(0.5-0.5*cos(PI*u));
        let h=width(s);
        let angle=TAU*v;
        return vec3f(s, h*sin(angle),h*0.615*cos(angle));
    }
    if uv.z<1.5 {
        // The outermost rays lead the tail tips. Allow the centre to trail
        // behind by half a beat and the two lobes to fold independently.
        let b=2.*v-1.;
        let k=abs(b);
        let wing=k*k;
        let ripple=sin(26.*v+flow+0.8*seed);
        let sweep=0.071*flutter+0.128*seed;
        var span=0.218+0.154*pow(k,1.47)*(0.87+0.11*b+sweep);
        var flare=0.195;
        if stream {
            span=0.202+0.162*wing*wing*(0.95-0.139*b+sweep)+0.023*k;
            flare=0.139+0.034*seed;
        } else if split {
            span=0.148+0.19*pow(k,1.07)*(0.92+0.16*b+sweep)+0.027*wing;
            flare=0.216;
        } else if petal {
            span=0.246+0.105*sin(PI*k*0.94)+0.027*b+0.014*flutter;
            flare=0.199;
        }
        let s=0.59+u*(min(0.402,span)+0.005*ripple);
        let y=b*(0.009+u*(flare+0.023*sin(PI*u)))*silk+u*u*(0.017*sin(flow)+0.016*wing);
        let z=u*u*(0.035*flutter+0.028*b*cos(flow)+0.007*sin(11.*v+flow)+0.007*ripple);
        return vec3f(s,y,z);
    }
    if uv.z<2.5 {
        // Scale the leading and trailing edges to zero before sweeping back,
        // so an oblique view never sees a detached corner at the root.
        let dorsal=j>0.;
        let a=select(0.336,0.164,dorsal);
        let b=select(0.53,0.571,dorsal);
        let lobe=max(0.,sin(PI*v));
        var rise=pow(lobe,1.11)*(1.57-1.16*v);
        var comb=0.046;
        if stream {
            rise=lobe*(0.57+0.16*cos(7.*v+0.3*flutter));
            comb=0.141;
        } else if split {
            rise=lobe*lobe*(2.86-3.1*v+0.29*flutter);
            rise=max(0.,rise);
            comb=0.104;
        } else if petal {
            rise=pow(lobe,0.68)*(0.93+0.081*sin(17.*v+flow));
            comb=0.093;
        }
        let s=mix(a,b,v)+u*comb*rise;
        let crest=select(0.069,0.112,dorsal)*rise;
        let y=j*(width(s)*0.88+u*crest*silk*(1.+0.13*flutter));
        let z=u*rise*(0.009*flutter+0.004*sin(9.*v+flow));
        return vec3f(s,y,z);
    }
    if uv.z<3.5 {
        let lift=0.052*sin(flow+0.7+j*0.16)*u;
        let span=pow(max(0.,sin(PI*v)),0.61);
        let s=0.172+0.048*v+u*(0.079+select(0.12,0.165,petal)*span+0.024*v);
        let y=-0.018+u*(0.023-0.129*v)-0.034*sin(PI*u)+lift;
        let z=j*(0.039+u*(0.044+0.081*span+0.047*cos(flow+1.12)));
        return vec3f(s,y,z);
    }
    let s=0.245+u*(select(0.32,0.42,stream)+0.147*seed);
    let y=-0.062-0.087*sin(2.63*u)+0.026*sin(flow)*u+(v-0.5)*0.011*(1.-u);
    let z=j*(0.013+0.068*sin(PI*u)+0.036*u*cos(flow+1.2));
    return vec3f(s,y,z);
}

@vertex fn vs(@location(0) uv:vec4f,@builtin(instance_index) id:u32)->Silk {
    let dye=rigs[id].dye;
    let shape=rigs[id].shape;
    let point=cut(uv,dye.z,dye.y,dye.x,shape.y);
    let b=point.x*16.;
    let k=min(u32(b),15u);
    let j0=rigs[id].spine[k];
    let j1=rigs[id].spine[k+1u];
    let t=b-f32(k);
    let side=mix(j0.side.xyz,j1.side.xyz,t);
    let top=mix(j0.dorsal.xyz,j1.dorsal.xyz,t);
    let axis=cross(side,top);
    let world=mix(j0.p.xyz,j1.p.xyz,t)+shape.x*(top*point.y+side*point.z);
    let slope=(width(point.x+0.002)-width(point.x-0.002))*250.;
    let normal=normalize(side*cos(TAU*uv.y)*1.55+top*sin(TAU*uv.y)-axis*slope);
    return Silk(project(world,rigs[id].spine[4].p.xyz,shape.z>0.),uv,point,world,normal,dye,shape);
}

struct Pigment {ink:vec3f, wash:vec3f, leaf:vec3f}
fn dyeing(t:f32,seed:f32)->Pigment {
    if t<0.5 {return Pigment(vec3f(0.001,0.012,0.059),vec3f(0.002,0.36+0.31*seed,0.92),vec3f(0.12,1.,0.62));}
    if t<1.5 {return Pigment(vec3f(0.016,0.002,0.072),vec3f(0.14+0.07*seed,0.041,0.81),vec3f(1.,0.19,0.44));}
    if t<2.5 {return Pigment(vec3f(0.083,0.002,0.021),vec3f(1.,0.023+0.12*seed,0.047),vec3f(1.,0.72,0.18));}
    return Pigment(vec3f(0.002,0.023,0.071),vec3f(0.019,0.17,0.87),vec3f(0.37,0.83,1.));
}

// Offset arcs rather than a checked pattern; small facets disappear first
// when they are smaller than a screen pixel.
fn scale(s:f32,r:f32,seed:f32)->vec2f {
    let row=r*8.;
    let x=s*72.+0.5*(floor(row)-2.*floor(0.5*row));
    let id=floor(vec2f(x,row));
    let centre=fract(vec2f(x,row))-0.5;
    let arc=abs(length(centre+vec2f(0.32,0.))-0.563);
    let sheen=(1.-smoothstep(0.01,0.15,arc))*(1.-smoothstep(0.37,0.52,abs(centre.y)));
    return vec2f(sheen,hash(id+seed));
}

// Conserve the integrated luminance of a glowing thread once its width
// falls below one pixel. This suppresses strobing among distant shoals.
fn filament(x:f32,frequency:f32,pixel:f32)->f32 {
    let stretch=sqrt(1.+sq(0.26*pixel*frequency));
    return exp(-abs(x)*frequency/stretch)/stretch;
}
fn body(in:Silk,d:Pigment,facing:f32,view:vec3f,detail:f32,pixel:vec2f)->vec3f {
    let s=in.local.x;
    let h=in.local.y;
    let r=h/max(0.005,width(s));
    let n=normalize(in.normal);
    let phase=f.eye.w*1.24+in.dye.y*15.;
    let silk=sin(5.7*r+s*21.+phase)*0.5+0.5;
    let wash=mix(d.wash,d.leaf,0.01+0.14*silk+0.17*s);
    let pearl=mix(d.ink,wash,0.19+0.34*sq(1.-abs(r)));
    var c=pearl*(0.52+0.33*dot(n,SUN));
    let rim=pow(1.-facing,3.1);
    c+=wash*(0.58+0.53*silk)*rim;
    let glint=pow(max(dot(n,normalize(view+SUN)),0.),46.);
    c+=vec3f(0.4,0.73,1.)*glint*0.39;
    let scales=scale(s,r,in.dye.y);
    let field=smoothstep(0.132,0.213,s)*(1.-smoothstep(0.49,0.644,s));
    c+=d.wash*field*0.07;
    c+=mix(d.wash,d.leaf,scales.y)*field*detail*scales.x*(0.12+pow(scales.y,4.)*(0.51+silk*1.99));
    let lateral=h-(0.012+0.006*in.dye.y)*sin(10.1*s-1.18);
    let silver=vec3f(1.,0.84,0.58);
    let seam=filament(lateral,430.,pixel.y)*smoothstep(0.091,0.19,s);
    let band=smoothstep(0.11,0.19,s)*(1.-smoothstep(0.47,0.6,s));
    c+=d.leaf*band*exp(-sq(42.*lateral))*0.051;
    c+=mix(d.leaf,silver,0.26)*seam*(1.54+0.44*silk);
    c+=d.leaf*filament(lateral+0.012,614.,pixel.y)*field*0.91;
    let dots=length(vec2f(fract(s*38.)-0.5,(lateral-0.016)*38.));
    c+=silver*field*mix(0.018,1.-smoothstep(0.044,0.114,dots),detail)*2.55;
    let gill=s+4.18*h*h+0.19*h-0.145;
    c+=d.leaf*filament(gill,626.,pixel.x)*1.11;
    c+=d.wash*filament(gill+0.012,410.,pixel.x);
    let spots=vec2f(gill+0.01,h)*106.;
    let cells=floor(spots);
    let metal=hash(cells+in.dye.y);
    let facet=exp(-sq(length(fract(spots)-0.5)*6.));
    let gill_field=smoothstep(0.015,0.049,h-gill*0.42)*(1.-smoothstep(0.006,0.065,abs(gill+0.021)));
    c+=silver*metal*metal*facet*gill_field*detail*2.5;
    // A slight opening on the downstroke, very faint at rest.
    let lip=h+0.003+0.089*s+0.0018*sin(phase);
    let mouth=exp(-sq(lip*740.))*(1.-smoothstep(0.01,0.042,s))*detail;
    c*=1.-mouth*0.76;
    c+=d.leaf*filament(lip+0.002,890.,pixel.y)*(1.-smoothstep(0.01,0.042,s))*detail*0.62;
    // Inlaid eye in the surface coordinates (pupil, iris and catch light).
    let uv=(in.local.xy-vec2f(0.076,0.015))*77.;
    let k=length(uv);
    c=mix(c,d.ink*0.087,(1.-smoothstep(1.12,1.5,k)));
    c+=mix(silver,d.leaf,0.68)*exp(-sq(11.6*(k-0.99)))*2.;
    let iris=0.52+0.38*cos(22.*atan2(uv.y,uv.x)+13.*k);
    c+=d.leaf*exp(-sq(6.3*(k-0.74)))*(0.24+0.56*iris);
    c+=wash*exp(-sq(21.*(k-1.25)))*0.43;
    c+=silver*exp(-sq(8.2*(k-0.66)))*max(0.,-uv.y)*0.73;
    c+=vec3f(2.8)*exp(-62.*dot(uv+vec2f(0.26,-0.32),uv+vec2f(0.26,-0.32)));
    return c;
}

fn veil(in:Silk,d:Pigment,detail:f32,pixel:vec2f)->vec4f {
    let u=in.uv.x;
    let v=in.uv.y;
    let phase=in.dye.z;
    let tail=in.uv.z<1.5;
    let thread=in.uv.z>3.5;
    let veins=select(17.,45.,tail)+floor(in.dye.y*6.);
    let wave=sin(18.*v+phase-4.4*u);
    let w=v*veins+sin(15.4*v+3.7*u)*0.23+wave*0.12;
    let ridge=mix(0.19,pow(0.5+0.5*cos(TAU*w),11.),detail);
    let fleck=pow(0.5+0.5*sin(phase-u*15.+v*47.),5.);
    let rays=sq(0.5+0.5*cos(TAU*w*0.21));
    let rib=ridge*(0.19+rays+fleck*0.72);
    let pearl=pow(0.5+0.5*sin(84.4*u+wave*4.),10.) * sq(fleck);
    let tip=smoothstep(0.63,0.988,u);
    let trim=filament(1.-u,107.,pixel.x)+filament(min(v,1.-v),84.,pixel.y);
    let silk=sin(12.6*u-15.*v+phase);
    let color=mix(d.wash,d.leaf,smoothstep(0.13,0.94,u+0.079*silk));
    var c=mix(d.ink,color,0.27+0.21*sin(15.*v+u*4.)+0.18*rays);
    c+=color*(0.21*tip+0.78*rib);
    c+=mix(d.leaf,vec3f(0.91,0.84,0.62),0.34)*pearl*detail*ridge*5.;
    c+=mix(d.leaf,vec3f(1.,0.93,0.73),0.14)*trim*1.64;
    if tail {
        let subrim=filament(0.92-u+0.026*wave,162.,pixel.x);
        c+=d.leaf*(0.31+0.19*silk)*subrim;
        let dots=length(vec2f(fract(w)-0.5,18.*(u-0.82+0.066*wave)));
        c+=vec3f(1.,0.88,0.71)*2.08*detail*exp(-sq(dots*8.));
    }
    var alpha=0.27+0.32*rib+0.09*tip+0.54*trim;
    if thread { c=d.leaf*(0.66+0.63*rays);alpha=0.78*(1.-0.38*u); }
    return vec4f(c,min(1.,alpha));
}

@fragment fn fs(in:Silk)->@location(0) vec4f {
    let view=normalize(f.eye.xyz-in.point);
    let facing=clamp(abs(dot(normalize(in.normal),view)),0.,1.);
    let pigment=dyeing(in.dye.x,in.dye.y);
    let dist=distance(in.point,f.eye.xyz);
    let stage=f.room.w==3.;
    let pixels=f.lens.y*in.shape.x/(2.*f.front.w*dist);
    let detail=smoothstep(112.,417.,pixels);
    let pixel=fwidth(in.local.xy);
    let embroidery=fwidth(in.uv.xy);
    var c=vec4f(0.);
    if in.uv.z<0.5 { c=vec4f(body(in,pigment,facing,view,detail,pixel),1.); }
    else { c=veil(in,pigment,detail,embroidery); }
    let falloff=exp(-0.242*max(0.,dist-select(2.95,5.3,stage)));
    let energy=(0.74+in.shape.y*0.42+0.21*in.dye.y)*(1.+(1.-detail)*0.38);
    let haze=mix(vec3f(0.002,0.008,0.034),vec3f(0.004,0.09,0.22),sq(f.up.w));
    let ink=mix(haze,c.rgb*energy,falloff);
    return vec4f(ink,c.a*in.dye.w*(1.-smoothstep(select(5.5,9.,stage),select(12.,16.,stage),dist)));
}
