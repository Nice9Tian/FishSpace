// A world-space irradiance atlas of just the sand bed. Add the anisotropic
// footprints of all swimmers, widening and dimming with height above it.
struct Pool {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
    @location(1) color:vec3f,
}
@vertex fn vs(@builtin(vertex_index) id:u32,@location(0) centre:vec4f,@location(1) axis:vec4f,@location(2) tint:vec4f)->Pool {
    let h=centre.y+select(1.56,0.,f.room.w==3.);
    let d=max(0.27,h);
    let uv=quad(id);
    let x=normalize(axis.xz);
    let y=vec2f(x.y,-x.x);
    let length=centre.w;
    let major=length*1.7+0.49*d;
    let minor=length*0.75+0.49*d;
    let p=centre.xz+x*(major*uv.x-0.067*length)+y*minor*uv.y;
    let a=axis.w*smoothstep(-0.09,0.31,h)*sq(length)/(major*minor);
    return Pool(vec4f(p*vec2f(1,-1)/12.,0.,1.),uv,tint.xyz*a*(0.036+0.042*tint.w));
}
@fragment fn fs(i:Pool)->@location(0) vec4f {
    return vec4f(i.color*exp(-5.7*dot(i.uv,i.uv)),0.);
}
