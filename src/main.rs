use anyhow::{Context, Result, ensure};
use clap::Parser;
use fishspace::{
    render::{Renderer, View},
    sim::{Performance, World},
};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::Instant,
};

#[derive(Parser)]
#[command(
    about = "FishSpace / headless underwater performance. Output .png for a still, .mp4 for a film."
)]
struct Args {
    output: PathBuf,
    #[arg(long,value_enum,default_value_t=View::Eye)]
    view: View,
    /// Simulation time of the first frame in seconds
    #[arg(long, default_value_t = 0.)]
    time: f64,
    /// End of film in seconds, exclusive
    #[arg(long,default_value_t=Performance::SECONDS as f64)]
    end: f64,
    #[arg(long,default_value_t=30,value_parser=clap::value_parser!(u32).range(1..=120))]
    fps: u32,
    #[arg(long, default_value_t = 1920)]
    width: u32,
    /// Defaults to 16:9, square on the disk, 5:1 on the wall
    #[arg(long)]
    height: Option<u32>,
    /// Internal supersampling factor per dimension (1 or 2)
    #[arg(long, default_value_t = 1)]
    scale: u32,
    /// Index of portrait swimmer
    #[arg(long, default_value_t = 0)]
    subject: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let w = args.width;
    let h = args.height.unwrap_or_else(|| match args.view {
        View::Floor => w,
        View::Wall => w / 5,
        _ => w / 16 * 9,
    });
    ensure!(
        args.time.is_finite() && (0.0..=3600.).contains(&args.time),
        "invalid start time"
    );
    let ext = args.output.extension().and_then(|s| s.to_str());
    ensure!(
        matches!(ext, Some("mp4" | "png")),
        "expected a .png or .mp4 output"
    );
    let film = ext == Some("mp4");
    if film {
        ensure!(
            args.end > args.time && args.end <= 3600.,
            "invalid end time"
        );
        ensure!(
            w.is_multiple_of(2) && h.is_multiple_of(2),
            "H.264 needs even dimensions"
        );
    }
    let mut renderer = Renderer::new()?;
    let screen = renderer.screen(args.view, w, h, args.scale)?;
    let mut world = World::default();
    let mut sample = |n: u32| -> Result<Vec<u8>> {
        world.advance(args.time + n as f64 / args.fps as f64, &mut Performance);
        renderer.draw(&world, &screen, args.subject)?;
        renderer.rgba(&screen)
    };
    let start = Instant::now();
    if film {
        let frames = ((args.end - args.time) * args.fps as f64).round() as u32;
        ensure!(frames > 0, "no frames to render");
        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                &format!("{w}x{h}"),
                "-r",
                &args.fps.to_string(),
                "-i",
                "pipe:0",
                "-an",
                "-c:v",
                "libx264",
                "-threads",
                "6",
                "-preset",
                "fast",
                "-crf",
                "15",
                "-pix_fmt",
                "yuv420p",
                "-vf",
                "scale=out_color_matrix=bt709",
                "-colorspace",
                "bt709",
                "-color_primaries",
                "bt709",
                "-color_trc",
                "bt709",
                "-movflags",
                "+faststart",
            ])
            .arg(&args.output)
            .stdin(Stdio::piped())
            .spawn()
            .context("start ffmpeg")?;
        let mut input = child.stdin.take().context("open ffmpeg pipe")?;
        let render = (0..frames).try_for_each(|n| -> Result<()> {
            input.write_all(&sample(n)?)?;
            if n % args.fps == 0 {
                eprintln!(
                    "{n}/{frames} · {:.2}s elapsed",
                    start.elapsed().as_secs_f32()
                );
            }
            Ok(())
        });
        drop(input);
        let status = child.wait()?;
        render?;
        ensure!(status.success(), "ffmpeg failed ({status})");
    } else {
        let bytes = sample(0)?;
        let mut out = png::Encoder::new(BufWriter::new(File::create(&args.output)?), w, h);
        out.set_color(png::ColorType::Rgba);
        out.set_compression(png::Compression::Fast);
        let mut file = out.write_header()?;
        file.write_image_data(&bytes)?;
        file.finish()?;
    }
    eprintln!(
        "{} · {:.2}s",
        args.output.display(),
        start.elapsed().as_secs_f32()
    );
    Ok(())
}
