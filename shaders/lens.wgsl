// Only in the macro view. Expose a softer background plate first; transparent
// fins on the focal swimmer must not punch sharp holes in a blurred school.
@group(0) @binding(1) var plate:texture_2d<f32>;
@group(0) @binding(2) var linear:sampler;
@group(0) @binding(3) var depth:texture_depth_2d;
@vertex fn vs(@builtin(vertex_index) id:u32)->Plane {return triangle(id);}

fn circle_of_confusion(uv:vec2f)->f32 {
    let size=vec2f(textureDimensions(depth));
    let z=textureLoad(depth,vec2i(clamp(uv*size,vec2f(0.),size-1.)),0);
    return smoothstep(0.01,0.92,abs(1.-f.lens.z*(1.-z)/NEAR));
}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    let uv=in.uv;
    let blur=circle_of_confusion(uv);
    // Golden-angle, stationary pupil. A moving highlight should broaden,
    // rather than acquire a halo of individual bright pixels.
    let disc=vec2f(1./f.right.w,1.)*f.lens.w*(0.48+0.52*blur);
    let rotor=mat2x2f(-0.737369,0.67549,-0.67549,-0.737369);
    var r=vec2f(1.,0.);
    var weight=0.;
    var c=vec3f(0.);
    for (var i=0; i<64; i++) {
        let x=(f32(i)+0.5)/64.;
        let q=uv+disc*r*sqrt(x);
        let k=circle_of_confusion(q);
        let w=(1.-0.58*smoothstep(0.37,0.96,blur-k))*(1.-0.76*x);
        c+=textureSampleLevel(plate,linear,q,0.).rgb*w;
        weight+=w;
        r=rotor*r;
    }
    return vec4f(c/max(weight,0.001),1.);
}
