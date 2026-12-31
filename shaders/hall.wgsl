// A second eye, physically inside the circular installation. Trace the actual
// pair of projector textures, including the back wrap. Never render extra fish.
@group(0) @binding(1) var disk:texture_2d<f32>;
@group(0) @binding(2) var band:texture_2d<f32>;
@group(0) @binding(3) var linear:sampler;
@vertex fn vs(@builtin(vertex_index) id:u32)->Plane {return triangle(id);}

// Decode the fitted display curve of the masters into scene-linear radiance.
fn emission(screen:texture_2d<f32>,uv:vec2f)->vec3f {
    let rgb=textureSampleLevel(screen,linear,uv,0.).rgb;
    let x=min(vec3f(0.98),pow(rgb,vec3f(2.2)));
    let a=2.51-2.43*x;
    let b=0.05-0.59*x;
    return (sqrt(b*b+0.56*a*x)-b)/(2.*a);
}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    let dir=ray(in.uv);
    let r=f.room.x;
    let h=f.room.y;
    let eye=f.eye.xyz;
    let a=dot(dir.xz,dir.xz);
    let b=dot(dir.xz,eye.xz);
    let d=(sqrt(b*b+a*(r*r-dot(eye.xz,eye.xz)))-b)/max(a,0.00001);
    let wall=eye+dir*d;
    let azimuth=atan2(wall.x,-wall.z)/TAU+0.5;
    let indirect=mix(vec3f(0.003,0.008,0.024),vec3f(0.014,0.08,0.17),f.up.w);
    var c=vec3f(0.);
    if wall.y<0. {
        let p=eye.xz-dir.xz*eye.y/dir.y;
        let uv=0.5+0.5*p/r;
        let guest=p-f.person.xz;
        let shadow=length(guest/vec2f(0.26,0.47));
        let falloff=1.-smoothstep(0.1,0.9,-dir.y);
        var spill=vec3f(0.);
        let dust=noise(p*117.);
        for (var i=0; i<12; i++) {
            let s=f32(i);
            let a0=s*2.4;
            let reflected=vec2f(azimuth,1.+wall.y/h);
            let rough=0.008+0.004*abs(wall.y);
            let offset=rough*sqrt(s)*vec2f(0.19*cos(a0),sin(a0));
            spill+=emission(band,reflected+offset);
        }
        c=emission(disk,uv)*(0.79+0.04*dust);
        c+=spill/12.*falloff*(1.-smoothstep(h*0.7,h,-wall.y))*0.135;
        c*=contact(p)*(1.-0.74*f.feet[0].w*exp(-shadow*shadow));
        c*=smoothstep(0.,0.033,r-length(p));
    } else if wall.y<h {
        let uv=vec2f(azimuth,1.-wall.y/h);
        c=emission(band,uv);
        c*=smoothstep(0.,0.033,wall.y)*smoothstep(0.,0.025,h-wall.y);
    } else {
        let p=eye.xz+dir.xz*(h-eye.y)/dir.y;
        let lip=r-length(p);
        let trim=exp(-sq((lip-0.123)*136.));
        let groove=0.5+0.5*sin(197.*atan2(p.x,p.y));
        c=indirect*(0.12+0.3*groove)*exp(-1.66*lip);
        c+=indirect*(0.06+0.58*exp(-28.*lip)+trim*1.75);
    }
    return vec4f(c+indirect*0.046,1.);
}
