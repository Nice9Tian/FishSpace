@group(0) @binding(1) var source:texture_2d<f32>;
@group(0) @binding(2) var linear:sampler;
@vertex fn vs(@builtin(vertex_index) id:u32)->Plane {return triangle(id);}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    let size=vec2f(textureDimensions(source));
    let r=1.44/size;
    var sum=textureSampleLevel(source,linear,in.uv,0.).rgb*4.;
    for(var i=0; i<8; i++) {
        let a=TAU*f32(i)*0.125;
        sum+=textureSampleLevel(source,linear,in.uv+vec2f(cos(a),sin(a))*r,0.).rgb;
    }
    var c=sum/12.;
    if size.x==f.lens.x {
        let peak=max(max(c.r,c.g),c.b);
        c*=smoothstep(0.08,1.1,peak);
    }
    return vec4f(c,1.);
}
