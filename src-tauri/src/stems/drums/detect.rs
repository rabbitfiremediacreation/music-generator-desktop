use super::{
    envelope::{Band, Envelope, HOP},
    model::{Detection, Hit, Pad},
};

const REFERENCE_SHARE: f32 = 0.01;
const VELOCITY_RANGE_DB: f32 = 24.0;
const LOUD_SHARE: f32 = 0.1;
const ATTACK_MS: f64 = 30.0;
const OPEN_PROBE_MS: f64 = 90.0;
const OPEN_DECAY_DB: f32 = 16.0;
const ATTACK_SHARE: f32 = 0.3;
const MASK_MS: f64 = 15.0;
const MASK_MARGIN_DB: f32 = 6.0;
const BLEED_ONSET_DB: f32 = 6.0;
const QUIET_FLOOR_DB: f32 = 12.0;
const AUDIBLE_RANGE_DB: f32 = 60.0;
const KICK_SPILL_DB: f32 = 10.0;
const NOISE_GAP_DB: f32 = 20.0;
const HAT_SPILL_DB: f32 = 8.0;
const HAT_OVER_KICK_DB: f32 = 20.0;

#[derive(Clone, Copy)]
enum Lane {
    Kick,
    Snare,
    Hat,
}

/// Band, timing and spectral-balance tuning for one detection lane.
struct Tuning {
    band: Band,
    lookback_ms: f64,
    min_gap_ms: f64,
    sensitivity: Pad,
}

const LANES: [Tuning; 3] = [
    Tuning {
        band: Band {
            center_hz: 65.0,
            q: 0.9,
            window_ms: 10.0,
        },
        lookback_ms: 24.0,
        min_gap_ms: 90.0,
        sensitivity: Pad::Kick,
    },
    Tuning {
        band: Band {
            center_hz: 1800.0,
            q: 0.7,
            window_ms: 5.0,
        },
        lookback_ms: 12.0,
        min_gap_ms: 70.0,
        sensitivity: Pad::Snare,
    },
    Tuning {
        band: Band {
            center_hz: 10_000.0,
            q: 0.9,
            window_ms: 3.0,
        },
        lookback_ms: 24.0,
        min_gap_ms: 45.0,
        sensitivity: Pad::ClosedHat,
    },
];

struct Candidate {
    hop: usize,
    start: usize,
    level: f32,
    velocity: f32,
}

/// The three band envelopes of a drum stem with their loud-hit references.
struct Analysis {
    bands: [Envelope; 3],
    references: [f32; 3],
    audible: f32,
    attack: usize,
}

impl Analysis {
    fn new(mono: &[f32], rate: u32, hops: &impl Fn(f64) -> usize) -> Self {
        let bands = LANES
            .each_ref()
            .map(|lane| Envelope::measure(mono, &lane.band, rate));
        let references = bands
            .each_ref()
            .map(|band| band.percentile(REFERENCE_SHARE));
        Self {
            audible: references.iter().copied().fold(f32::MIN, f32::max) - AUDIBLE_RANGE_DB,
            bands,
            references,
            attack: hops(ATTACK_MS),
        }
    }

    fn peak(&self, lane: Lane, hop: usize) -> f32 {
        self.bands[lane as usize].peak(hop..hop + self.attack)
    }

    /// Lowest attack level a lane accepts: within its sensitivity range of the lane's loud hits.
    fn lowest(&self, lane: Lane, sensitivity: f32) -> f32 {
        let range = QUIET_FLOOR_DB + 0.24 * sensitivity;
        (self.references[lane as usize] - range).max(self.audible)
    }

    /// How far a band climbs within one attack window around `hop`.
    fn onset(&self, lane: Lane, hop: usize) -> f32 {
        let band = &self.bands[lane as usize];
        let (rise, _) = band.rise(hop, self.attack);
        self.peak(lane, hop) - (band.db[hop] - rise)
    }

    /// A neighbouring band only spills a hit into this lane when it has an onset of its own,
    /// so sustained content such as an 808 bass never masks a snare.
    fn spill(&self, lane: Lane, hop: usize) -> f32 {
        if self.onset(lane, hop) >= BLEED_ONSET_DB {
            self.peak(lane, hop)
        } else {
            f32::MIN
        }
    }

    /// Bleed check: a hit must be strong in its own band relative to neighbours that hit too.
    fn dominates(&self, lane: Lane, hop: usize, sensitivity: f32) -> bool {
        let slack = (sensitivity - 50.0) * 0.1;
        let own = self.peak(lane, hop);
        match lane {
            Lane::Kick => {
                own >= self.spill(Lane::Snare, hop) - 3.0 - slack
                    && own >= self.spill(Lane::Hat, hop) - HAT_OVER_KICK_DB - slack
            }
            Lane::Snare => {
                !self.kick_click(own, hop, slack)
                    && own >= self.spill(Lane::Hat, hop) - HAT_SPILL_DB - slack
            }
            Lane::Hat => own >= self.spill(Lane::Snare, hop) - 2.0 - slack,
        }
    }

    /// A kick's click reaches the snare band far below the kick and stays tonal,
    /// while a snare or clap over a kick also brings a noise onset into the hat band.
    fn kick_click(&self, snare: f32, hop: usize, slack: f32) -> bool {
        snare < self.spill(Lane::Kick, hop) - KICK_SPILL_DB - slack
            && self.spill(Lane::Hat, hop) < snare - NOISE_GAP_DB
    }
}

