//! Stride-1 2-D convolutions on the Apple GPU tensor matmul primitive (M5 and later).
//!
//! MLX's convolution kernels do not use the Metal 4 tensor primitive its matmul runs on, and
//! reach about a quarter of its rate. The kernels in `src/kernels/tensor_conv` are the ones of
//! the official runtime: the convolution as an implicit matrix product, with the bias, the
//! block's shortcut and the Snake activation applied before the result is stored. FP16 inputs
//! and weights, FP32 accumulation.

use super::{
    kernel::{Call, Kernel},
    snake::Snake,
};
use anyhow::{ensure, Result};
use mlx_rs::{fast::TemplateArg, ops, ops::indexing::IndexOp, Array};
use std::{cell::RefCell, collections::HashMap, process::Command, rc::Rc};

const HEADER: &str = include_str!("../kernels/tensor_conv/header.metal");
const WIDE: &str = include_str!("../kernels/tensor_conv/wide.metal");
const NARROW: &str = include_str!("../kernels/tensor_conv/narrow.metal");
const ADD_SHORTCUT: &str = include_str!("../kernels/tensor_conv/shortcut.metal");
const SNAKE: &str = include_str!("../kernels/tensor_conv/snake.metal");
const SNAKE_NEXT: &str = include_str!("../kernels/tensor_conv/snake_next.metal");

/// The rule MLX uses for its own tensor matmul kernels: macOS 26.2 and an M5 or later.
pub fn available() -> bool {
    let read = |name: &str| {
        let output = Command::new("/usr/sbin/sysctl").args(["-n", name]).output();
        output.map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    };
    let (Ok(system), Ok(chip)) = (
        read("kern.osproductversion"),
        read("machdep.cpu.brand_string"),
    ) else {
        return false;
    };
    supports(&system, &chip)
}

fn supports(system: &str, chip: &str) -> bool {
    let mut version = system
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let system = (version.next().unwrap_or(0), version.next().unwrap_or(0));
    let generation = chip
        .strip_prefix("Apple M")
        .map(|rest| {
            rest.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|digits| digits.parse::<u32>().ok());
    system >= (26, 2) && generation.is_some_and(|generation| generation >= 5)
}

/// What a convolution applies to its result before it is stored.
#[derive(Default)]
pub struct Epilogue<'a> {
    /// Added per position; its channels repeat over the output phases.
    pub shortcut: Option<&'a Array>,
    pub snake: Option<&'a Snake>,
    /// Adds a second output: the result after the next block's Snake.
    pub snake_next: Option<&'a Snake>,
}

impl<'a> Epilogue<'a> {
    fn flags(&self) -> [bool; 3] {
        [
            self.shortcut.is_some(),
            self.snake.is_some(),
            self.snake_next.is_some(),
        ]
    }

    fn source(&self) -> String {
        let parts = [ADD_SHORTCUT, SNAKE, SNAKE_NEXT];
        let chosen = parts.iter().zip(self.flags()).filter(|(_, used)| *used);
        chosen.map(|(part, _)| *part).collect()
    }

    fn inputs(&self) -> Vec<(&'static str, &'a Array)> {
        let mut inputs = Vec::new();
        inputs.extend(self.shortcut.map(|shortcut| ("shortcut", shortcut)));
        if let Some(snake) = self.snake {
            inputs.extend([
                ("alpha", &snake.alpha),
                ("inverse_beta", &snake.inverse_beta),
            ]);
        }
        if let Some(next) = self.snake_next {
            inputs.extend([
                ("next_alpha", &next.alpha),
                ("next_inverse_beta", &next.inverse_beta),
            ]);
        }
        inputs
    }
}

/// Replace the named constants of a kernel source; longer names first, as some contain others.
fn fill(source: &str, constants: &[(&str, i32)]) -> String {
    let mut constants = constants.to_vec();
    constants.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let fill =
        |source: String, (name, value): &(&str, i32)| source.replace(name, &value.to_string());
    constants.iter().fold(source.to_string(), fill)
}

