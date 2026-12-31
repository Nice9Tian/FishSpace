// Forward-project a lattice of sunlight through the slope field of travelling
// waves. Integer wave vectors close the tile; the guard band catches folds.
@vertex fn vs(@builtin(vertex_index) id:u32) -> Plane {
    let p = vec2f(f32(id%513u),f32(id/513u))*1.2/512.-0.1;
    var slope = vec2f(0.);
    for (var i=0;i<26;i++) {
        let n = f32(i);
        let phi = n*2.39996 + 1.15;
        let k = round(vec2f(sin(phi),cos(phi))*(4.+n*0.83));
        let rate = 0.58*sqrt(length(k));
        let phase = TAU*dot(p,k) + 3.66*n - f.eye.w*rate;
        slope += normalize(k)*(sin(phase)-0.084*sin(phase*2.))*(0.277/(TAU*length(k)));
    }
    return Plane(vec4f((p+slope)*vec2f(2,-2)+vec2f(-1,1),0.,1.),p*1536.);
}

@fragment fn fs(in:Plane)->@location(0) vec4f {
    // Reciprocal compressed area. Overlapping refracted triangles add light.
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    let energy = abs(dx.x*dy.y-dx.y*dy.x);
    return vec4f(energy/(1.+energy*0.047),0.,0.,1.);
}
