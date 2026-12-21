//! Targets of the separated tracks for every preset. Tone is relative to the body of a track, see
//! `Profile`, and corrections stay small, because the sum of all tracks gets its own in `plan.rs`.
use super::{
    preset::Correction,
    proposal::{Aim, Measure, TrackTarget},
    track_plan::Role,
    transients::Impact,
    Preset,
};

const fn aim(measure: Measure, frequency: f64, correction: Correction) -> Aim {
    Aim {
        measure,
        frequency,
        correction,
    }
}

/// Clear up the low mids and help the words. Most vocals of generated songs are already dense,
/// so only livelier ones are compressed.
const VOCALS: TrackTarget = TrackTarget {
    low: aim(Measure::Bass, 100.0, Correction::NONE),
    mid: aim(Measure::Warmth, 300.0, Correction::new(2.0, 1.5, 0.0)),
    high: aim(Measure::Presence, 5_000.0, Correction::new(-7.0, 0.0, 1.5)),
    crest: 10.0,
    depth: 6.0,
    reduction: 2.0,
    attack_ms: 10.0,
    release_ms: 150.0,
    impact: Impact::NONE,
};

/// Weight for a thin kick, less box, softer harsh cymbals. A slow attack keeps every hit.
const DRUMS: TrackTarget = TrackTarget {
    low: aim(Measure::Bass, 80.0, Correction::new(10.0, 0.0, 1.5)),
    mid: aim(Measure::Warmth, 400.0, Correction::new(12.0, 1.5, 0.0)),
    high: aim(Measure::Air, 8_000.0, Correction::new(8.0, 1.5, 0.0)),
    crest: 12.0,
    depth: 6.0,
    reduction: 2.0,
    attack_ms: 30.0,
    release_ms: 120.0,
    impact: Impact::NONE,
};

/// Even notes, as the gentle compression before proposals did. Above its own range a bass track
/// mostly holds what leaked from the others, so its tone stays.
const BASS: TrackTarget = TrackTarget {
    low: aim(Measure::Bass, 60.0, Correction::NONE),
    mid: aim(Measure::Warmth, 700.0, Correction::NONE),
    high: aim(Measure::Presence, 3_000.0, Correction::NONE),
    crest: 8.0,
    depth: 4.0,
    reduction: 2.0,
    attack_ms: 15.0,
    release_ms: 200.0,
    impact: Impact::NONE,
};

/// Brightness belongs to the accompaniment, the voice stays in front of it.
const OTHER: TrackTarget = TrackTarget {
    low: aim(Measure::Bass, 100.0, Correction::NONE),
    mid: aim(Measure::Warmth, 300.0, Correction::NONE),
    high: aim(Measure::Presence, 5_000.0, Correction::new(-14.0, 0.0, 1.5)),
    crest: 12.0,
    depth: 6.0,
    reduction: 1.5,
    attack_ms: 20.0,
    release_ms: 250.0,
    impact: Impact::NONE,
};

/// How a preset moves the targets of all tracks: tone in decibels, and density as a crest lower by
/// this many decibels. Corrections without range stay off.
struct Lean {
    low: f64,
    mid: f64,
    high: f64,
    crest: f64,
}

impl Preset {
    /// The target of one track with this preset.
    pub(super) fn track(self, role: Role) -> TrackTarget {
        let base = match role {
            Role::Vocals => VOCALS,
            Role::Drums => DRUMS,
            Role::Bass => BASS,
            Role::Other => OTHER,
        };
        let lean = self.lean();
        let shift = |aim: Aim, by: f64| Aim {
            correction: aim.correction.shifted(by),
            ..aim
        };
        TrackTarget {
            low: shift(base.low, lean.low),
            mid: shift(base.mid, lean.mid),
            high: shift(base.high, lean.high),
            crest: base.crest - lean.crest,
            impact: if role == Role::Drums {
                self.drums()
            } else {
                Impact::NONE
            },
            ..base
        }
    }

    /// How the hits of the drums should stand out. Separated drums had crest factors from 12.5 to
    /// 16 dB, so only drums that hit less than most get more attack, and only the sharpest get
    /// less.
    fn drums(self) -> Impact {
        match self {
            Self::Balanced | Self::Clear => Impact::NONE,
            Self::Punchy => Impact {
                crest: Correction::new(15.0, 0.0, 2.0),
                tail: 0.5,
            },
            Self::Warm => Impact {
                crest: Correction::new(13.0, 2.0, 0.0),
                tail: 0.5,
            },
        }
    }

    fn lean(self) -> Lean {
        match self {
            Self::Balanced => Lean {
                low: 0.0,
                mid: 0.0,
                high: 0.0,
                crest: 0.0,
            },
            Self::Punchy => Lean {
                low: 1.0,
                mid: -0.5,
                high: 0.0,
                crest: 2.0,
            },
            Self::Warm => Lean {
                low: 0.5,
                mid: 1.0,
                high: -1.0,
                crest: -1.0,
            },
            Self::Clear => Lean {
                low: 0.0,
                mid: -1.0,
                high: 1.0,
                crest: 0.0,
            },
        }
    }
}