fn power_of_two(value: i32) -> bool {
    value > 0 && value & (value - 1) == 0
}

/// Kernels of one layer by what distinguishes their source.
struct Compiled<K>(RefCell<HashMap<K, Rc<Kernel>>>);

impl<K: std::hash::Hash + Eq> Compiled<K> {
    fn new() -> Self {
        Self(RefCell::new(HashMap::new()))
    }

    fn get(&self, key: K, build: impl FnOnce() -> Result<Kernel>) -> Result<Rc<Kernel>> {
        if let Some(kernel) = self.0.borrow().get(&key) {
            return Ok(kernel.clone());
        }
        let kernel = Rc::new(build()?);
        self.0.borrow_mut().insert(key, kernel.clone());
        Ok(kernel)
    }
}

/// A convolution whose output keeps the input's height and width.
///
/// Its output channels may come in groups with different padding along the width: the phases
/// of a transposed convolution, which are then written already interleaved.
pub struct TensorConv {
    /// `[taps * in, out]`, the right matrix of the implicit product; the only copy of the weight.
    weight: Array,
    bias: Array,
    zeros: Array,
    group_out: i32,
    kernel: (i32, i32),
    channels: i32,
    /// Low padding `(height, width)` of every group.
    lows: Vec<(i32, i32)>,
    kernels: Compiled<(i32, i32, [bool; 3])>,
}

impl TensorConv {
    /// `groups` holds `(weight [out, kernel_h, kernel_w, in], low padding)` per group.
    pub fn new(groups: &[(&Array, (i32, i32))], bias: Option<Array>) -> Result<Self> {
        let first = groups[0].0;
        let (group_out, kernel, channels) =
            (first.dim(0), (first.dim(1), first.dim(2)), first.dim(3));
        let columns = groups
            .iter()
            .map(|(weight, _)| {
                Ok(weight
                    .transpose_axes(&[1, 2, 3, 0])?
                    .reshape(&[-1, group_out])?)
            })
            .collect::<Result<Vec<_>>>()?;
        let weight = ops::concatenate(&columns, 1)?.contiguous()?;
        let out = group_out * groups.len() as i32;
        let layer = Self {
            bias: bias.map_or_else(|| ops::zeros_dtype(&[out], weight.dtype()), Ok)?,
            zeros: ops::zeros_dtype(&[channels + 32], weight.dtype())?,
            weight,
            group_out,
            kernel,
            channels,
            lows: groups.iter().map(|(_, low)| *low).collect(),
            kernels: Compiled::new(),
        };
        mlx_rs::transforms::eval([&layer.weight, &layer.bias, &layer.zeros])?;
        Ok(layer)
    }

    fn out(&self) -> i32 {
        self.group_out * self.lows.len() as i32
    }

    fn compiled(&self, height: i32, width: i32, epilogue: &Epilogue) -> Result<Rc<Kernel>> {
        let flags = epilogue.flags();
        self.kernels.get((height, width, flags), || {
            let shortcut_channels = epilogue
                .shortcut
                .map_or(self.out(), |shortcut| shortcut.dim(-1));
            let (first, last) = (self.lows[0], self.lows[self.lows.len() - 1]);
            let constants = [
                ("OUT", self.out()),
                ("GROUP_OUT", self.group_out),
                ("CHANNELS", self.channels),
                ("KERNEL_HEIGHT", self.kernel.0),
                ("KERNEL_WIDTH", self.kernel.1),
                ("LOW_HEIGHT", first.0),
                ("LOW_WIDTH_0", first.1),
                ("LOW_WIDTH_1", last.1),
                ("WIDTH", width),
                ("LOG_WIDTH", width.trailing_zeros() as i32),
                ("HEIGHT", height),
                ("SHORTCUT_CHANNELS", shortcut_channels),
                ("PHASES", self.out() / shortcut_channels),
            ];
            let source = fill(&WIDE.replace("EPILOGUE", &epilogue.source()), &constants);
            let name = format!(
                "tensor_conv_{}x{}_{}_{}_{height}_{width}_{}{}{}_{}{}",
                self.kernel.0,
                self.kernel.1,
                self.channels,
                self.out(),
                flags[0] as u8,
                flags[1] as u8,
                flags[2] as u8,
                first.1,
                last.1
            );
            let mut inputs = vec!["x", "w", "bias", "zeros"];
            inputs.extend(epilogue.inputs().iter().map(|(name, _)| *name));
            let outputs: &[&str] = if flags[2] { &["y", "z"] } else { &["y"] };
            Kernel::with_header(&name, &inputs, outputs, HEADER, &source)
        })
    }

