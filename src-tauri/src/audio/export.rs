use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use rodio::{Decoder, Source};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

/// Export interleaved f32 samples into a standard 16-bit PCM WAV file.
/// Returns the written file size in bytes.
pub fn export_wav(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<u64, String> {
    if samples.is_empty() {
        return Err("No audio buffered to save yet.".into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create recordings directory: {e}"))?;
    }

    let spec = WavSpec {
        channels: channels.max(1),
        sample_rate: sample_rate.max(8_000),
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create(path, spec)
        .map_err(|e| format!("Failed to create WAV file: {e}"))?;

    for &sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        let pcm = (clamped * i16::MAX as f32) as i16;
        writer
            .write_sample(pcm)
            .map_err(|e| format!("Failed to write WAV sample: {e}"))?;
    }

    writer
        .finalize()
        .map_err(|e| format!("Failed to finalize WAV file: {e}"))?;

    let meta = fs::metadata(path).map_err(|e| format!("Failed to read WAV metadata: {e}"))?;
    Ok(meta.len())
}

/// Probe duration (seconds), sample rate, and channels of a WAV, MP3, or OGG file.
pub fn probe_audio_info(path: &Path) -> Result<(f32, u32, u16), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "wav" {
        if let Ok(reader) = WavReader::open(path) {
            let spec = reader.spec();
            let frames = reader.duration() as f32;
            let duration = if spec.sample_rate > 0 {
                frames / spec.sample_rate as f32
            } else {
                0.0
            };
            return Ok((duration, spec.sample_rate, spec.channels));
        }
    }

    let file = File::open(path).map_err(|e| format!("Failed to open audio file: {e}"))?;
    let source = Decoder::new(BufReader::new(file))
        .map_err(|e| format!("Unsupported or invalid audio file: {e}"))?;

    let sr = source.sample_rate();
    let ch = source.channels();
    let duration = source
        .total_duration()
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.0);

    Ok((duration, sr, ch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_export_round_trip() {
        let dir = std::env::temp_dir();
        let file = dir.join("replayx_test_roundtrip.wav");
        let samples: Vec<f32> = (0..4800)
            .map(|i| ((i as f32) * 0.05).sin() * 0.5)
            .collect();

        let bytes = export_wav(&file, &samples, 48000, 1).expect("export failed");
        assert!(bytes > 9600);

        let (dur, sr, ch) = probe_audio_info(&file).expect("probe failed");
        assert_eq!(sr, 48000);
        assert_eq!(ch, 1);
        assert!((dur - 0.1).abs() < 0.01);

        let _ = std::fs::remove_file(&file);
    }
}
