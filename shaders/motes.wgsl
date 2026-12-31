struct Mote {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
    @location(1) tint:vec3f,
}

@vertex fn vs(@builtin(vertex_index) id:u32,@builtin(instance_index) index:u32) -> Mote {
    let i=f32(index);
    let seed=vec2f(i,0.12);
    let s=hash(seed);
    let size=hash(seed+4.27);
    let t=f.eye.w;
    var p=vec3f(hash(seed+0.75),hash(seed+2.4),hash(seed+9.8));
    p = (p-0.5)*vec3f(21.,7.,21.)+vec3f(0.,1.7,0.);
    let a=p.z+p.y*0.88+t*0.37;
    p += vec3f(0.36*sin(a)+0.91*sin(t*0.037),0.23*sin(a+p.x),0.24*cos(a));
    let d=length(p-f.eye.xyz);
    var centre=project(p,p,false);
    let v=quad(id%6u);
    if id>=6u {centre.x-=select(-2.,2.,centre.x>0.)*centre.w;}
    let r=0.0019+0.0094*pow(size,7.);
    let focus=abs(d-f.lens.z)*f.lens.w;
    let blur=0.005*(1.-smoothstep(0.,1.9,d))+focus;
    let ratio=select(1.,0.72,f.room.w==2.);
    let radius=max(1.4*centre.w/f.lens.y,r+blur);
    centre=vec4f(centre.xy+v*radius*ratio/vec2f(f.right.w,1.)/f.front.w,centre.zw);
    let e=smoothstep(0.22,0.72,d)*(1.-smoothstep(4.,11.,d))*smoothstep(-1.58,-0.88,p.y);
    let pulse=sq(0.5+0.5*sin(t*(0.4+s)+i*19.));
    let tint=mix(vec3f(0.08,0.54,1.),vec3f(0.98,0.68,0.29),smoothstep(0.8,1.,s));
    return Mote(centre,v,tint*(0.21+pulse)*e*sq(r/radius)*3.6);
}

@fragment fn fs(m:Mote)->@location(0) vec4f {
    let d2=dot(m.uv,m.uv);
    return vec4f(m.tint*(exp(-7.*d2)+0.12*exp(-3.*d2)),0.);
}
