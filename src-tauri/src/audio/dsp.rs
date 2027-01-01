use std::f32::consts::PI;

/// Lightweight real-time DSP processor providing:
/// 1. 85 Hz High-Pass filter + Adaptive Noise Suppression (soft noise-floor expander)
/// 2. Smooth attack/release Noise Gate with dB threshold
///
/// Zero heap allocations in `process_sample`.
pub struct DspProcessor {
    sample_rate: f32,
    // High-pass filter state (85 Hz)
    hp_alpha: f32,
    hp_prev_in: f32,
    hp_prev_out: f32,

    // Adaptive noise floor & envelope for Noise Suppression
    noise_floor: f32,
    ns_env: f32,
    ns_gain: f32,

    // Noise Gate envelope
    gate_env: f32,
    gate_gain: f32,
}

impl DspProcessor {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000) as f32;
        let rc = 1.0 / (2.0 * PI * 85.0);
        let dt = 1.0 / sr;
        let hp_alpha = rc / (rc + dt);

        Self {
            sample_rate: sr,
            hp_alpha,
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
            noise_floor: 0.002,
            ns_env: 0.0,
            ns_gain: 1.0,
            gate_env: 0.0,
            gate_gain: 1.0,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        let sr = sample_rate.max(8_000) as f32;
        if (self.sample_rate - sr).abs() > 1.0 {
            *self = Self::new(sample_rate);
        }
    }

    #[inline]
    pub fn process_sample(
        &mut self,
        input: f32,
        ns_enabled: bool,
        ns_strength: f32,
        gate_enabled: bool,
        gate_threshold_db: f32,
    ) -> f32 {
        let mut x = input;

        // 1. Noise Suppression: 85 Hz HPF + adaptive noise-floor soft attenuation
        if ns_enabled {
            let hp = self.hp_alpha * (self.hp_prev_out + x - self.hp_prev_in);
            self.hp_prev_in = x;
            self.hp_prev_out = hp;
            x = hp;

            let abs_x = x.abs();
            // Fast attack, medium release envelope
            let env_coeff = if abs_x > self.ns_env { 0.02 } else { 0.0008 };
            self.ns_env += env_coeff * (abs_x - self.ns_env);

            // Track background noise floor slowly upward, faster downward
            if self.ns_env < self.noise_floor {
                self.noise_floor += 0.002 * (self.ns_env - self.noise_floor);
            } else if self.ns_env < self.noise_floor * 2.5 {
                self.noise_floor += 0.00008 * (self.ns_env - self.noise_floor);
            }
            self.noise_floor = self.noise_floor.clamp(0.0002, 0.08);

            let strength = ns_strength.clamp(0.0, 1.0);
            let snr = self.ns_env / self.noise_floor.max(1e-5);
            let target_ns_gain = if snr < 1.8 {
                // Attenuate background noise smoothly
                1.0 - strength * 0.88
            } else if snr < 3.5 {
                let t = (snr - 1.8) / (3.5 - 1.8);
                (1.0 - strength * 0.88) + t * (strength * 0.88)
            } else {
                1.0
            };

            let smooth = if target_ns_gain > self.ns_gain {
                0.015
            } else {
                0.0025
            };
            self.ns_gain += smooth * (target_ns_gain - self.ns_gain);
            x *= self.ns_gain;
        } else {
            self.hp_prev_in = x;
            self.hp_prev_out = x;
            self.ns_gain = 1.0;
        }

        // 2. Noise Gate: smooth attack/release dB threshold gate
        if gate_enabled {
            let abs_x = x.abs();
            let env_coeff = if abs_x > self.gate_env { 0.03 } else { 0.0006 };
            self.gate_env += env_coeff * (abs_x - self.gate_env);

            let thresh_lin = 10.0_f32.powf(gate_threshold_db.clamp(-70.0, -5.0) / 20.0);
            let target_gate = if self.gate_env >= thresh_lin {
                1.0
            } else {
                0.0
            };

            let gate_smooth = if target_gate > self.gate_gain {
                0.025 // ~3ms open
            } else {
                0.0008 // ~90ms smooth close
            };
            self.gate_gain += gate_smooth * (target_gate - self.gate_gain);
            x *= self.gate_gain;
        } else {
            self.gate_gain = 1.0;
        }

        x.clamp(-1.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_gate_silences_quiet_signal_and_passes_loud_signal() {
        let mut dsp = DspProcessor::new(48_000);
        // Feed very quiet noise (-60 dB ~ 0.001) with gate at -30 dB (~ 0.0316)
        let mut last_quiet = 1.0_f32;
        for _ in 0..8_000 {
            last_quiet = dsp.process_sample(0.001, false, 0.0, true, -30.0);
        }
        assert!(last_quiet.abs() < 0.0002, "expected gate to attenuate quiet signal, got {last_quiet}");

        // Feed loud speech (0.4 ~ -8 dB)
        let mut last_loud = 0.0_f32;
        for _ in 0..1_000 {
            last_loud = dsp.process_sample(0.4, false, 0.0, true, -30.0);
        }
        assert!(last_loud > 0.35, "expected gate to open for loud signal, got {last_loud}");
    }

    #[test]
    fn noise_suppression_attenuates_steady_low_level_noise() {
        let mut dsp = DspProcessor::new(48_000);
        let mut out = 1.0_f32;
        for i in 0..12_000 {
            let noise = if i % 2 == 0 { 0.002 } else { -0.002 };
            out = dsp.process_sample(noise, true, 0.85, false, -40.0);
        }
        assert!(out.abs() < 0.0015, "expected noise suppression to reduce steady noise, got {out}");
    }
}