    /// The same result from MLX's own operations, for sizes the kernel does not take.
    fn plain(&self, x: &Array, epilogue: &Epilogue) -> Result<Vec<Array>> {
        let (kernel_h, kernel_w) = self.kernel;
        let mut parts = Vec::new();
        for (index, low) in self.lows.iter().enumerate() {
            let columns = index as i32 * self.group_out..(index as i32 + 1) * self.group_out;
            let weight = self
                .weight
                .index((.., columns))
                .reshape(&[kernel_h, kernel_w, self.channels, self.group_out])?
                .transpose_axes(&[3, 0, 1, 2])?;
            let padding = [
                (0, 0),
                (low.0, kernel_h - 1 - low.0),
                (low.1, kernel_w - 1 - low.1),
                (0, 0),
            ];
            let padded = ops::pad(x, &padding, None, None)?;
            parts.push(ops::conv2d(padded, weight, None, None, None, None)?);
        }
        let mut y = ops::concatenate(&parts, -1)? + &self.bias;
        if let Some(shortcut) = epilogue.shortcut {
            y += ops::tile(shortcut, &[1, 1, 1, self.out() / shortcut.dim(-1)])?;
        }
        if let Some(snake) = epilogue.snake {
            y = snake.per_bin_plain(&y)?;
        }
        let Some(next) = epilogue.snake_next else {
            return Ok(vec![y]);
        };
        let bins = y.reshape(&[y.dim(0), y.dim(1), next.alpha.dim(0), -1])?;
        let z = next.per_bin_plain(&bins)?.reshape(y.shape())?;
        Ok(vec![y, z])
    }

    /// `x [batch, height, width, in]` to `[batch, height, width, out]`, followed by the result
    /// after the next block's Snake when the epilogue asks for it.
    pub fn forward(&self, x: &Array, epilogue: &Epilogue) -> Result<Vec<Array>> {
        let (batch, height, width) = (x.dim(0), x.dim(1), x.dim(2));
        ensure!(
            x.dim(3) == self.channels,
            "The convolution got the wrong number of channels"
        );
        let positions = batch * height * width;
        // The kernel locates a position with shifts and masks.
        if !(power_of_two(height) && power_of_two(width) && positions % 64 == 0) {
            return self.plain(x, epilogue);
        }
        let kernel = self.compiled(height, width, epilogue)?;
        let mut inputs = vec![x, &self.weight, &self.bias, &self.zeros];
        inputs.extend(epilogue.inputs().iter().map(|(_, array)| *array));
        let shape = [batch, height, width, self.out()];
        let output = (&shape[..], x.dtype());
        let outputs = if epilogue.snake_next.is_some() {
            vec![output; 2]
        } else {
            vec![output]
        };
        // Threadgroups of 256 threads cover 64 positions by 128 output channels.
        kernel.run(Call {
            inputs: &inputs,
            template: &[("POSITIONS", TemplateArg::Int(positions))],
            grid: (
                512 * ((self.out() + 127) / 128),
                (positions / 64 + 1) / 2,
                1,
            ),
            threadgroup: (256, 1, 1),
            outputs: &outputs,
        })
    }

    pub fn forward_one(&self, x: &Array, epilogue: &Epilogue) -> Result<Array> {
        Ok(self.forward(x, epilogue)?.swap_remove(0))
    }
}