/// Find kick, snare and hi-hat hits in a mono drum stem with sample-accurate onsets.
pub(crate) fn detect(mono: &[f32], rate: u32, detection: &Detection) -> Vec<Hit> {
    let hops = |ms: f64| {
        ((ms / 1000.0 * f64::from(rate)) / HOP as f64)
            .round()
            .max(1.0) as usize
    };
    let analysis = Analysis::new(mono, rate, &hops);
    let onset = |pad: Pad, candidate: &Candidate| Hit {
        pad,
        frame: refine(mono, candidate, hops(10.0)),
        velocity: candidate.velocity,
    };
    let kicks = candidates(&analysis, Lane::Kick, detection, &hops);
    let snares = candidates(&analysis, Lane::Snare, detection, &hops);
    let hats = candidates(&analysis, Lane::Hat, detection, &hops);
    let hats = unmasked_hats(&analysis, hats, &snares, hops(MASK_MS));
    let mut hits: Vec<Hit> = kicks.iter().map(|c| onset(Pad::Kick, c)).collect();
    hits.extend(snares.iter().map(|c| onset(Pad::Snare, c)));
    let hat_band = &analysis.bands[Lane::Hat as usize];
    let open_bias = detection.sensitivity[Pad::OpenHat.index()];
    for (index, candidate) in hats.iter().enumerate() {
        let next = hats.get(index + 1).map_or(usize::MAX, |next| next.hop);
        let open = is_open(
            hat_band,
            candidate.hop,
            next,
            hops(OPEN_PROBE_MS),
            open_bias,
        );
        hits.push(onset(
            if open { Pad::OpenHat } else { Pad::ClosedHat },
            candidate,
        ));
    }
    hits.sort_by_key(|hit| (hit.frame, hit.pad));
    hits
}

/// Rise peaks above the lane threshold that are loud enough and dominate their band.
fn candidates(
    analysis: &Analysis,
    lane: Lane,
    detection: &Detection,
    hops: &impl Fn(f64) -> usize,
) -> Vec<Candidate> {
    let tuning = &LANES[lane as usize];
    let envelope = &analysis.bands[lane as usize];
    let sensitivity = detection.sensitivity[tuning.sensitivity.index()];
    let needed = 14.0 - 0.11 * sensitivity;
    let lowest = analysis.lowest(lane, sensitivity);
    let (lookback, gap) = (hops(tuning.lookback_ms), hops(tuning.min_gap_ms));
    let rises: Vec<(f32, usize)> = (0..envelope.db.len())
        .map(|index| envelope.rise(index, lookback))
        .collect();
    let mut found: Vec<Candidate> = Vec::new();
    for (index, &(rise, start)) in rises.iter().enumerate() {
        if rise < needed || !is_local_peak(&rises, index, gap / 2) {
            continue;
        }
        if found.last().is_some_and(|last| index - last.hop < gap) {
            continue;
        }
        let peak = analysis.peak(lane, index);
        if peak < lowest || !analysis.dominates(lane, index, sensitivity) {
            continue;
        }
        found.push(Candidate {
            hop: index,
            start,
            level: peak,
            velocity: 1.0,
        });
    }
    normalize_velocity(&mut found);
    found
}

/// Map attack levels so the loudest tenth of a lane plays at full velocity.
fn normalize_velocity(found: &mut [Candidate]) {
    let mut peaks: Vec<f32> = found.iter().map(|candidate| candidate.level).collect();
    peaks.sort_by(f32::total_cmp);
    let Some(&loud) = peaks.get(((peaks.len() as f32) * (1.0 - LOUD_SHARE)) as usize) else {
        return;
    };
    for candidate in found {
        candidate.velocity = (1.0 + (candidate.level - loud) / VELOCITY_RANGE_DB).clamp(0.05, 1.0);
    }
}

/// Snare wires spill into the hat band; keep a coinciding hat only if it is clearly brighter.
fn unmasked_hats(
    analysis: &Analysis,
    hats: Vec<Candidate>,
    snares: &[Candidate],
    window: usize,
) -> Vec<Candidate> {
    hats.into_iter()
        .filter(|hat| {
            !snares.iter().any(|snare| {
                snare.hop.abs_diff(hat.hop) <= window
                    && analysis.peak(Lane::Hat, hat.hop)
                        < analysis.peak(Lane::Snare, snare.hop) + MASK_MARGIN_DB
            })
        })
        .collect()
}

/// The first maximal rise inside `±radius` hops wins, so plateaus yield one candidate.
fn is_local_peak(rises: &[(f32, usize)], index: usize, radius: usize) -> bool {
    let rise = rises[index].0;
    let start = index.saturating_sub(radius);
    let end = (index + radius + 1).min(rises.len());
    rises[start..end]
        .iter()
        .enumerate()
        .all(|(offset, &(other, _))| other < rise || (other == rise && start + offset >= index))
}

/// An open hat still rings `probe` hops after its peak; the open-hat value biases the split.
fn is_open(envelope: &Envelope, hop: usize, next: usize, probe: usize, bias: f32) -> bool {
    let probe_at = hop + probe;
    if probe_at >= next || probe_at >= envelope.db.len() {
        return false;
    }
    let peak = envelope.peak(hop..hop + probe / 3 + 1);
    peak - envelope.db[probe_at] < OPEN_DECAY_DB + (bias - 50.0) * 0.12
}

/// Move the onset to the first sample that reaches part of the attack peak.
fn refine(mono: &[f32], candidate: &Candidate, search: usize) -> u64 {
    let first = candidate.start * HOP;
    let last = ((candidate.hop + 1 + search) * HOP).min(mono.len());
    if first >= last {
        return first.min(mono.len().saturating_sub(1)) as u64;
    }
    let window = &mono[first..last];
    let peak = window
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    let offset = window
        .iter()
        .position(|sample| sample.abs() >= peak * ATTACK_SHARE)
        .unwrap_or(0);
    (first + offset) as u64
}
