//! Manual QA against a real drum stem; every test here is `#[ignore]`d and reads `DRUM_QA`.
//!
//! `DRUM_QA=/path/drums.wav DRUM_QA_OUT=/dir cargo test --lib drums::qa -- --ignored --nocapture`
use super::{
    detect::detect,
    envelope::{Band, Envelope, HOP},
    kit, midi,
    model::{Blend, Detection, Hit, Pad, Session, SESSION_VERSION},
    render::render,
    sample::Sample,
};

const WIDTH: usize = 1600;
const LANE_HEIGHT: usize = 90;
const PAD_COLORS: [[u8; 3]; 4] = [
    [255, 90, 60],
    [250, 220, 70],
    [90, 230, 120],
    [220, 120, 255],
];

/// Load the stereo float stem that `DRUM_QA` points to.
fn load_stem() -> Sample {
    let input = std::env::var("DRUM_QA").expect("DRUM_QA points to a 44.1 kHz float drum stem");
    let mut reader = hound::WavReader::open(input).unwrap();
    let rate = reader.spec().sample_rate;
    let values: Vec<f32> = reader.samples::<f32>().map(Result::unwrap).collect();
    Sample {
        rate,
        frames: values.as_chunks::<2>().0.to_vec(),
    }
}

fn mono(stem: &Sample) -> Vec<f32> {
    stem.frames
        .iter()
        .map(|[left, right]| 0.5 * (left + right))
        .collect()
}

fn seconds_from_env(name: &str, fallback: f64) -> f64 {
    std::env::var(name).map_or(fallback, |value| value.parse().unwrap())
}

/// Print hit counts, mean velocity and gap quantiles per pad, then write renders and MIDI.
#[test]
#[ignore]
fn real_drum_stem() {
    let stem = load_stem();
    let started = std::time::Instant::now();
    let hits = detect(&mono(&stem), stem.rate, &Detection::default());
    eprintln!("detected {} hits in {:?}", hits.len(), started.elapsed());
    for pad in Pad::ALL {
        report_lane(pad, &hits, stem.rate);
    }
    if let Ok(out) = std::env::var("DRUM_QA_OUT") {
        write_renders(&out, &stem, &hits);
        std::fs::write(
            format!("{out}/drums.mid"),
            midi::export(&hits, stem.rate).unwrap(),
        )
        .unwrap();
    }
}

fn report_lane(pad: Pad, hits: &[Hit], rate: u32) {
    let lane: Vec<_> = hits.iter().filter(|hit| hit.pad == pad).collect();
    let mean = lane.iter().map(|hit| hit.velocity).sum::<f32>() / lane.len().max(1) as f32;
    let mut gaps: Vec<u64> = lane
        .windows(2)
        .map(|pair| (pair[1].frame - pair[0].frame) * 1000 / u64::from(rate))
        .collect();
    gaps.sort_unstable();
    let quantile = |share: f64| {
        gaps.get((gaps.len() as f64 * share) as usize)
            .copied()
            .unwrap_or(0)
    };
    eprintln!(
        "{pad:?}: {} hits, mean velocity {mean:.2}, gap ms p10/p50/p90 {}/{}/{}",
        lane.len(),
        quantile(0.1),
        quantile(0.5),
        quantile(0.9)
    );
}

/// Render the first factory kit as `replace.wav` and, mixed over the stem, as `layer.wav`.
fn write_renders(out: &str, stem: &Sample, hits: &[Hit]) {
    let kit = kit::builtin_kits().remove(0);
    let samples = kit::load(std::path::Path::new("."), &kit).unwrap();
    for (name, blend) in [("replace", Blend::Replace), ("layer", Blend::Layer)] {
        let session = Session {
            version: SESSION_VERSION,
            source_role: "drums".into(),
            blend,
            detection: Detection::default(),
            hits: hits.to_vec(),
            kit: kit.clone(),
            offset_ms: 0.0,
            output_db: -6.0,
        };
        let drums = render(&session, &samples, 0..stem.frames.len() as u64, stem.rate);
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: stem.rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(format!("{out}/{name}.wav"), spec).unwrap();
        for (frame, original) in drums.iter().zip(&stem.frames) {
            let under = if blend == Blend::Layer {
                *original
            } else {
                [0.0; 2]
            };
            writer.write_sample(frame[0] + under[0]).unwrap();
            writer.write_sample(frame[1] + under[1]).unwrap();
        }
        writer.finalize().unwrap();
    }
}

/// Write `picture.ppm`: the three detection bands and a velocity lane for `DRUM_QA_SPAN`
/// seconds (default 8) from `DRUM_QA_AT` (default 20); convert with `sips -s format png`.
#[test]
#[ignore]
fn real_drum_stem_picture() {
    let out = std::env::var("DRUM_QA_OUT").unwrap();
    let stem = load_stem();
    let mono = mono(&stem);
    let rate = f64::from(stem.rate);
    let first = (seconds_from_env("DRUM_QA_AT", 20.0) * rate) as usize;
    let span = (seconds_from_env("DRUM_QA_SPAN", 8.0) * rate) as usize;
    let mut pixels = vec![[16u8, 18, 24]; WIDTH * LANE_HEIGHT * 4];
    for (row, (center_hz, q)) in [(65.0, 0.9), (1800.0, 0.7), (10_000.0, 0.9)]
        .into_iter()
        .enumerate()
    {
        let band = Envelope::measure(
            &mono,
            &Band {
                center_hz,
                q,
                window_ms: 3.0,
            },
            stem.rate,
        );
        draw_band(&mut pixels, row, &band, first, span);
    }
    for hit in detect(&mono, stem.rate, &Detection::default()) {
        draw_hit(&mut pixels, &hit, first, span);
    }
    let mut ppm = format!("P6 {WIDTH} {} 255\n", LANE_HEIGHT * 4).into_bytes();
    ppm.extend(pixels.into_iter().flatten());
    std::fs::write(format!("{out}/picture.ppm"), ppm).unwrap();
}

/// Draw a band's level from -60 to 0 dBFS as bars rising from the bottom of `row`.
fn draw_band(pixels: &mut [[u8; 3]], row: usize, band: &Envelope, first: usize, span: usize) {
    for x in 0..WIDTH {
        let db = band
            .db
            .get((first + x * span / WIDTH) / HOP)
            .copied()
            .unwrap_or(-120.0);
        let bar = (((db + 60.0) / 60.0).clamp(0.0, 1.0) * LANE_HEIGHT as f32) as usize;
        for y in 0..bar {
            pixels[(row * LANE_HEIGHT + LANE_HEIGHT - 1 - y) * WIDTH + x] = [90, 140, 200];
        }
    }
}

/// Mark a hit on top of its band and draw its velocity in the bottom lane.
fn draw_hit(pixels: &mut [[u8; 3]], hit: &Hit, first: usize, span: usize) {
    let frame = hit.frame as usize;
    if frame < first || frame >= first + span {
        return;
    }
    let x = ((frame - first) * WIDTH / span).min(WIDTH - 3);
    let row = hit.pad.index().min(2);
    let color = PAD_COLORS[hit.pad.index()];
    let bar = (hit.velocity * LANE_HEIGHT as f32) as usize;
    for column in x..x + 3 {
        for y in 0..LANE_HEIGHT / 4 {
            pixels[(row * LANE_HEIGHT + y) * WIDTH + column] = color;
        }
        for y in 0..bar {
            pixels[(4 * LANE_HEIGHT - 1 - y) * WIDTH + column] = color;
        }
    }
}
