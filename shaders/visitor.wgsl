struct Guest {
    @builtin(position) pos:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec4f,
    @location(2) @interpolate(flat) cloth:f32,
}
@vertex fn vs(@location(0) p:vec4f,@location(1) n:vec4f)->Guest {
    return Guest(project(p.xyz,f.person.xyz,false),p.xyz,n,p.w);
}

@fragment fn fs(i:Guest)->@location(0) vec4f {
    let p=i.world;
    let m=i.cloth;
    let y=i.normal.w;
    let n=normalize(i.normal.xyz);
    let v=normalize(f.eye.xyz-p);
    let rim=pow(1.-min(1.,abs(dot(n,v))),2.3);
    let shade=max(0.,dot(n,SUN));
    let cove=0.5+0.5*n.x;
    let q=p-f.person.xyz;
    let a=atan2(q.z,q.x);
    let skirt=sin(a*12.);
    let day=f.up.w;
    let light=vec3f(0.25,0.81,1.);
    let gold=vec3f(1.,0.49,0.16);
    let base=vec3f(0.002,0.004,0.015);
    var c=base+light*(0.012+0.19*shade)+vec3f(0.013,0.004,0.074)*cove;
    if m==1. {
        let trim=y+0.021*cos(6.*a)+0.007*sin(18.*a);
        let star=pow(hash(floor(vec2f(a*55.,y*170.))),22.);
        c*=0.77+skirt*0.21;
        c+=mix(vec3f(0.03,0.24,0.42),light,y)*(0.26+0.08*skirt)*smoothstep(0.49,1.,y);
        c+=gold*(0.43*smoothstep(0.991,1.,y)+0.39*exp(-sq((trim-0.93)*151.)));
        c+=light*star*0.19*smoothstep(0.66,0.94,y);
        if y>0.435 && y<0.514 {c=base+gold*0.047;}
    }
    if m==1.5 {
        c+=light*0.21*smoothstep(0.32,1.,y);
        c+=gold*(0.19*exp(-sq((y-0.83)*95.))+0.27*exp(-sq((y-0.886)*60.)));
    }
    if m==0. {c+=(gold*0.34+vec3f(0.45,0.69,0.85)*0.14)*(0.37+0.64*max(0.,dot(n,vec3f(0.27,0.49,0.77))));}
    if m>=2. {c*=0.128;}
    if m==3. { c+=vec3f(0.037,0.055,0.083)*exp(-sq((n.z+0.37*n.x-0.83)*13.))*0.33; }
    if m==4. { c=gold*(0.19+0.59*pow(1.-y,2.)); }
    let gleam=mix(light,gold,0.53*cove);
    c+=gleam*rim*(0.22+0.57*shade);
    let aura=exp(-7.2*distance(f.hand.xyz,p))*f.hand.w;
    c+=aura*gold*0.51;
    return vec4f(c*(0.85+0.23*day),1.);
}
