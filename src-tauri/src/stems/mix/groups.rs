use super::{gain_valid, ChannelFx, Mix, Track, BLOCK_FRAMES};
use crate::stems::{dsp, model::RATE};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Drums,
    Bass,
    Lead,
    Harmony,
    Vocals,
    Fx,
}

impl Group {
    const ALL: [Self; 6] = [
        Self::Drums,
        Self::Bass,
        Self::Lead,
        Self::Harmony,
        Self::Vocals,
        Self::Fx,
    ];

    pub(super) fn for_role(role: &str) -> Self {
        static GROUPS: OnceLock<HashMap<String, Group>> = OnceLock::new();
        let groups = GROUPS.get_or_init(|| {
            let table: BTreeMap<Group, Vec<String>> =
                serde_json::from_str(include_str!("../../../../models/stem-track-groups.json"))
                    .expect("curated stem groups");
            table
                .into_iter()
                .flat_map(|(group, roles)| roles.into_iter().map(move |role| (role, group)))
                .collect()
        });
        groups.get(role).copied().unwrap_or(Self::Fx)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    gain_db: f32,
    gain_off: bool,
    pan: f32,
    pub(super) mute: bool,
    pub(super) solo: bool,
    fx: ChannelFx,
}

impl Settings {
    pub(super) fn valid(&self) -> bool {
        gain_valid(self.gain_db) && (-1.0..=1.0).contains(&self.pan) && self.fx.valid()
    }

    fn strip(self) -> dsp::Strip {
        dsp::Strip::new(
            &Track {
                gain_db: self.gain_db,
                gain_off: self.gain_off,
                pan: self.pan,
                fx: self.fx,
                ..Track::new("group")
            },
            f64::from(RATE),
        )
    }
}

struct Bus {
    strip: dsp::Strip,
    buffer: Vec<[f64; 2]>,
}

/// Mix each configured dry subgroup before applying its shared insert effects.
pub(super) struct Render([Option<Bus>; Group::ALL.len()]);

impl Render {
    pub(super) fn new(mix: &Mix, enabled: bool) -> Self {
        Self(Group::ALL.map(|group| {
            mix.groups
                .as_ref()
                .filter(|_| enabled)?
                .get(&group)
                .map(|settings| Bus {
                    strip: settings.strip(),
                    buffer: vec![[0.0; 2]; BLOCK_FRAMES],
                })
        }))
    }

    pub(super) fn clear(&mut self, frames: usize) {
        for bus in self.0.iter_mut().flatten() {
            bus.buffer[..frames].fill([0.0; 2]);
        }
    }

    pub(super) fn route<'a>(
        &'a mut self,
        group: Option<Group>,
        dry: &'a mut [[f64; 2]],
    ) -> &'a mut [[f64; 2]] {
        match group.and_then(|group| self.0[group as usize].as_mut()) {
            Some(bus) => &mut bus.buffer,
            None => dry,
        }
    }

    pub(super) fn sum(&mut self, mix: &mut [[f64; 2]]) {
        for bus in self.0.iter_mut().flatten() {
            for (pair, target) in bus.buffer.iter_mut().zip(mix.iter_mut()) {
                bus.strip.process(pair, 1.0);
                target[0] += pair[0];
                target[1] += pair[1];
            }
        }
    }
}
