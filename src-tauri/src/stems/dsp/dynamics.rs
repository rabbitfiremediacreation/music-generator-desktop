use crate::{
    signal::biquad::amplitude,
    stems::mix::{CompressorMode, DynamicsSettings},
};

struct ProgramRelease {
    pressure: f64,
    tracking: f64,
    slow_release: f64,
    depth: f64,
}

pub(crate) struct Dynamics {
    threshold: f64,
    slope: f64,
    wet: f64,
    drive: f64,
    limiting: bool,
    ceiling: f64,
    clip_ceiling: Option<f64>,
    attack: f64,
    release: f64,
    limit_release: f64,
    reduction: f64,
    optical: bool,
    optical_memory: f64,
    optical_charge: f64,
    optical_release: f64,
    program_release: Option<ProgramRelease>,
    limit_gain: f64,
    makeup: f64,
    half_knee: f64,
}

impl Dynamics {
    pub(crate) fn new(comp: f64, limit: f64, settings: DynamicsSettings, rate: f64) -> Self {
        let coefficient = |ms: f64| 1.0 - (-1.0 / (rate * ms / 1000.0)).exp();
        let mode = settings.mode.unwrap_or(if settings.optical == Some(true) {
            CompressorMode::Optical
        } else {
            CompressorMode::Standard
        });
        let optical = mode == CompressorMode::Optical;
        let fet = mode == CompressorMode::Fet;
        let vca = mode == CompressorMode::Vca;
        let vca_release = settings.vca_release_ms.unwrap_or(0.0);
        let vca_auto = vca && vca_release == 0.0;
        let (attack, release) = match mode {
            CompressorMode::Fet => (
                settings.fet_attack_us.unwrap_or(100.0) / 1000.0,
                settings.fet_release_ms.unwrap_or(100.0),
            ),
            CompressorMode::Vca => (
                settings.vca_attack_ms.unwrap_or(10.0),
                if vca_auto { 100.0 } else { vca_release },
            ),
            _ => (
                settings.attack_ms.unwrap_or(10.0),
                settings.release_ms.unwrap_or(120.0),
            ),
        };
        let strength = comp / 100.0;
        let has_makeup = settings.makeup_db.unwrap_or(0.0) != 0.0;
        let auto_gain = settings.auto_gain == Some(true);
        let parallel = fet
            || vca
            || auto_gain
            || settings.mix.is_some()
            || settings.threshold_db.is_some()
            || settings.ratio.is_some();
        let (threshold, ratio, wet) = if parallel {
            let threshold = settings.compressor_threshold(comp);
            let ratio = match mode {
                CompressorMode::Fet => settings.fet_ratio.unwrap_or(4.0),
                CompressorMode::Vca => settings.vca_ratio.unwrap_or(2.0),
                _ => settings.ratio.unwrap_or(if strength > 0.0 {
                    1.0 + 7.0 * strength
                } else if has_makeup {
                    1.0
                } else {
                    2.0
                }),
            };
            let wet = settings.mix.unwrap_or(if strength > 0.0 || has_makeup {
                100.0
            } else {
                0.0
            }) / 100.0;
            (threshold, ratio, wet)
        } else {
            (-36.0 * strength, 1.0 + 7.0 * strength, 1.0)
        };
        let slope = 1.0 / ratio - 1.0;
        let makeup = if auto_gain {
            (threshold * slope / 2.0).min(18.0)
        } else {
            settings.makeup_db.unwrap_or(0.0)
        };
        let knee_scale = if vca { 1.0 + 2.0 / ratio } else { 1.0 };
        Self {
            threshold,
            slope,
            wet,
            drive: amplitude(12.0 * limit / 100.0),
            limiting: settings.brickwall_setting().is_none()
                && settings.limiter.unwrap_or(limit > 0.0),
            ceiling: amplitude(-1.0),
            clip_ceiling: settings.brickwall_threshold(comp).map(amplitude),
            attack: coefficient(attack),
            release: coefficient(if optical { release / 4.0 } else { release }),
            limit_release: coefficient(settings.release_ms.unwrap_or(if limit > 0.0 {
                80.0
            } else {
                120.0
            })),
            reduction: 0.0,
            optical,
            optical_memory: 0.0,
            optical_charge: coefficient(250.0),
            optical_release: coefficient(release * 8.0),
            program_release: (fet || vca_auto).then(|| ProgramRelease {
                pressure: 0.0,
                tracking: coefficient(if vca { 250.0 } else { 150.0 }),
                slow_release: coefficient(if vca { 1200.0 } else { release * 3.0 }),
                depth: if vca { 6.0 } else { 12.0 },
            }),
            limit_gain: 1.0,
            makeup: amplitude(makeup),
            half_knee: settings.knee_db.unwrap_or(6.0) / 2.0 * knee_scale,
        }
    }

    pub(crate) fn compress(&mut self, pair: &mut [f64; 2]) {
        if self.wet == 0.0 {
            return;
        }
        if self.slope != 0.0 {
            let peak = pair[0].abs().max(pair[1].abs());
            let over = 20.0 * peak.log10() - self.threshold;
            let knee = self.half_knee;
            let wanted = if over <= -knee {
                0.0
            } else if over >= knee {
                self.slope * over
            } else {
                self.slope * (over + knee).powi(2) / (4.0 * knee)
            };
            let mut release = self.release;
            if let Some(program) = &mut self.program_release {
                let pressure = (-wanted / program.depth).min(1.0);
                program.pressure += (pressure - program.pressure) * program.tracking;
                if program.pressure < 1e-9 {
                    program.pressure = 0.0;
                }
                release += (program.slow_release - release) * program.pressure;
            }
            let time = if wanted < self.reduction {
                self.attack
            } else {
                release
            };
            self.reduction += (wanted - self.reduction) * time;
            if self.reduction.abs() < 1e-9 {
                self.reduction = 0.0;
            }
            if self.optical {
                let time = if wanted < self.optical_memory {
                    self.optical_charge
                } else {
                    self.optical_release
                };
                self.optical_memory += (wanted - self.optical_memory) * time;
                if self.optical_memory.abs() < 1e-9 {
                    self.optical_memory = 0.0;
                }
            }
        }
        let envelope = if self.optical {
            (self.reduction + self.reduction.min(self.optical_memory)) / 2.0
        } else {
            self.reduction
        };
        let wet_gain = amplitude(envelope) * self.makeup;
        let gain = if self.wet == 1.0 {
            wet_gain
        } else {
            1.0 + (wet_gain - 1.0) * self.wet
        };
        pair[0] *= gain;
        pair[1] *= gain;
    }

    pub(super) fn limit(&mut self, pair: &mut [f64; 2]) {
        if let Some(ceiling) = self.clip_ceiling {
            pair[0] = pair[0].clamp(-ceiling, ceiling);
            pair[1] = pair[1].clamp(-ceiling, ceiling);
            return;
        }
        if !self.limiting {
            return;
        }
        let peak = pair[0].abs().max(pair[1].abs()) * self.drive;
        let wanted = if peak > self.ceiling {
            self.ceiling / peak
        } else {
            1.0
        };
        self.limit_gain =
            wanted.min(self.limit_gain + (1.0 - self.limit_gain) * self.limit_release);
        let gain = self.drive * self.limit_gain;
        pair[0] *= gain;
        pair[1] *= gain;
    }
}
