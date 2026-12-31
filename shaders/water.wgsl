@group(0) @binding(1) var field:texture_2d<f32>;
@group(0) @binding(2) var wrap:sampler;
@group(0) @binding(3) var reflected:texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) id:u32)->Plane {return triangle(id);}

fn lightmap(q:vec2f) -> f32 {return textureSampleLevel(field,wrap,q,0.).r;}

// Look up through the underside of the wave field. The critical angle splits
// the view into reflected water, thin bright folds and an aperture of sky.
fn surface(rd:vec3f,p:vec2f,dist:f32) -> vec3f {
    let t = f.eye.w;
    let drift = p*vec2f(0.52,0.7)-t*vec2f(0.035,0.09);
    var u=p+(vec2f(fbm(drift),fbm(drift+8.))-0.5)*0.72;
    var slope=vec2f(0.);
    for (var i=0; i<16; i++) {
        let fi=f32(i);
        let a=fi*2.4+1.15;
        let dir=vec2f(sin(a),cos(a));
        let k=2.4*exp(fi*0.183);
        let phase=dot(u,dir)*k+2.15*fi-0.91*t*sqrt(k);
        let h=sin(phase);
        let dh=cos(phase);
        slope+=dir*dh*(0.086+0.043*h)*(1.-fi*0.043);
        u+=dir*h*0.226/k;
    }
    let n=normalize(vec3f(slope.x,1.,slope.y));
    let c=max(dot(rd,n),0.);
    let flare=exp(-5.5*(1.-dot(rd,normalize(SUN))));
    let shine=exp(-43.*abs(c-0.61));
    let window=smoothstep(0.53,0.8,c);
    let shade=vec3f(0.001,0.026,0.108)+c*c*vec3f(0.057,0.47,0.67);
    let sky=vec3f(0.2,0.97,1.05)+vec3f(1.,1.3,1.28)*flare;
    let light = mix(shade,sky,window)+shine*vec3f(0.13,0.36,0.34);
    return light*(0.68+flare*1.7)*exp(-dist*0.035);
}

fn bed(p:vec2f,d:f32) -> vec3f {
    let t = f.eye.w;
    let height = fbm(p*0.49);
    let ripples = p.y*39.+p.x*6.9+height*22.+fbm(p*1.24)*11.;
    let sand = 0.87 + 0.09*sin(ripples)+0.06*sin(ripples*1.93)+0.2*noise(p*129.);
    let drift = vec2f(0.022,-0.027)*t;
    let dapples = fbm(p*0.22+drift);
    let sun = smoothstep(0.17,0.82,dapples+0.22*height-0.14);
    let q = p*0.098+vec2f(height*0.017,sin(ripples)*0.00032);
    let width = (0.95+0.048*d*d)/1536.;
    let chroma=vec2f(1.,0.41)*width;
    var primary=vec3f(lightmap(q+chroma),lightmap(q),lightmap(q-chroma));
    var halo=0.;
    for (var i=0; i<10; i++) {
        let a=f32(i)*2.4;
        halo+=lightmap(q+vec2f(cos(a),sin(a))*sqrt(f32(i)+0.1)*width);
    }
    let secondary=lightmap(q.yx*1.4+drift*0.24);
    let caustic=primary*0.134 + halo*0.0686 + secondary*0.18;
    let energy=(0.18+sun*1.3)*(0.36*caustic+0.28*max(vec3f(0.),caustic-1.3));
    let pigment=vec3f(0.005,0.057,0.17)*(0.49+height);
    let light=vec3f(0.061,0.337,0.461)*energy;
    return sand*(pigment*(0.31+sun)+light*mix(0.79,0.13,smoothstep(4.,18.,d)));
}

// Distant eroded sills. Heights are sampled on concentric world-space arcs,
// not a sky texture: moving the eye creates parallax between layers.
fn ridge(rd:vec3f,radius:f32,lift:f32,soft:f32)->f32 {
    let p=f.eye.xyz+rd*(radius/max(0.01,length(rd.xz)));
    let a=fbm(p.xz*0.114+radius);
    let b=fbm(p.xz*1.38);
    let gully=smoothstep(0.0,0.94,abs(rd.x+rd.z*0.13));
    let y=-1.61+lift*(0.4+0.95*gully)*(0.78*smoothstep(0.29,0.62,a)+0.31*b);
    return 1.-smoothstep(-soft,soft,p.y-y);
}

