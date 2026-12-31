@group(0) @binding(1) var scene:texture_2d<f32>;
@group(0) @binding(2) var linear:sampler;
@group(0) @binding(3) var depth:texture_depth_2d;
@group(0) @binding(4) var b1:texture_2d<f32>;
@group(0) @binding(5) var b2:texture_2d<f32>;
@group(0) @binding(6) var b3:texture_2d<f32>;
@group(0) @binding(7) var b4:texture_2d<f32>;
@group(0) @binding(8) var b5:texture_2d<f32>;
@group(0) @binding(9) var b6:texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) id:u32)->Plane {return triangle(id);}

fn tent(tex:texture_2d<f32>,uv:vec2f)->vec3f {
    let step=0.74/vec2f(textureDimensions(tex));
    let a=textureSampleLevel(tex,linear,uv+step,0.).rgb;
    let b=textureSampleLevel(tex,linear,uv-step,0.).rgb;
    let d=step*vec2f(1,-1);
    return (a+b+textureSampleLevel(tex,linear,uv+d,0.).rgb+textureSampleLevel(tex,linear,uv-d,0.).rgb)*0.25;
}

fn coc(uv:vec2f)->f32 {
    let z=textureLoad(depth,vec2i(uv*f.lens.xy),0);
    return min(1.,abs(1.-f.lens.z*(1.-z)/NEAR));
}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    let uv=in.uv;
    let p=2.*uv-1.;
    var c=textureSampleLevel(scene,linear,uv,0.).rgb;
    if f.lens.w>0. {
        let blur=smoothstep(0.1,0.9,coc(uv));
        var weight=1.;
        for (var i=0; i<32; i++) {
            let a=f32(i)*2.39996+hash(in.pos.xy)*TAU;
            let q=uv+sqrt((f32(i)+0.5)/32.)*vec2f(cos(a)/f.right.w,sin(a))*blur*f.lens.w;
            let w=1.-smoothstep(0.12,0.34,abs(coc(uv)-coc(q)));
            c+=textureSampleLevel(scene,linear,q,0.).rgb*w;
            weight+=w;
        }
        c/=weight;
    }
    let haze=tent(b1,uv)*0.15+tent(b2,uv)*0.22+tent(b3,uv)*0.22
           +tent(b4,uv)*0.18+tent(b5,uv)*0.14+tent(b6,uv)*0.09;
    c+=haze*mix(0.62,0.18,f.up.w);
    if f.room.w==0. || f.room.w>=3. {c*=1.-0.28*smoothstep(0.22,1.75,dot(p,p));}
    let film=c*(2.51*c+0.05)/(c*(2.43*c+0.59)+0.14);
    let grain=(hash(in.pos.xy)-0.5)*0.009;
    var rgb=pow(clamp(film,vec3f(0.),vec3f(1.)),vec3f(1./2.2))+grain;
    if f.room.w==1. {rgb*=1.-smoothstep(1.-1.8/f.lens.y,1.,length(p));}
    return vec4f(rgb,1.);
}
