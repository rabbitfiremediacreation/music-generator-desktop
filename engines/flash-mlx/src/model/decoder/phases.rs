//! Transposed convolutions as ordinary ones, one per group of output phases.

use anyhow::Result;
use mlx_rs::{ops, Array};

/// Output phases of a transposed convolution along one axis that share the same padding.
#[derive(Debug, PartialEq)]
struct Phases {
    taps: Vec<Vec<i32>>,
    padding: (i32, i32),
}

/// Split a transposed convolution into ordinary ones that skip the inserted zeros.
///
/// Phase `r` of the output only meets every `stride`-th tap, so it is a convolution with
/// `kernel / stride` taps. Neighbouring phases share their padding.
fn phases(kernel: i32, stride: i32) -> Vec<Phases> {
    let (padding, count) = ((kernel - stride) / 2, kernel / stride);
    let mut groups: Vec<Phases> = Vec::new();
    for phase in 0..stride {
        let (shift, first) = ((phase + padding) / stride, (phase + padding) % stride);
        let taps = (0..count)
            .map(|index| stride * (count - 1 - index) + first)
            .collect();
        let padding = (count - 1 - shift, shift);
        match groups.iter_mut().find(|group| group.padding == padding) {
            Some(group) => group.taps.push(taps),
            None => groups.push(Phases {
                taps: vec![taps],
                padding,
            }),
        }
    }
    groups
}

/// Where the outputs of one phase convolution belong.
pub struct Layout {
    pub time_padding: (i32, i32),
    pub frequency_padding: (i32, i32),
    pub time_phases: i32,
    pub frequency_phases: i32,
}

impl Layout {
    pub fn low(&self) -> (i32, i32) {
        (self.time_padding.0, self.frequency_padding.0)
    }
}

/// The weights `[phases * out, taps_time, taps_frequency, in]` of every phase group of a
/// transposed convolution, in output order: first along time, then along frequency.
pub fn split(weight: &Array, stride: (i32, i32)) -> Result<Vec<(Array, Layout)>> {
    let mut convolutions = Vec::new();
    for time in phases(weight.dim(1), stride.0) {
        for frequency in phases(weight.dim(2), stride.1) {
            let mut kernels = Vec::new();
            for rows in &time.taps {
                for columns in &frequency.taps {
                    let rows = Array::from_slice(rows, &[rows.len() as i32]);
                    let columns = Array::from_slice(columns, &[columns.len() as i32]);
                    kernels.push(weight.take_axis(rows, 1)?.take_axis(columns, 2)?);
                }
            }
            let layout = Layout {
                time_padding: time.padding,
                frequency_padding: frequency.padding,
                time_phases: time.taps.len() as i32,
                frequency_phases: frequency.taps.len() as i32,
            };
            convolutions.push((ops::concatenate(&kernels, 0)?, layout));
        }
    }
    Ok(convolutions)
}

/// Upsample along time and frequency by writing every phase to its place. `groups` holds the
/// result of every phase convolution; the shortcut is at the input resolution.
pub fn weave(groups: &[(Array, &Layout)], shortcut: &Array, stride: (i32, i32)) -> Result<Array> {
    let (batch, time, frequency, channels) = (
        shortcut.dim(0),
        shortcut.dim(1),
        shortcut.dim(2),
        shortcut.dim(3),
    );
    let placed = groups
        .iter()
        .map(|(y, layout)| {
            let (t, f) = (layout.time_phases, layout.frequency_phases);
            let y = y.reshape(&[batch, time, frequency, t, f, channels])?;
            Ok(y.transpose_axes(&[0, 1, 3, 2, 4, 5])?)
        })
        .collect::<Result<Vec<_>>>()?;
    let first = groups[0].1.frequency_padding;
    let time_groups = groups
        .iter()
        .filter(|(_, layout)| layout.frequency_padding == first);
    let frequency_groups = placed.len() / time_groups.count();
    let rows = placed
        .chunks(frequency_groups)
        .map(|row| ops::concatenate(row, 4))
        .collect::<Result<Vec<_>, _>>()?;
    let y = ops::concatenate(&rows, 2)?
        + shortcut.reshape(&[batch, time, 1, frequency, 1, channels])?;
    Ok(y.reshape(&[batch, time * stride.0, frequency * stride.1, channels])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_output_phase_meets_its_own_taps() {
        assert_eq!(
            phases(4, 2),
            [
                Phases {
                    taps: vec![vec![3, 1]],
                    padding: (1, 0)
                },
                Phases {
                    taps: vec![vec![2, 0]],
                    padding: (0, 1)
                },
            ]
        );
        assert_eq!(
            phases(3, 1),
            [Phases {
                taps: vec![vec![2, 1, 0]],
                padding: (1, 1)
            }]
        );
        let wide = phases(8, 4);
        assert_eq!(wide.len(), 2);
        assert!(wide.iter().all(|group| group.taps.len() == 2));
    }
}
