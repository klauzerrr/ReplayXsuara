pub const DEFAULT_REPLAY_DURATION_SECS: usize = 15;
pub const MIN_REPLAY_DURATION_SECS: usize = 3;
pub const MAX_REPLAY_DURATION_SECS: usize = 60;
pub const WAVEFORM_BARS: usize = 72;

/// Fixed-capacity circular ring buffer storing at most `duration_secs` of interleaved f32 audio.
/// No heap allocation ever occurs inside `push_samples`.
pub struct RingBuffer {
    data: Vec<f32>,
    capacity_frames: usize,
    write_frame: usize,
    filled_frames: usize,
    sample_rate: u32,
    channels: u16,
    duration_secs: usize,
    last_rms: f32,
    last_peak: f32,
}

impl RingBuffer {
    pub fn new(sample_rate: u32, channels: u16) -> Self {
        Self::with_duration(sample_rate, channels, DEFAULT_REPLAY_DURATION_SECS)
    }

    pub fn with_duration(sample_rate: u32, channels: u16, duration_secs: usize) -> Self {
        let sr = sample_rate.max(8_000);
        let ch = channels.max(1);
        let dur = duration_secs.clamp(MIN_REPLAY_DURATION_SECS, MAX_REPLAY_DURATION_SECS);
        let capacity_frames = (sr as usize) * dur;
        Self {
            data: vec![0.0; capacity_frames * ch as usize],
            capacity_frames,
            write_frame: 0,
            filled_frames: 0,
            sample_rate: sr,
            channels: ch,
            duration_secs: dur,
            last_rms: 0.0,
            last_peak: 0.0,
        }
    }

    pub fn reconfigure(&mut self, sample_rate: u32, channels: u16, duration_secs: usize) {
        let sr = sample_rate.max(8_000);
        let ch = channels.max(1);
        let dur = duration_secs.clamp(MIN_REPLAY_DURATION_SECS, MAX_REPLAY_DURATION_SECS);
        if self.sample_rate == sr && self.channels == ch && self.duration_secs == dur {
            self.clear();
            return;
        }
        *self = Self::with_duration(sr, ch, dur);
    }

    pub fn max_duration_secs(&self) -> usize {
        self.duration_secs
    }

    pub fn clear(&mut self) {
        self.data.fill(0.0);
        self.write_frame = 0;
        self.filled_frames = 0;
        self.last_rms = 0.0;
        self.last_peak = 0.0;
    }

    /// Push interleaved f32 samples into the ring buffer, optionally mixing secondary samples in-place.
    pub fn push_samples_mixed(&mut self, primary: &[f32], primary_gain: f32, secondary: &[f32]) {
        let ch = self.channels as usize;
        if ch == 0 || self.capacity_frames == 0 || primary.is_empty() {
            return;
        }

        let frames = primary.len() / ch;
        if frames == 0 {
            return;
        }

        let mut sum_sq = 0.0_f32;
        let mut peak = 0.0_f32;

        for frame_idx in 0..frames {
            let write_offset = self.write_frame * ch;
            let src_offset = frame_idx * ch;
            for c in 0..ch {
                let sec = secondary.get(src_offset + c).copied().unwrap_or(0.0);
                let s = (primary[src_offset + c] * primary_gain + sec).clamp(-1.0, 1.0);
                self.data[write_offset + c] = s;
                let abs = s.abs();
                sum_sq += s * s;
                if abs > peak {
                    peak = abs;
                }
            }
            self.write_frame = (self.write_frame + 1) % self.capacity_frames;
            if self.filled_frames < self.capacity_frames {
                self.filled_frames += 1;
            }
        }

        let count = (frames * ch) as f32;
        let rms = (sum_sq / count).sqrt();
        // Smooth metering slightly to avoid jitter
        self.last_rms = self.last_rms * 0.35 + rms * 0.65;
        self.last_peak = peak.max(self.last_peak * 0.72);
    }

