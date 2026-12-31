// Each swimmer sheds a small constellation of dinoflagellates. These bloom
// once, drift up and vanish; the finger and the released current do the same.
struct History {tint:vec4f, knots:array<vec4f,32>}
@group(0) @binding(1) var<storage,read> traces:array<History>;
struct Dust {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
    @location(1) color:vec3f,
}
@vertex fn vs(@builtin(vertex_index) v:u32,@builtin(instance_index) id:u32)->Dust {
    let hand=id<640u;
    let row=select(1u+(id-640u)/88u,0u,hand);
    let tint=traces[row].tint;
    let seed=vec2f(f32(select((id-640u)%88u,id,hand)),tint.w*76.);
    let t=f.eye.w;
    let life=fract(t+hash(seed));
    let age=30.*life+1.-fract(round(t*120.)*0.25);
    let knot=min(u32(age),30u);
    let here=traces[row].knots[knot];
    let prev=traces[row].knots[knot+1u];
    var p=mix(here.xyz,prev.xyz,fract(age));
    let direction=vec3f(hash(seed+0.34),hash(seed+0.78),hash(seed+0.96))-0.5;
    let radius=select(0.024,0.069,hand);
    p+=direction*(radius+life*0.27)+life*vec3f(0.047*sin(t+p.z),0.051,0.034*cos(t+p.x));
    let d=length(p-f.eye.xyz);
    let flicker=0.54+0.46*sin(18.*life+33.*hash(seed-0.16));
    let size=hash(seed+0.48);
    let dust=0.00082+0.0034*pow(size,3.);
    var r=select(dust,dust*2.6,hand);
    var glow=select(0.47,0.92,hand)*flicker;
    if size<0.18 {
        r=select(0.027,0.11,hand);
        glow=select(0.019,0.012,hand);
    }
    var pos=project(p,p,v>=6u);
    let v2=quad(v%6u);
    let width=max(r,1.68*pos.w*f.front.w/f.lens.y);
    let offset=v2*width/vec2f(f.right.w,1.)/f.front.w;
    // Wrap the *whole billboard*, not only its centre, at ±π.
    pos=vec4f(pos.xy+offset,pos.zw);
    let fade=select(smoothstep(0.41,1.15,d),smoothstep(2.4,4.1,d)*smoothstep(0.,0.19,p.y),f.room.w==3.);
    let a=fade*(1.-smoothstep(0.02,0.99,life))*smoothstep(0.,0.049,life);
    let e=min(here.w,prev.w)*a*glow*sq(r/width);
    return Dust(pos,v2,tint.xyz*e);
}
@fragment fn fs(i:Dust)->@location(0) vec4f {
    return vec4f(i.color*exp(-4.9*dot(i.uv,i.uv)),0.);
}