/// A convolution with at most 16 output channels (the decoder's last layer). The matrix
/// product is turned around so that the wide side of the primitive carries positions.
pub struct NarrowTensorConv {
    /// `[out, kernel_h, kernel_w, in]`.
    weight: Array,
    bias: Array,
    zeros: Array,
    low: (i32, i32),
    kernels: Compiled<(i32, i32)>,
}

impl NarrowTensorConv {
    pub fn new(weight: Array, bias: Array, low: (i32, i32)) -> Result<Self> {
        let zeros = ops::zeros_dtype(&[weight.dim(3) + 16], weight.dtype())?;
        mlx_rs::transforms::eval([&weight, &bias, &zeros])?;
        Ok(Self {
            weight,
            bias,
            zeros,
            low,
            kernels: Compiled::new(),
        })
    }

    fn compiled(&self, height: i32, width: i32) -> Result<Rc<Kernel>> {
        self.kernels.get((height, width), || {
            let (out, kernel_h, kernel_w, channels) = (
                self.weight.dim(0),
                self.weight.dim(1),
                self.weight.dim(2),
                self.weight.dim(3),
            );
            let constants = [
                ("OUT", out),
                ("CHANNELS", channels),
                ("TAPS", kernel_h * kernel_w),
                ("KERNEL_HEIGHT", kernel_h),
                ("KERNEL_WIDTH", kernel_w),
                ("LOW_HEIGHT", self.low.0),
                ("LOW_WIDTH", self.low.1),
                ("WIDTH", width),
                ("LOG_WIDTH", width.trailing_zeros() as i32),
                ("HEIGHT", height),
            ];
            let name = format!(
                "narrow_tensor_conv_{kernel_h}x{kernel_w}_{channels}_{out}_{height}_{width}"
            );
            let inputs = ["x", "w", "bias", "zeros"];
            Kernel::with_header(&name, &inputs, &["y"], HEADER, &fill(NARROW, &constants))
        })
    }

    /// `x [batch, height, width, in]` to `[batch, height, width, out]`.
    pub fn forward(&self, x: &Array) -> Result<Array> {
        let (batch, height, width) = (x.dim(0), x.dim(1), x.dim(2));
        let (kernel_h, kernel_w) = (self.weight.dim(1), self.weight.dim(2));
        if !(power_of_two(height) && power_of_two(width) && width % 32 == 0) {
            let padding = [
                (0, 0),
                (self.low.0, kernel_h - 1 - self.low.0),
                (self.low.1, kernel_w - 1 - self.low.1),
                (0, 0),
            ];
            let padded = ops::pad(x, &padding, None, None)?;
            return Ok(ops::conv2d(padded, &self.weight, None, None, None, None)? + &self.bias);
        }
        let positions = batch * height * width;
        self.compiled(height, width)?.run_one(Call {
            inputs: &[x, &self.weight, &self.bias, &self.zeros],
            template: &[("POSITIONS", TemplateArg::Int(positions))],
            grid: (256 * ((positions + 255) / 256), 1, 1),
            threadgroup: (256, 1, 1),
            outputs: &[(&[batch, height, width, self.weight.dim(0)], x.dtype())],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kernels_need_an_m5_and_macos_26_2() {
        assert!(supports("26.2", "Apple M5 Pro"));
        assert!(supports("27.0.1", "Apple M10"));
        assert!(!supports("26.1", "Apple M5"));
        assert!(!supports("26.4", "Apple M4 Max"));
        assert!(!supports("", "Intel(R) Core(TM) i9"));
    }

    #[test]
    fn longer_names_are_filled_first() {
        let filled = fill(
            "LOG_WIDTH WIDTH KERNEL_WIDTH",
            &[("WIDTH", 8), ("LOG_WIDTH", 3), ("KERNEL_WIDTH", 7)],
        );
        assert_eq!(filled, "3 8 7");
    }
}
