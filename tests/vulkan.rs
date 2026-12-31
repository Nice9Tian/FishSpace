//! Opt in after reserving GPU memory. Exercise real shaders and readback;
//! parsing WGSL alone can't see a single non-finite pixel poisoning bloom.
use anyhow::Result;
use fishspace::{
    render::{Renderer, View},
    sim::{Performance, World},
};

#[test]
#[ignore = "requires a Vulkan device and a GPU grant on shared hosts"]
fn projector_and_review_frames() -> Result<()> {
    let mut r = Renderer::new()?;
    let mut w = World::default();
    assert!(r.screen(View::Floor, 324, 320, 1).is_err());
    assert!(r.screen(View::Eye, u32::MAX, 360, 2).is_err());
    let disk = r.screen(View::Floor, 1024, 1024, 1)?;
    let wall = r.screen(View::Wall, 3200, 640, 1)?;
    let eye = r.screen(View::Eye, 673, 378, 2)?;
    let hall = r.screen(View::Hall, 672, 378, 1)?;
    let stage = r.screen(View::Stage, 1248, 702, 2)?;
    let close = r.screen(View::Portrait, 640, 360, 2)?;
    let mut means = Vec::new();
    for t in [1., 16., 22.5, 44.8, 52.] {
        w.advance(t, &mut Performance);
        for screen in [&eye, &hall, &stage, &close, &wall, &disk] {
            r.draw(&w, screen, 0)?;
            let bytes = r.rgba(screen)?;
            let (x, y) = (
                screen.output.texture().width() as usize,
                screen.output.texture().height() as usize,
            );
            assert_eq!(bytes.len(), 4 * x * y);
            let pixels = bytes.as_chunks::<4>().0.iter();
            let black = pixels
                .clone()
                .filter(|p| p[..3].iter().all(|&c| c < 3))
                .count();
            if x == y {
                assert!((0.21..0.22).contains(&(black as f64 / (x * y) as f64)));
            } else {
                assert!(
                    black < x * y / 1000,
                    "{x}×{y} at t={t} has {black} black pixels"
                );
            }
            let mean = pixels.map(|p| p[1] as u64).sum::<u64>() as f64 / (x * y) as f64;
            if std::ptr::eq(screen, &eye) {
                means.push(mean);
            }
            if std::ptr::eq(screen, &wall) {
                let discontinuity = bytes
                    .chunks_exact(4 * x)
                    .map(|line| line[2].abs_diff(line[4 * x - 2]) as usize)
                    .sum::<usize>();
                assert!(discontinuity < y * 15, "rear seam: {}", discontinuity / y);
            }
        }
    }
    assert!(
        means[0] > means[1] * 1.65 && means[4] > means[3] * 1.65,
        "eye luminance proxy {means:?}"
    );
    Ok(())
}