    /// Push interleaved f32 samples into the ring buffer, applying gain in-place.
    pub fn push_samples(&mut self, samples: &[f32], gain: f32) {
        self.push_samples_mixed(samples, gain, &[]);
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn capacity_frames(&self) -> usize {
        self.capacity_frames
    }

    pub fn filled_frames(&self) -> usize {
        self.filled_frames
    }

    pub fn duration_secs(&self) -> f32 {
        self.filled_frames as f32 / self.sample_rate as f32
    }

    pub fn memory_bytes(&self) -> usize {
        self.data.len() * std::mem::size_of::<f32>()
    }

    pub fn levels(&self) -> (f32, f32) {
        (self.last_rms.clamp(0.0, 1.0), self.last_peak.clamp(0.0, 1.0))
    }

    /// Returns a chronological snapshot of the buffered audio (up to 15 seconds).
    /// Does NOT clear the live buffer so continuous replay keeps working.
    pub fn snapshot(&self) -> (Vec<f32>, u32, u16, f32) {
        let ch = self.channels as usize;
        let total_samples = self.filled_frames * ch;
        let mut out = Vec::with_capacity(total_samples);

        if self.filled_frames == 0 {
            return (out, self.sample_rate, self.channels, 0.0);
        }

        let start_frame = if self.filled_frames < self.capacity_frames {
            0
        } else {
            self.write_frame
        };

        let first_part_frames = (self.capacity_frames - start_frame).min(self.filled_frames);
        let first_start = start_frame * ch;
        let first_end = first_start + first_part_frames * ch;
        out.extend_from_slice(&self.data[first_start..first_end]);

        let remaining_frames = self.filled_frames - first_part_frames;
        if remaining_frames > 0 {
            out.extend_from_slice(&self.data[0..remaining_frames * ch]);
        }

        let duration = self.filled_frames as f32 / self.sample_rate as f32;
        (out, self.sample_rate, self.channels, duration)
    }

    /// Downsampled amplitude envelope for real-time UI waveform display (most recent ~4 seconds).
    pub fn waveform_bars(&self, num_bars: usize) -> Vec<f32> {
        let bars = num_bars.max(1);
        let mut result = vec![0.0_f32; bars];
        if self.filled_frames == 0 {
            return result;
        }

        let ch = self.channels as usize;
        let window_frames = (self.sample_rate as usize * 4).min(self.filled_frames);
        let frames_per_bar = (window_frames / bars).max(1);

        let end_frame = self.write_frame;
        let start_frame = (end_frame + self.capacity_frames - window_frames) % self.capacity_frames;

        for b in 0..bars {
            let mut max_amp = 0.0_f32;
            let bar_start = (start_frame + b * frames_per_bar) % self.capacity_frames;
            // Stride sampling keeps UI telemetry ultra lightweight on Core i3 CPUs
            let stride = (frames_per_bar / 16).max(1);
            let mut i = 0;
            while i < frames_per_bar {
                let frame = (bar_start + i) % self.capacity_frames;
                let sample = self.data[frame * ch].abs();
                if sample > max_amp {
                    max_amp = sample;
                }
                i += stride;
            }
            result[b] = max_amp.clamp(0.0, 1.0);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_caps_at_exact_15_seconds() {
        let sr = 8000; // minimum valid sample rate
        let mut rb = RingBuffer::new(sr, 1);
        assert_eq!(rb.capacity_frames(), 120_000);

        // Push 20 seconds of ascending values
        let total = 160_000;
        let samples: Vec<f32> = (0..total).map(|i| (i as f32) / total as f32).collect();
        rb.push_samples(&samples, 1.0);

        assert_eq!(rb.filled_frames(), 120_000);
        assert!((rb.duration_secs() - 15.0).abs() < 0.001);

        let (snap, out_sr, out_ch, dur) = rb.snapshot();
        assert_eq!(out_sr, sr);
        assert_eq!(out_ch, 1);
        assert_eq!(snap.len(), 120_000);
        assert!((dur - 15.0).abs() < 0.001);

        // First sample should be sample #40000 (the oldest kept in 15s window)
        assert!((snap[0] - (40_000.0 / total as f32)).abs() < 0.0001);
        // Last sample should be sample #159999
        assert!((snap[snap.len() - 1] - (159_999.0 / total as f32)).abs() < 0.0001);
    }

    #[test]
    fn ring_buffer_applies_gain_and_clamps() {
        let mut rb = RingBuffer::new(48000, 1);
        rb.push_samples(&[0.5, -0.8, 0.25], 2.0);
        let (snap, _, _, _) = rb.snapshot();
        assert_eq!(snap, vec![1.0, -1.0, 0.5]);
    }

    #[test]
    fn ring_buffer_supports_5_second_duration() {
        let sr = 8000;
        let mut rb = RingBuffer::with_duration(sr, 1, 5);
        assert_eq!(rb.capacity_frames(), 40_000);
        assert_eq!(rb.max_duration_secs(), 5);

        let samples = vec![0.25_f32; 60_000]; // 7.5 seconds
        rb.push_samples(&samples, 1.0);
        assert_eq!(rb.filled_frames(), 40_000);
        assert!((rb.duration_secs() - 5.0).abs() < 0.001);
    }
}
