use anyhow::{Context, Result};
use mlx_rs::{
    fast::{
        MetalKernel, MetalKernelApplyOptions, MetalKernelOptions, MetalKernelOutput, TemplateArg,
    },
    Array, Dtype,
};

/// A Metal kernel from `src/kernels` together with its fixed signature.
pub struct Kernel(MetalKernel);

pub struct Call<'a> {
    pub inputs: &'a [&'a Array],
    pub template: &'a [(&'a str, TemplateArg)],
    pub grid: (i32, i32, i32),
    pub threadgroup: (i32, i32, i32),
    pub outputs: &'a [(&'a [i32], Dtype)],
}

impl Kernel {
    pub fn new(name: &str, inputs: &[&str], outputs: &[&str], source: &str) -> Result<Self> {
        Self::with_header(name, inputs, outputs, "", source)
    }

    /// `header` holds what the kernel body needs in front of it: includes and helper functions.
    pub fn with_header(
        name: &str,
        inputs: &[&str],
        outputs: &[&str],
        header: &str,
        source: &str,
    ) -> Result<Self> {
        let options = MetalKernelOptions {
            header: header.to_string(),
            ensure_row_contiguous: true,
            ..Default::default()
        };
        Ok(Self(MetalKernel::new(
            name, inputs, outputs, source, options,
        )?))
    }

    pub fn run(&self, call: Call) -> Result<Vec<Array>> {
        let outputs: Vec<_> = call
            .outputs
            .iter()
            .map(|(shape, dtype)| MetalKernelOutput {
                shape: shape.to_vec(),
                dtype: *dtype,
            })
            .collect();
        let options = MetalKernelApplyOptions {
            template_args: call
                .template
                .iter()
                .map(|(name, value)| (name.to_string(), *value))
                .collect(),
            ..Default::default()
        };
        // SAFETY: every kernel in `src/kernels` stays inside the shapes given by its template
        // arguments, which the callers derive from the arrays they pass.
        Ok(unsafe {
            self.0
                .apply(call.inputs, &outputs, call.grid, call.threadgroup, options)
        }?)
    }

    pub fn run_one(&self, call: Call) -> Result<Array> {
        self.run(call)?
            .pop()
            .context("The Metal kernel returned no output")
    }
}
