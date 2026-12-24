//! The time stretcher: signalsmith on native targets; in the browser (it is C++) a linear
//! resampler, so a speed change shifts the pitch and a transpose does nothing.

#[cfg(not(target_arch = "wasm32"))]
pub use signalsmith_stretch::Stretch;

#[cfg(target_arch = "wasm32")]
pub struct Stretch;

#[cfg(target_arch = "wasm32")]
impl Stretch {
    pub fn preset_default(_channels: u32, _sample_rate: u32) -> Self {
        Stretch
    }

    pub fn reset(&mut self) {}

    pub fn set_transpose_factor_semitones(
        &mut self,
        _semitones: f32,
        _tonality_limit: Option<f32>,
    ) {
    }

    /// Stretches interleaved stereo `input` to fill `output`.
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        let (n_in, n_out) = (input.len() / 2, output.len() / 2);
        for i in 0..n_out {
            let pos = if n_out > 0 {
                i as f64 * n_in as f64 / n_out as f64
            } else {
                0.0
            };
            let (a, t) = (pos as usize, pos.fract() as f32);
            let b = (a + 1).min(n_in.saturating_sub(1));
            for c in 0..2 {
                let at = |k: usize| input.get(k * 2 + c).copied().unwrap_or(0.0);
                output[i * 2 + c] = at(a) + (at(b) - at(a)) * t;
            }
        }
    }
}
