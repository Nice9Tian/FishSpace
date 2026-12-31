// A broken collar of distant outcrops outside the swimming volume, with
// fronds rooted in the very same height function as the rock they grow on.
struct Reef {
    @builtin(position) pos:vec4f,
    @location(0) p:vec3f,
    @location(1) albedo:vec3f,
    @location(2) tide:vec2f,
}
fn stone(q:vec2f)->f32 {
    let p=q*vec2f(0.85,1.);
    let n=fbm(p*0.4+127.);
    let dx=normalize(q);
    let sides=smoothstep(0.32,0.84,abs(dx.x+0.052*dx.y));
    let peak=0.43+0.57*smoothstep(0.29,0.76,n);
    let bed=1.-smoothstep(0.94,3.36,abs(length(q)-13.65));
    let mass=0.53+3.8*sides+1.5*smoothstep(0.29,0.91,dx.y);
    let shelf=fbm(p*1.9);
    let basalt=mass*peak+1.17*(shelf-0.5);
    return -1.88+bed*(basalt+0.044*sin(14.9*basalt));
}
fn radial(a:f32)->vec2f {return vec2f(sin(a),-cos(a));}
@vertex fn vs(@builtin(vertex_index) id:u32,@builtin(instance_index) section:u32)->Reef {
    let sector=section/2u;
    let another=(section%2u)==1u;
    let step=TAU/16.;
    let a0=(f32(sector)-0.5)*step;
    let centre=radial(a0+step*0.5)*13.;
    let anchor=vec3f(centre.x,0.,centre.y);
    var q=vec2f(0.);
    var h=0.;
    var stone_color=vec3f(0.0011,0.021,0.067);
    var tide=vec2f(0.);
    if id<10000u {
        let uv=vec2f(f32(id%161u)/160.,f32(id/161u)/48.);
        let a=a0+step*uv.x;
        q=radial(a)*(10.35+uv.y*6.91);
        h=stone(q);
    } else {
        let i=(id-10000u)/18u;
        let v=f32((id-10000u)%18u/2u)*0.125;
        let side=f32(id%2u)*2.-1.;
        let group=vec2f(f32(i/16u),f32(sector));
        let seed=vec2f(f32(i),f32(sector));
        let size=hash(group+3.224);
        let phase=hash(seed+1.29);
        let a=a0+step*hash(group+2.63);
        let u=radial(a);
        let right=vec2f(-u.y,u.x);
        q=u*(12.53+1.8*hash(group+8.31))+0.23*right*(phase-0.5);
        h=stone(q)-0.081;
        let length=(0.35+0.97*size*size)*(0.29+0.72*hash(seed+2.7));
        let sway=f.eye.w*1.19+q.x+1.3*q.y+1.8*phase-v*3.78;
        let lean=sin(sway)*0.102+0.74*(phase-0.41);
        let curl=cos(7.*v+phase*17.)*0.026;
        let offset=v*length*(lean*v+0.16)+curl*v;
        let blade=0.007+0.047*sin(PI*v)*(0.72+0.28*cos(8.*v+sway));
        q+=right*(side*blade+offset);
        h+=v*length*(1.03-0.69*abs(phase-0.5));
        stone_color=vec3f(0.0015,0.038,0.078)*(0.41+0.79*v+0.24*phase);
        tide=vec2f(v,phase);
    }
    let p=vec3f(q.x,h,q.y);
    return Reef(project(p,anchor,another),p,stone_color,tide);
}
@fragment fn fs(in:Reef)->@location(0) vec4f {
    let d=distance(in.p,f.eye.xyz);
    let rd=normalize(in.p-f.eye.xyz);
    let area=cross(dpdy(in.p),dpdx(in.p));
    let n=area*inverseSqrt(max(dot(area,area),1e-18));
    let day=f.up.w;
    let side=dot(n,normalize(SUN));
    let texture=fbm(in.p.xz*3.+in.p.y*1.8);
    let lit=0.218+0.29*smoothstep(-1.,0.91,in.p.y)+0.71*max(side,0.)*texture;
    let sky=vec3f(0.0004,0.042,0.163)+vec3f(0.003,0.119,0.154)*smoothstep(-0.34,0.31,rd.y);
    let haze=smoothstep(4.1,23.,d);
    var c=mix(in.albedo*lit,sky,haze*0.89);
    let scatter=shafts(rd,d);
    c+=vec3f(0.17,0.52,0.49)*scatter+vec3f(0.54,0.94,0.88)*sq(scatter);
    c*=mix(vec3f(0.049,0.05,0.122),vec3f(1.),day*day);
    c+=vec3f(0.0025,0.004,0.029)*sin(PI*day)+vec3f(0.00054,0.0011,0.003);
    let tip=smoothstep(0.88,1.,in.tide.x)*smoothstep(0.71,0.95,in.tide.y);
    let glow=sin(2.1*f.eye.w+17.*in.tide.y+in.p.x);
    c+=vec3f(0.01,0.098,0.137)*tip*(0.51+0.32*glow);
    let alpha=smoothstep(-1.38,-0.32,in.p.y)*(1.-0.21*in.tide.x);
    return vec4f(c,alpha);
}
