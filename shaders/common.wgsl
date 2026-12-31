// In metres. The same functions describe projector rays and mesh projection.
struct Frame {
    eye: vec4f,       // xyz, time
    front: vec4f,     // forward, tan(vertical field/2)
    right: vec4f,     // right, aspect
    up: vec4f,        // up, daylight
    room: vec4f,      // radius, height, eye height, projection
    lens: vec4f,      // scene pixels, focus distance, aperture
    person: vec4f,    // pelvis, orbit
    hand: vec4f,      // leading hand, influence
    feet: array<vec4f,2>, // xyz, present
    steps: array<vec4f,4>, // xz, age, intensity
}
@group(0) @binding(0) var<uniform> f: Frame;
const PI = 3.14159265359;
const TAU = 6.28318530718;
const NEAR = 0.04;
const SUN = vec3f(-0.32,0.72,-0.616);

fn ray(uv:vec2f) -> vec3f {
    if f.room.w == 2. {
        let a = (uv.x-0.5)*TAU;
        return normalize(vec3f(sin(a),((1.-uv.y)*f.room.y-f.room.z)/f.room.x,-cos(a)));
    }
    let p = (uv-0.5)*vec2f(2.*f.right.w,-2.)*f.front.w;
    return normalize(f.front.xyz + f.right.xyz*p.x + f.up.xyz*p.y);
}

// Unwrap each primitive about its own centre before clipping. A second
// instance, shifted one circumference, catches the part crossing the seam.
fn project(p:vec3f, anchor:vec3f, second:bool) -> vec4f {
    let d = p-f.eye.xyz;
    if f.room.w == 2. {
        let axis = anchor-f.eye.xyz;
        let base = atan2(axis.x,-axis.z)/PI;
        let angle = atan2(d.x,-d.z)/PI;
        var x = angle+2.*round((base-angle)*0.5);
        if second { x -= select(-2.,2.,base>0.); }
        let w = length(d.xz);
        let y = 2.*(d.y*f.room.x + f.room.z*w)/f.room.y-w;
        return vec4f(x*w,y,w-NEAR,w);
    }
    let w = dot(d,f.front.xyz);
    let xy = vec2f(dot(d,f.right.xyz)/f.right.w,dot(d,f.up.xyz))/f.front.w;
    return vec4f(xy,w-NEAR,w);
}

fn hash(p:vec2f) -> f32 {
    var r = fract(p.xyx*vec3f(0.1031,0.1030,0.0973));
    r += dot(r,r.yzx + 33.33);
    // Fused operations can undershoot zero by an ulp of the product.
    // A negative seed followed by pow can poison the entire bloom pyramid.
    return saturate(fract((r.x+r.y)*r.z));
}
fn noise(p:vec2f) -> f32 {
    let i = floor(p);
    var s = fract(p);
    s = s*s*(3.-2.*s);
    return saturate(mix(mix(hash(i),hash(i+vec2f(1,0)),s.x),mix(hash(i+vec2f(0,1)),hash(i+1.),s.x),s.y));
}
fn fbm(p:vec2f) -> f32 {
    let r = mat2x2f(1.62,1.26,-1.26,1.62);
    var u = p;
    var v = 0.;
    var a = 0.54;
    for(var i=0; i<5; i++) {
        v += a*noise(u);
        u = r*u+3.71;
        a *= 0.48;
    }
    return v;
}
fn sq(x:f32)->f32 {return x*x;}
fn quad(id:u32)->vec2f {
    return array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),vec2f(-1,-1),vec2f(1,1),vec2f(-1,1))[id];
}
struct Plane {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
}
fn triangle(id:u32) -> Plane {
    let v=vec2f(f32((id<<1u)&2u),f32(id&2u));
    return Plane(vec4f(v*vec2f(2,-2)+vec2f(-1,1),1.,1.),v);
}

// A broad sun cone broken into soft fans, with finer moving shafts inside.
fn shafts(rd:vec3f,dist:f32)->f32 {
    let t = f.eye.w;
    let sun = normalize(SUN);
    let u = normalize(cross(vec3f(0,1,0),sun));
    let v = cross(sun,u);
    let a = normalize(vec2f(dot(rd,u)+0.00001,dot(rd,v)));
    let curtain = noise(a*4.+3.+t*0.047);
    let streak = fbm(a*14.+0.25*cos(0.31*t)+t*vec2f(0.12,0.13));
    let detail = noise(a*143.+0.8*sin(t*0.28)+t*0.22);
    let collimation = exp(-2.45*(1.-dot(rd,sun)));
    let flux = (0.06+smoothstep(0.1,1.,streak)) * (0.77+detail*0.23);
    let shadow=0.76+0.36*noise(rd.xz*4.6-t*0.038);
    return shadow*flux*(0.217+0.72*curtain)*collimation*(1.-exp(-0.23*dist));
}

// Local occlusion at each planted heel. Not baked into either projector.
fn contact(q:vec2f)->f32 {
    var result=1.;
    for (var i=0;i<2;i++) {
        let foot=f.feet[i];
        let d=q-foot.xz+vec2f(0.,0.061);
        let down=1.-smoothstep(0.04,0.17,foot.y);
        let shadow=d/vec2f(0.076,0.176);
        result*=1.-0.93*foot.w*down*exp(-dot(shadow,shadow));
    }
    return result;
}