// A low, turbulent glimmer, briefly pushed into waves by actual footfalls.
// The shadows are only for review, never projected onto the real person.
fn footsteps(q:vec2f)->vec3f {
    let t=f.eye.w;
    let p=q-f.person.xz;
    let r=length(p);
    if r>4.5 {return vec3f(0.);}
    let grain=fbm(q*5.6+t*vec2f(0.015,-0.086));
    let foam=noise(q*32.-grain*3.);
    let warp=0.154*(grain-0.5)+0.02*foam;
    let inner=exp(-r*2.14)*f.feet[0].w;
    let shimmer=0.18+0.82*sq(sin(7.2*(r+warp)-t*0.69));
    var ripple=0.;
    for(var i=0;i<4;i++) {
        let step=f.steps[i];
        let age=step.z;
        let d=distance(q,step.xy)+warp-0.67*age;
        let wave=0.94*exp(-sq((d-0.09)*16.))+0.37*exp(-sq((d+0.11)*19.));
        ripple+=wave*step.w*smoothstep(0.,0.22,age)*(1.-smoothstep(0.21,2.37,age));
    }
    let dust=0.27+0.87*grain+1.8*sq(foam*foam*foam);
    return vec3f(0.071,0.48,0.72)*dust*(inner*shimmer*grain*0.58+ripple*grain*0.31);
}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    let rd=ray(in.uv);
    let day=f.up.w;
    let origin=f.eye.xyz;
    let level=select(1.56,0.,f.room.w==3.);
    let floor_d=min((origin.y+level)/max(-rd.y,0.001),75.);
    let top_d=select(75.,clamp((4.86-origin.y)/max(rd.y,0.001),0.,75.),rd.y>0.);
    let dist=min(floor_d,top_d);
    let blue=vec3f(0.0003,0.042,0.169);
    let glow=smoothstep(-0.43,0.69,rd.y);
    let lit=exp(-3.8*(1.-dot(rd,normalize(SUN))));
    let fog=blue+vec3f(0.009,0.182,0.266)*glow+vec3f(0.061,0.285,0.26)*lit;
    var c=fog;
    if rd.y>0.0 {
        let ceiling=surface(rd,origin.xz+rd.xz*top_d,top_d);
        c=mix(c,ceiling,1.-smoothstep(4.,17.,top_d));
    }
    c=mix(c,vec3f(0.002,0.05,0.146),ridge(rd,32.,5.1,1.12)*0.38);
    c=mix(c,vec3f(0.0009,0.024,0.1),ridge(rd,20.,3.56,0.41)*0.49);
    c=mix(c,vec3f(0.0004,0.017,0.065),ridge(rd,12.,1.8,0.13)*0.54);
    if rd.y<0.0 {
        let ground=bed(origin.xz+rd.xz*floor_d,floor_d);
        let clarity=(1.-smoothstep(3.,18.,floor_d));
        c=mix(c,ground,clarity);
    }
    let scatter=shafts(rd,dist);
    c+=vec3f(0.17,0.52,0.49)*scatter + vec3f(0.54,0.94,0.88)*sq(scatter);
    let twilight=vec3f(0.0025,0.004,0.029)*sin(PI*day);
    c*=mix(vec3f(0.049,0.05,0.122),vec3f(1.),day*day);
    if rd.y<0. && floor_d<18. {
        let q=origin.xz+rd.xz*floor_d;
        let uv=0.5+q/24.;
        if max(abs(q.x),abs(q.y))<12. {
            let light=textureSampleLevel(reflected,wrap,uv,0.).rgb;
            let sand=smoothstep(0.13,0.4,-rd.y)*(1.-smoothstep(10.,11.6,length(q)));
            let shift=length(light);
            let mottle=smoothstep(0.04,0.78,fbm(q*4.32));
            let weave=0.59+0.41*min(1.,lightmap(q*0.098));
            c+=light*sand*(1.-0.74*day)*(0.13+0.44*mottle)*weave/(1.+13.*shift);
        }
        if f.room.w==3. {
            let offset=q-f.person.xz;
            c*=1.-0.67*f.feet[0].w*exp(-4.6*dot(offset,offset));
            c+=footsteps(q);
            c*=contact(q);
        } else if f.lens.w==0. {
            // On a projector the ripples must meet the *real* floor y=0,
            // not the virtual bed 1.56 m below it. Include the wall return.
            let p=origin.xz-rd.xz*(origin.y/rd.y);
            c+=footsteps(p)*(0.46-0.22*day);
        }
    }
    return vec4f(c+twilight+vec3f(0.00054,0.0011,0.003),1.);
}
