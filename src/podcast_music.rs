//! Compose podcast audio in the existing capture writer, before final encoding.
use super::{
    MixBuffer, SharedState, TARGET_BITS, TARGET_CHANNELS, TARGET_SAMPLE_RATE, mixed_chunk,
};
use crate::{
    audio_utils::WavWriter, ffmpeg_source::FfmpegSource, mf_encoder::Mp3StreamWriter,
    settings::PodcastFormat,
};
use rodio::source::UniformSourceIterator;
use std::{
    iter::{Fuse, Peekable},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Default)]
pub(crate) struct PodcastMusic {
    pub background: Option<PathBuf>,
    pub intro: Option<PathBuf>,
    pub outro: Option<PathBuf>,
    pub volume_percent: u8,
    pub listen_while_recording: bool,
}

type Samples = Peekable<Fuse<UniformSourceIterator<FfmpegSource>>>;

fn open_audio(path: &Path) -> Result<Samples, String> {
    if !path.is_file() {
        return Err(path.display().to_string());
    }
    let source = FfmpegSource::try_new_at(path, 0.0, None, None)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let mut samples = UniformSourceIterator::new(source, TARGET_CHANNELS, TARGET_SAMPLE_RATE)
        .fuse()
        .peekable();
    samples
        .peek()
        .ok_or_else(|| format!("{}: empty audio", path.display()))?;
    Ok(samples)
}

struct LoopingBed {
    path: PathBuf,
    samples: Samples,
}

impl LoopingBed {
    fn open(path: &Path) -> Result<Self, String> {
        Ok(Self {
            path: path.to_owned(),
            samples: open_audio(path)?,
        })
    }

    fn next_sample(&mut self) -> Result<f32, String> {
        if let Some(value) = self.samples.next() {
            return Ok(value);
        }
        self.samples = open_audio(&self.path)?;
        Ok(self.samples.next().unwrap_or_default())
    }
}

impl Iterator for LoopingBed {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        self.next_sample()
            .map_err(|err| crate::log_debug(&format!("Podcast music monitor: {err}")))
            .ok()
    }
}

