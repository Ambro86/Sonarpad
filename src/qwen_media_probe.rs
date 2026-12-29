//! Manual, offline fixture preparation for bridge/tests/prova_qwen_8khz.py.
use super::{MediaPart, dimensions, video};
use crate::ffmpeg_export::{
    self as export, ConvertAudioFormat, ConvertAudioQuality, ConvertAudioSettings,
};
use crate::ffmpeg_source::FfmpegSource;
use rodio::{Source, source::UniformSourceIterator};
use std::{
    env,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[test]
#[ignore = "manual Qwen media probe, requires an explicit local source"]
fn prepare_qwen_8khz_sample() -> Result<(), String> {
    let setting = |key| env::var(key).map_err(|_| format!("Missing {key}"));
    let source = PathBuf::from(setting("QWEN_TEST_FILE")?);
    let dir = PathBuf::from(setting("QWEN_TEST_DIR")?);
    if !source.is_file() || !dir.is_dir() {
        return Err("File o cartella temporanea non disponibile".into());
    }
    let start = setting("QWEN_TEST_START")?
        .parse::<f64>()
        .map_err(|_| "Inizio non valido")?;
    let length = setting("QWEN_TEST_LENGTH")?
        .parse::<f64>()
        .map_err(|_| "Durata non valida")?;
    prepare_sample(&source, &dir, start, length)
}

fn prepare_sample(source: &Path, dir: &Path, start: f64, length: f64) -> Result<(), String> {
    let duration = export::media_duration_seconds(source).ok_or("Durata sconosciuta")?;
    if !duration.is_finite()
        || !(0.0..duration).contains(&start)
        || !length.is_finite()
        || length < 0.0
    {
        return Err("Intervallo fuori dal filmato".into());
    }
    let end = if length == 0.0 {
        duration
    } else {
        (start + length).min(duration)
    };
    let (w, h) = dimensions(source)?;
    if w <= 0 || h <= 0 {
        return Err("Dimensioni video non valide".into());
    }
    let scale = (320.0 / w.max(h) as f64)
        .min(180.0 / w.min(h) as f64)
        .min(1.0);
    let even = |n| (((n as f64 * scale).round() as i32) & !1).max(2);
    let size = (even(w), even(h));
    let work = tempfile::tempdir_in(dir).map_err(|e| e.to_string())?;
    let video_path = work.path().join("video.mp4");
    let wav = work.path().join("audio.wav");
    let aac = work.path().join("audio.m4a");
    let output = dir.join("probe.mp4");
    if output.exists() {
        return Err("File di prova già presente".into());
    }
    let audio = FfmpegSource::try_new_at(source, start, None, None)?;
    let mono = UniformSourceIterator::new(audio, 1, 8000);
    let mut writer = hound::WavWriter::create(
        &wav,
        hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .map_err(|e| e.to_string())?;
    for sample in mono.take(((end - start) * 8000.0).round() as usize) {
        writer
            .write_sample((sample.clamp(-1.0, 1.0) * 32767.0).round() as i16)
            .map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())?;
    export::convert_audio_file(
        &wav,
        &aac,
        &ConvertAudioSettings {
            format: ConvertAudioFormat::Aac,
            quality: ConvertAudioQuality::BitrateKbps(24),
        },
        None,
        None,
    )?;
    video::encode_video_sized(
        source,
        &video_path,
        &[MediaPart {
            start,
            end,
            keep: true,
        }],
        0,
        Some(size),
        &AtomicBool::new(false),
        &mut |_| {},
        true,
    )?;
    export::remux_media_file_to_mp4_with_external_audio_stream(
        &video_path,
        &aac,
        &output,
        None,
        None,
    )?;
    let check = FfmpegSource::try_new_at(&output, 0.0, None, None)?;
    let actual =
        export::media_duration_seconds(&output).ok_or("Durata del campione sconosciuta")?;
    let frames = video::inspect_test_frames(&output, true)?.len();
    if frames != ((end - start) * 5.0).round().max(1.0) as usize
        || check.sample_rate() != 8000
        || check.channels() != 1
        || dimensions(&output)? != size
        || (actual - (end - start)).abs() > 0.4
    {
        return Err("Controllo finale del campione non riuscito".into());
    }
    println!(
        "QWEN_SAMPLE {:.3} {:.3} {} {} {} {} gray5 {frames}",
        start,
        end,
        size.0,
        size.1,
        check.sample_rate(),
        check.channels()
    );
    Ok(())
}

#[test]
fn qwen_gray_sample_retains_tone_and_brightness_changes() -> Result<(), String> {
    let (dir, _, source) = super::super::tests::fixtures();
    prepare_sample(&source, &dir, 1.0, 4.0)?;
    let output = dir.join("probe.mp4");
    let frames = video::inspect_test_frames(&output, true)?;
    let pcm: Vec<_> = FfmpegSource::try_new_at(&output, 0.0, None, None)?.collect();
    assert_eq!(frames.len(), 20);
    for (index, luminance, hz) in [(2, 81.0, 440), (10, 145.0, 880), (17, 41.0, 1320)] {
        let start = index * 1600;
        let frequency = pcm[start..start + 1600]
            .windows(2)
            .filter(|s| s[0] <= 0.0 && s[1] > 0.0)
            .count() as i32
            * 5;
        println!("Frame {index}: luma {:.1}, {frequency} Hz", frames[index].2);
        assert!((frames[index].2 - luminance).abs() < 5.0);
        assert!((frequency - hz).abs() < 15);
    }
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
    Ok(())
}