impl rodio::Source for LoopingBed {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        TARGET_CHANNELS
    }
    fn sample_rate(&self) -> u32 {
        TARGET_SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

pub(super) fn open_music_monitor(
    path: &Path,
    percent: u8,
) -> Result<(rodio::OutputStream, rodio::Sink), String> {
    let looped = LoopingBed::open(path)?;
    let stream = rodio::OutputStreamBuilder::from_default_device()
        .and_then(|builder| builder.open_stream())
        .map_err(|e| e.to_string())?;
    let sink = rodio::Sink::connect_new(stream.mixer());
    sink.pause();
    sink.set_volume(f32::from(percent.min(100)) / 100.0);
    sink.append(looped);
    Ok((stream, sink))
}

pub(super) struct PreparedMusic {
    bed: Option<LoopingBed>,
    intro: Option<Samples>,
    outro: Option<Samples>,
    gain: f32,
}

impl PreparedMusic {
    pub(super) fn open(config: PodcastMusic) -> Result<Self, String> {
        Ok(Self {
            bed: config
                .background
                .as_deref()
                .map(LoopingBed::open)
                .transpose()?,
            intro: config.intro.as_deref().map(open_audio).transpose()?,
            outro: config.outro.as_deref().map(open_audio).transpose()?,
            gain: f32::from(config.volume_percent.min(100)) / 100.0,
        })
    }

    fn mix_bed(&mut self, body: &mut [f32]) -> Result<(), String> {
        if let Some(bed) = &mut self.bed {
            for value in body {
                *value = (*value + bed.next_sample()? * self.gain).clamp(-1.0, 1.0);
            }
        }
        Ok(())
    }
}

enum Output {
    Wav(WavWriter),
    Mp3(Mp3StreamWriter),
}

impl Output {
    fn open(path: &Path, format: PodcastFormat, bitrate: u32) -> Result<Self, String> {
        match format {
            PodcastFormat::Wav => {
                WavWriter::create(path, TARGET_SAMPLE_RATE, TARGET_CHANNELS, TARGET_BITS)
                    .map(Self::Wav)
                    .map_err(|e| e.to_string())
            }
            PodcastFormat::Mp3 => {
                Mp3StreamWriter::create(path, bitrate, TARGET_SAMPLE_RATE, TARGET_CHANNELS)
                    .map(Self::Mp3)
            }
        }
    }

    fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        match self {
            Self::Wav(w) => w.write_samples_f32(samples).map_err(|e| e.to_string()),
            Self::Mp3(w) => w.write_i16(
                &samples
                    .iter()
                    .map(|s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                    .collect::<Vec<_>>(),
            ),
        }
    }

    fn finish(self) -> Result<(), String> {
        match self {
            Self::Wav(mut w) => w.finalize().map_err(|e| e.to_string()),
            Self::Mp3(w) => w.finalize(),
        }
    }
}

fn write_jingle(
    source: Option<Samples>,
    primary: &mut Output,
    secondary: &mut Option<Output>,
) -> Result<(), String> {
    if let Some(mut samples) = source {
        let silence = [0.0; 4096];
        loop {
            let chunk: Vec<_> = samples.by_ref().take(silence.len()).collect();
            if chunk.is_empty() {
                break;
            }
            primary.write(&chunk)?;
            if let Some(second) = secondary {
                second.write(&silence[..chunk.len()])?;
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn write_podcast_audio(
    path: &Path,
    second: Option<&Path>,
    format: PodcastFormat,
    bitrate: u32,
    buffer: &MixBuffer,
    shared: &SharedState,
    stop: &AtomicBool,
    mut music: PreparedMusic,
) -> Result<(), String> {
    let mut primary = Output::open(path, format, bitrate)?;
    let mut secondary = second
        .map(|p| Output::open(p, format, bitrate))
        .transpose()?;
    let streams = buffer
        .inner
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .system
        .len();
    write_jingle(music.intro.take(), &mut primary, &mut secondary)?;
    while let Some((mic, system)) = buffer.next_chunk(stop) {
        let mut body = if let Some(writer) = &mut secondary {
            writer.write(&system)?;
            mic
        } else {
            mixed_chunk(mic, system, shared, streams)
        };
        music.mix_bed(&mut body)?;
        primary.write(&body)?;
    }
    write_jingle(music.outro.take(), &mut primary, &mut secondary)?;
    primary.finish()?;
    if let Some(writer) = secondary {
        writer.finish()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::podcast_recorder::{SourceKind, frame_ticks};

    fn tone(freq: f32, frame: usize, rate: u32) -> f32 {
        (std::f32::consts::TAU * freq * frame as f32 / rate as f32).sin() * 0.4
    }

    fn tone_file(path: &Path, freq: f32, rate: u32) -> Result<(), String> {
        let mut wav = WavWriter::create(path, rate, 1, 16).map_err(|e| e.to_string())?;
        let samples = (0..rate as usize / 4)
            .map(|i| tone(freq, i, rate))
            .collect::<Vec<_>>();
        wav.write_samples_f32(&samples).map_err(|e| e.to_string())?;
        wav.finalize().map_err(|e| e.to_string())
    }

    // Measure a tone in one channel of the decoded file, away from section boundaries.
    fn amplitude(samples: &[f32], at: f32, freq: f32) -> f32 {
        let start = (at * TARGET_SAMPLE_RATE as f32) as usize;
        let count = TARGET_SAMPLE_RATE as usize / 10;
        let mut sine = 0.0;
        let mut cosine = 0.0;
        for i in 0..count {
            let phase = std::f32::consts::TAU * freq * i as f32 / TARGET_SAMPLE_RATE as f32;
            let value = samples[(start + i) * 2];
            sine += value * phase.sin();
            cosine += value * phase.cos();
        }
        2.0 * sine.hypot(cosine) / count as f32
    }

    #[test]
    #[ignore = "Uses the default Windows audio output and plays a test tone"]
    fn live_monitor_volume_pause_and_single_saved_bed() -> Result<(), String> {
        use crate::podcast_recorder::{RecorderConfig, start_recording};
        use std::{
            thread::sleep,
            time::{Duration, Instant},
        };
        let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
        let bed = folder.path().join("tone.wav");
        tone_file(&bed, 800.0, 32000)?;
        let config = |title: &str| RecorderConfig {
            include_mic: false,
            mic_device_id: String::new(),
            mic_device_name: String::new(),
            mic_gain: 1.0,
            include_system: true,
            split_mic_system: false,
            system_device_id: String::new(),
            system_device_name: String::new(),
            system_gain: 1.0,
            single_app_process_id: None,
            selected_app_process_ids: Vec::new(),
            output_format: PodcastFormat::Wav,
            mp3_bitrate: 128,
            save_folder: folder.path().to_owned(),
            title: Some(title.into()),
            music: Default::default(),
        };
        let mut observed = Vec::new();
        for (enabled, percent) in [(false, 20), (true, 20), (true, 60)] {
            let start = Instant::now();
            let mut tap = config("observer");
            tap.single_app_process_id = Some(std::process::id());
            let observer = start_recording(tap)?;
            sleep(Duration::from_millis(300));
            let mut recording = config("podcast");
            recording.music = PodcastMusic {
                background: Some(bed.clone()),
                volume_percent: percent,
                listen_while_recording: enabled,
                ..Default::default()
            };
            let recorder = start_recording(recording)?;
            let first = start.elapsed().as_secs_f32() + 0.4;
            sleep(Duration::from_millis(900));
            recorder.pause();
            let paused = start.elapsed().as_secs_f32() + 0.2;
            sleep(Duration::from_millis(550));
            recorder.resume();
            let resumed = start.elapsed().as_secs_f32() + 0.4;
            sleep(Duration::from_millis(850));
            let saved = open_audio(&recorder.stop()?)?.collect::<Vec<_>>();
            let stopped = start.elapsed().as_secs_f32() + 0.15;
            sleep(Duration::from_millis(450));
            let output = open_audio(&observer.stop()?)?.collect::<Vec<_>>();
            let levels = [first, paused, resumed, stopped].map(|at| amplitude(&output, at, 800.0));
            let in_file = amplitude(&saved, 0.4, 800.0);
            println!(
                "monitor={enabled}, volume={percent}, active/paused/resumed/stopped={levels:?}, saved={in_file}"
            );
            assert!(levels[1] < 0.004 && levels[3] < 0.004);
            if enabled {
                assert!(levels[0] > 0.005 && (levels[2] / levels[0] - 1.0).abs() < 0.12);
                assert!(
                    (in_file / levels[0] - 1.0).abs() < 0.12,
                    "duplicate or missing bed"
                );
                observed.push(levels[0]);
            } else {
                assert!(levels[0] < 0.004 && levels[2] < 0.004);
                assert!((in_file - 0.08).abs() < 0.005);
            }
        }
        assert!((observed[1] / observed[0] - 3.0).abs() < 0.2);
        Ok(())
    }

    #[test]
    fn saved_podcast_contains_jingles_and_looped_music_only_under_voice() -> Result<(), String> {
        let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
        let intro = folder.path().join("intro.wav");
        let bed = folder.path().join("bed.wav");
        let outro = folder.path().join("outro.wav");
        for (path, freq) in [(&intro, 400.0), (&bed, 800.0), (&outro, 1600.0)] {
            tone_file(path, freq, 32000)?;
        }
        for (ext, format, split) in [
            ("wav", PodcastFormat::Wav, false),
            ("mp3", PodcastFormat::Mp3, false),
            ("wav", PodcastFormat::Wav, true),
        ] {
            let music = PreparedMusic::open(PodcastMusic {
                background: Some(bed.clone()),
                intro: Some(intro.clone()),
                outro: Some(outro.clone()),
                volume_percent: 20,
                listen_while_recording: false,
            })?;
            let buffer = MixBuffer::new(usize::from(split))?;
            buffer.inner.lock().unwrap().timeline.end = Some(
                buffer.origin_qpc + frame_ticks(TARGET_SAMPLE_RATE.into(), TARGET_SAMPLE_RATE),
            );
            for (kind, freq) in [
                (SourceKind::Microphone, 1200.0),
                (SourceKind::System, 2000.0),
            ] {
                if matches!(kind, SourceKind::System) && !split {
                    continue;
                }
                buffer.push(
                    kind,
                    0,
                    buffer.origin_qpc,
                    (0..TARGET_SAMPLE_RATE as usize)
                        .flat_map(|i| [tone(freq, i, TARGET_SAMPLE_RATE); 2])
                        .collect(),
                );
            }
            let file = folder.path().join(format!("result.{ext}"));
            let system = split.then(|| folder.path().join("system.wav"));
            write_podcast_audio(
                &file,
                system.as_deref(),
                format,
                128,
                &buffer,
                &SharedState::new(true, split),
                &AtomicBool::new(true),
                music,
            )?;
            let audio: Vec<_> = open_audio(&file)?.collect();
            let seconds = audio.len() as f32 / (2 * TARGET_SAMPLE_RATE) as f32;
            assert!((seconds - 1.5).abs() < 0.09, "{ext}: {seconds}");
            for (at, expected) in [
                (0.09, 400.0),
                (0.45, 1200.0),
                (1.05, 1200.0),
                (1.35, 1600.0),
            ] {
                assert!(
                    amplitude(&audio, at, expected) > 0.30,
                    "{ext}: {expected} at {at}"
                );
                let bed_level = amplitude(&audio, at, 800.0);
                if expected == 1200.0 {
                    assert!(
                        (0.06..0.10).contains(&bed_level),
                        "{ext}: bed {bed_level} at {at}"
                    );
                } else {
                    assert!(bed_level < 0.01);
                    assert!(amplitude(&audio, at, 1200.0) < 0.01);
                }
            }
            if let Some(system) = system {
                let isolated: Vec<_> = open_audio(&system)?.collect();
                assert_eq!(isolated.len(), audio.len());
                assert!(amplitude(&isolated, 0.5, 2000.0) > 0.35);
                assert!(amplitude(&isolated, 0.5, 800.0) < 0.01);
                assert!(isolated[..8000].iter().all(|v| v.abs() < 0.001));
            }
        }
        Ok(())
    }
}
