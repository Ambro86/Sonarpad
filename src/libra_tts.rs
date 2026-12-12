use crate::settings::{Language, VoiceInfo, settings_dir};
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_YESNO,
};
use windows::core::PCWSTR;

pub const ENABLED: bool = false;

const NAMES: &[&str] = &[
    "Nina", "Sofia", "Aliya", "Omar", "Jon", "Bob", "Maya", "Sam",
];
const MODEL: &str = "https://github.com/Ambro86/Sonarpad-Tools/releases/download/0.7/Libra-TTS-ONNX-FP32-4a7835ad.zip";
const MODEL_HASH: &str = "4a87b5128c5bdc34ae33b529e1f43e56825bd5b1cc6e5feb6feffc597902b47f";
const WORKER: &str = include_str!("../bridge/libra/worker.py");
const RUNTIME: &str = include_str!("../bridge/libra/runtime.json");

pub const LANGUAGES: &[(&str, &str)] = &[
    ("", "options.choice.automatic"),
    ("it", "voice.lang.it"),
    ("en", "voice.lang.en"),
    ("de", "voice.lang.de"),
    ("fr", "voice.lang.fr"),
    ("es", "voice.lang.es"),
    ("pt", "voice.lang.pt"),
    ("ru", "voice.lang.ru"),
    ("ja", "voice.lang.ja"),
    ("ko", "voice.lang.ko"),
    ("zh", "voice.lang.zh"),
    ("hi", "voice.lang.hi"),
    ("pa", "voice.lang.pa"),
    ("ar", "voice.lang.ar"),
    ("id", "voice.lang.id"),
    ("bn", "voice.lang.bn"),
    ("ur", "voice.lang.ur"),
];

pub fn voices() -> Vec<VoiceInfo> {
    if !ENABLED {
        return Vec::new();
    }
    NAMES
        .iter()
        .map(|name| VoiceInfo {
            short_name: name.to_string(),
            locale: String::new(),
            is_multilingual: true,
        })
        .collect()
}

fn directory() -> PathBuf {
    settings_dir().join("libra").join("fp32-4a7835ad-v1")
}

#[derive(Deserialize)]
struct Package {
    url: String,
    sha256: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    unpacked_size: u64,
    #[serde(default)]
    prefix: Option<String>,
}

impl Package {
    fn installation_bytes(&self) -> u64 {
        // Count bytes transferred, read for verification, and written during extraction.
        self.size * 2 + self.unpacked_size
    }
}

fn check_cancel(cancel: &AtomicBool) -> std::io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(std::io::Error::other("cancelled"));
    }
    Ok(())
}

fn unpack(
    pkg: &Package,
    dest: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<(), Box<dyn std::error::Error>> {
    check_cancel(cancel)?;
    let archive = tempfile::NamedTempFile::new_in(dest)?;
    if let Err(error) = crate::curl_client::CurlClient::fetch_iphone_to_file(
        &pkg.url,
        archive.path(),
        0,
        |_| {},
        &mut progress,
        Some(cancel),
    ) {
        check_cancel(cancel)?;
        crate::log_debug(&format!(
            "Libra download: {error}; retrying with HTTP client"
        ));
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;
        let mut response = client.get(&pkg.url).send()?.error_for_status()?;
        let size = response.content_length().unwrap_or(pkg.size);
        crate::google_tts::write_download_body(
            &mut response,
            archive.path(),
            Some(size).filter(|n| *n > 0),
            cancel,
            &mut |pct| progress(size * pct as u64 / 100),
        )?;
    }
    if crate::google_tts::file_sha256_with_progress(archive.path(), Some(cancel), |verified| {
        progress(pkg.size + verified)
    })? != pkg.sha256
    {
        return Err("Libra: SHA-256 mismatch".into());
    }
    let mut buffer = vec![0u8; 256 * 1024];
    let mut zip = zip::ZipArchive::new(archive.reopen()?)?;
    let mut extracted = 0;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let mut path = entry.enclosed_name().ok_or("Invalid ZIP path")?;
        if let Some(prefix) = &pkg.prefix {
            let Ok(relative) = path.strip_prefix(prefix) else {
                continue;
            };
            if !relative.starts_with("libra_tts") && relative != Path::new("LICENSE") {
                continue;
            }
            path = relative;
        }
        let target = dest.join(path);
        fs::create_dir_all(target.parent().ok_or("Invalid ZIP parent")?)?;
        let mut file = File::create(target)?;
        loop {
            check_cancel(cancel)?;
            let n = entry.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            file.write_all(&buffer[..n])?;
            extracted += n as u64;
            progress(2 * pkg.size + extracted);
        }
    }
    Ok(())
}

fn gpu_directory() -> PathBuf {
    directory().join("onnx-gpu-1.23.2")
}

pub fn cuda_download_mb() -> usize {
    let extra = if gpu_directory().is_dir() { 0 } else { 445 };
    extra
        + if crate::tools::faster_whisper_bridge::cuda_runtime_installed() {
            0
        } else {
            1197
        }
}

fn prepare_gpu(
    cancel: &std::sync::Arc<AtomicBool>,
) -> Result<(PathBuf, PathBuf), Box<dyn std::error::Error>> {
    let shared = crate::tools::faster_whisper_bridge::ensure_cuda_runtime(cancel)?;
    let gpu = gpu_directory();
    if !gpu.is_dir() {
        let stage = tempfile::tempdir_in(directory())?;
        for package in
            serde_json::from_str::<Vec<Package>>(include_str!("../bridge/libra/cuda.json"))?
        {
            if cancel.load(Ordering::Acquire) {
                return Err("cancelled".into());
            }
            unpack(&package, stage.path(), cancel, |_| {})?;
        }
        if !gpu.is_dir() {
            fs::rename(stage.path(), &gpu)?;
        }
    }
    Ok((gpu, shared))
}

fn install(
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize),
) -> Result<(), Box<dyn std::error::Error>> {
    let dest = directory();
    let parent = dest.parent().ok_or("Invalid Libra directory")?;
    fs::create_dir_all(parent)?;
    let stage = tempfile::tempdir_in(parent)?;
    let runtime = stage.path().join("runtime");
    let model = stage.path().join("model");
    fs::create_dir(&runtime)?;
    fs::create_dir(&model)?;
    let runtime_packages = serde_json::from_str::<Vec<Package>>(RUNTIME)?;
    let model_package = Package {
        url: MODEL.into(),
        sha256: MODEL_HASH.into(),
        prefix: None,
        size: 1_048_829_734,
        unpacked_size: 1_753_602_519,
    };
    let total = model_package.installation_bytes()
        + runtime_packages
            .iter()
            .map(Package::installation_bytes)
            .sum::<u64>();
    let mut completed = 0;
    let mut last_pct = 0;
    for (pkg, folder) in runtime_packages
        .iter()
        .map(|pkg| (pkg, &runtime))
        .chain(std::iter::once((&model_package, &model)))
    {
        unpack(pkg, folder, cancel, |bytes| {
            let percent = (((completed + bytes.min(pkg.installation_bytes())) * 100 / total)
                as usize)
                .min(99);
            if percent > last_pct {
                last_pct = percent;
                progress(percent);
            }
        })?;
        completed += pkg.installation_bytes();
    }
    check_cancel(cancel)?;
    if !dest.is_dir() {
        fs::rename(stage.path(), &dest)?;
    }
    progress(100);
    Ok(())
}

fn install_with_progress(owner: HWND, language: Language) -> Result<(), String> {
    use crate::app_windows::podcast_save_window as dialog;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, MSG, PostQuitMessage, TranslateMessage,
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let labels = dialog::SaveDialogLabels {
        title: "Libra TTS".into(),
        in_progress: crate::i18n::tr(language, "libra.download_progress"),
        cancel: crate::i18n::tr(language, "podcast.save.cancel"),
        cancel_confirm: String::new(),
    };
    let hwnd = dialog::open_with_labels_and_status_field(owner, language, labels, true, true);
    if hwnd.0 == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    dialog::set_task_cancel_flag(hwnd, cancel.clone());
    dialog::disable_fake_progress(hwnd);
    dialog::keep_window_title_static(hwnd);
    dialog::enable_accessible_progress_context(hwnd);
    dialog::focus_primary_control(hwnd);
    let target = hwnd.0;
    std::thread::scope(|scope| {
        let flag = cancel.clone();
        let worker = scope.spawn(move || {
            let result = install(&flag, |pct| {
                let _posted = crate::post_message_w_safe(
                    HWND(target),
                    dialog::WM_PODCAST_SAVE_PROGRESS,
                    WPARAM(pct),
                    LPARAM(0),
                );
            })
            .map_err(|e| {
                if flag.load(Ordering::Acquire) {
                    "cancelled".into()
                } else {
                    e.to_string()
                }
            });
            let _posted = crate::post_message_w_safe(
                HWND(target),
                dialog::WM_PODCAST_SAVE_DONE,
                WPARAM(0),
                LPARAM(0),
            );
            result
        });
        let mut msg = MSG::default();
        while crate::is_window_handle_valid(hwnd) {
            let status = unsafe { GetMessageW(&mut msg, HWND(0), 0, 0) }.0;
            if status <= 0 {
                if status == 0 {
                    unsafe { PostQuitMessage(msg.wParam.0 as i32) };
                }
                break;
            }
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_TIMER
                && worker.is_finished()
            {
                break;
            }
            if (msg.hwnd == hwnd || crate::is_child_safe(hwnd, msg.hwnd))
                && dialog::handle_navigation(hwnd, &msg)
            {
                continue;
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        cancel.store(true, Ordering::Release);
        if crate::is_window_handle_valid(hwnd) {
            crate::log_if_err!(crate::destroy_window_safe(hwnd));
        }
        worker
            .join()
            .map_err(|_| "Libra installer stopped".to_string())?
    })
}

static INSTALLING: AtomicBool = AtomicBool::new(false);
static INSTALL_ERROR: Mutex<Option<String>> = Mutex::new(None);

pub fn request_install(owner: HWND, language: Language) -> bool {
    if !ENABLED {
        return false;
    }
    if directory().is_dir() {
        preload(crate::settings::load_settings().libra_cuda_enabled);
        return true;
    }
    if INSTALLING.swap(true, Ordering::AcqRel) {
        return true;
    }
    let message = crate::to_wide(&crate::i18n::tr(language, "libra.download"));
    if crate::message_box_modal(
        owner,
        PCWSTR(message.as_ptr()),
        windows::core::w!("Libra TTS"),
        MB_YESNO | MB_ICONQUESTION,
    ) != IDYES
    {
        INSTALLING.store(false, Ordering::Release);
        return false;
    }
    *INSTALL_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let result = install_with_progress(owner, language);
    *INSTALL_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = result.as_ref().err().cloned();
    INSTALLING.store(false, Ordering::Release);
    if let Err(error) = &result
        && error != "cancelled"
    {
        let text = crate::to_wide(error);
        crate::message_box_modal(
            owner,
            PCWSTR(text.as_ptr()),
            windows::core::w!("Libra TTS"),
            MB_OK | MB_ICONERROR,
        );
    }
    if result.is_ok() {
        preload(crate::settings::load_settings().libra_cuda_enabled);
    }
    result.is_ok()
}

struct Worker {
    requested_gpu: bool,
    using_gpu: bool,
    child: Child,
    input: ChildStdin,
    replies: mpsc::Receiver<String>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        if let Err(error) = self.child.kill() {
            crate::log_debug(&format!("Libra worker termination: {error}"));
        }
        if let Err(error) = self.child.wait() {
            crate::log_debug(&format!("Libra worker exit: {error}"));
        }
    }
}
impl Worker {
    fn start(
        dir: &Path,
        requested_gpu: bool,
        gpu: Option<(PathBuf, PathBuf)>,
    ) -> std::io::Result<Self> {
        let using_gpu = gpu.is_some();
        let mut command = Command::new(dir.join("runtime/python.exe"));
        command.args(["-u", "-c", WORKER]).arg(dir.join("model"));
        if let Some((provider, shared)) = gpu {
            command.arg(provider).arg(shared);
            // External initializers are read from the pinned predictor in this directory.
            let graphs = dir.join("model/onnx");
            let batch = graphs.join("predictor_batch_v1.onnx");
            let metadata = include_bytes!("../bridge/libra/predictor_batch_v1.onnx");
            if fs::read(&batch).ok().as_deref() != Some(metadata.as_slice()) {
                let result = (|| -> std::io::Result<()> {
                    let mut file = tempfile::NamedTempFile::new_in(&graphs)?;
                    file.write_all(metadata)?;
                    file.persist(&batch)?;
                    Ok(())
                })();
                if let Err(error) = result {
                    crate::log_debug(&format!("Libra batch graph unavailable: {error}"));
                }
            }
        }
        let mut child = command
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| std::io::Error::other("Libra worker stdin unavailable"))?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| std::io::Error::other("Libra worker stdout unavailable"))?;
        let (tx, replies) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            requested_gpu,
            using_gpu,
            child,
            input,
            replies,
        })
    }
}
static WORKER_SLOT: Mutex<Option<Worker>> = Mutex::new(None);
fn ensure_worker(
    slot: &mut Option<Worker>,
    dir: &Path,
    requested_gpu: bool,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    if slot
        .as_ref()
        .is_none_or(|w| w.requested_gpu != requested_gpu)
    {
        *slot = None;
        let driver = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .is_some_and(|p| p.join("System32/nvcuda.dll").is_file());
        let gpu = if requested_gpu && driver {
            match prepare_gpu(cancel) {
                Ok(paths) => Some(paths),
                Err(error) => {
                    crate::log_debug(&format!("Libra GPU setup: {error}; using CPU"));
                    None
                }
            }
        } else {
            None
        };
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled".into());
        }
        crate::log_debug(if gpu.is_some() {
            "Libra: starting CUDA worker"
        } else {
            "Libra: starting CPU worker"
        });
        *slot = Some(Worker::start(dir, requested_gpu, gpu).map_err(|e| e.to_string())?);
    }
    Ok(())
}

pub fn preload_if_selected(settings: &crate::settings::AppSettings) {
    if !ENABLED || settings.tts_engine != crate::settings::TtsEngine::Libra {
        return;
    }
    preload(settings.libra_cuda_enabled);
}

fn preload(cuda: bool) {
    let dir = directory();
    if !dir.is_dir() {
        return;
    }
    if let Ok(mut slot) = WORKER_SLOT.try_lock()
        && slot
            .as_ref()
            .is_none_or(|worker| worker.requested_gpu != cuda)
    {
        let gpu = if cuda {
            let provider = gpu_directory();
            let shared = crate::tools::faster_whisper_bridge::cuda_runtime_dir();
            if !provider.is_dir() || !crate::tools::faster_whisper_bridge::cuda_runtime_installed()
            {
                return;
            }
            Some((provider, shared))
        } else {
            None
        };
        match Worker::start(&dir, cuda, gpu) {
            Ok(worker) => {
                *slot = Some(worker);
                crate::log_debug("Libra: preloading installed model");
            }
            Err(error) => crate::log_debug(&format!("Libra preload: {error}")),
        }
    }
}

pub fn synthesize(
    text: &str,
    voice: &str,
    tuning: crate::settings::TtsTuning,
    language: Language,
    selected_language: Option<&str>,
    cancel: &std::sync::Arc<AtomicBool>,
) -> Result<Vec<u8>, String> {
    synthesize_with_output(
        text,
        voice,
        tuning,
        language,
        selected_language,
        cancel,
        None,
    )
}

type PcmCallback<'a> = dyn FnMut(Vec<u8>, u64) -> Result<(), String> + 'a;

pub(crate) fn synthesize_with_output(
    text: &str,
    voice: &str,
    tuning: crate::settings::TtsTuning,
    language: Language,
    selected_language: Option<&str>,
    cancel: &Arc<AtomicBool>,
    on_pcm: Option<&mut PcmCallback<'_>>,
) -> Result<Vec<u8>, String> {
    let mut wavs = synthesize_jobs(
        &[(text, voice, tuning)],
        language,
        selected_language,
        cancel,
        on_pcm,
    )?;
    Ok(wavs.pop().unwrap_or_default())
}

pub(crate) fn synthesize_batch(
    items: &[(&str, &str, crate::settings::TtsTuning)],
    language: Language,
    selected_language: Option<&str>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<Vec<u8>>, String> {
    synthesize_jobs(items, language, selected_language, cancel, None)
}

fn synthesize_jobs(
    items: &[(&str, &str, crate::settings::TtsTuning)],
    language: Language,
    selected_language: Option<&str>,
    cancel: &Arc<AtomicBool>,
    mut on_pcm: Option<&mut PcmCallback<'_>>,
) -> Result<Vec<Vec<u8>>, String> {
    if !ENABLED {
        return Err("Libra TTS is not available".into());
    }
    for &(_, voice, _) in items {
        if !NAMES.iter().any(|name| name.eq_ignore_ascii_case(voice)) {
            return Err(format!("Libra: unknown voice {voice}"));
        }
    }
    let mut slot = loop {
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled".into());
        }
        match WORKER_SLOT.try_lock() {
            Ok(slot) => break slot,
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    if cancel.load(Ordering::Acquire) {
        return Err("cancelled".into());
    }
    let dir = directory();
    if !dir.is_dir() {
        if !request_install(HWND(0), language) {
            cancel.store(true, Ordering::Release);
            return Err("cancelled".into());
        }
        while INSTALLING.load(Ordering::Acquire) {
            if cancel.load(Ordering::Acquire) {
                return Err("cancelled".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if !dir.is_dir() {
            return Err(INSTALL_ERROR
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
                .unwrap_or_else(|| "cancelled".into()));
        }
    }
    let settings = crate::settings::load_settings();
    let requested_gpu = settings.libra_cuda_enabled;
    ensure_worker(&mut slot, &dir, requested_gpu, cancel)?;
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = temp.path().join("speech.wav");
    let preference = selected_language
        .map(str::to_owned)
        .unwrap_or(settings.libra_tts_language);
    let language_code = if preference.is_empty() {
        crate::audio_description::language_code(language)
    } else {
        &preference
    };
    let streaming = on_pcm.is_some();
    let paths: Vec<_> = (0..items.len())
        .map(|i| temp.path().join(format!("speech{i}.wav")))
        .collect();
    let mut jobs: Vec<_> = items.iter().zip(&paths)
        .map(|((text, voice, tuning), output)| serde_json::json!({
            "text": text, "voice": voice, "rate": tuning.rate, "pitch": tuning.pitch,
            "volume": tuning.volume, "language": language_code, "output": output, "stream": streaming
        }))
        .collect();
    let job = if jobs.len() == 1 {
        jobs.remove(0)
    } else {
        serde_json::json!({"items": jobs, "output": path})
    };
    render_job(&mut slot, &dir, requested_gpu, &job, cancel, &mut on_pcm)?;
    if streaming {
        return Ok(Vec::new());
    }
    paths
        .iter()
        .map(fs::read)
        .collect::<std::io::Result<_>>()
        .map_err(|e| e.to_string())
}

fn render_job(
    slot: &mut Option<Worker>,
    dir: &Path,
    requested_gpu: bool,
    job: &serde_json::Value,
    cancel: &AtomicBool,
    on_pcm: &mut Option<&mut PcmCallback<'_>>,
) -> Result<(), String> {
    let worker = slot.as_mut().ok_or("Libra worker unavailable")?;
    let mut emitted = false;
    let result = worker.render(job, cancel, on_pcm, &mut emitted);
    if result.is_ok() && cancel.load(Ordering::Acquire) {
        return Err("cancelled".into());
    }
    if let Err(error) = result {
        let retry_cpu = worker.using_gpu && !emitted && !cancel.load(Ordering::Acquire);
        *slot = None;
        if !retry_cpu {
            return Err(error);
        }
        crate::log_debug(&format!(
            "Libra CUDA synthesis failed: {error}; retrying this segment on CPU"
        ));
        let mut cpu = Worker::start(dir, requested_gpu, None).map_err(|e| e.to_string())?;
        cpu.render(job, cancel, on_pcm, &mut emitted)?;
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled".into());
        }
        *slot = Some(cpu);
    }
    Ok(())
}

impl Worker {
    fn render(
        &mut self,
        job: &serde_json::Value,
        cancel: &AtomicBool,
        on_pcm: &mut Option<&mut PcmCallback<'_>>,
        emitted: &mut bool,
    ) -> Result<(), String> {
        writeln!(self.input, "{job}").map_err(|e| e.to_string())?;
        let mut stop_requested = None;
        loop {
            if cancel.load(Ordering::Acquire) {
                let since = match stop_requested {
                    Some(since) => since,
                    None => {
                        let output = job["output"].as_str().ok_or("Libra output missing")?;
                        fs::write(Path::new(output).with_extension("cancel"), [])
                            .map_err(|e| e.to_string())?;
                        *stop_requested.insert(std::time::Instant::now())
                    }
                };
                if since.elapsed() >= Duration::from_secs(8) {
                    return Err("cancelled".into());
                }
            }
            match self.replies.recv_timeout(Duration::from_millis(50)) {
                Ok(line) => {
                    let reply: serde_json::Value =
                        serde_json::from_str(&line).map_err(|e| e.to_string())?;
                    if stop_requested.is_some() && reply["error"].as_str() == Some("cancelled") {
                        return Ok(());
                    }
                    if let Some(error) = reply["error"].as_str() {
                        return Err(error.into());
                    }
                    if let Some(encoded) = reply["pcm"].as_str() {
                        if stop_requested.is_none() {
                            use base64::Engine;
                            let bytes = base64::engine::general_purpose::STANDARD
                                .decode(encoded)
                                .map_err(|e| e.to_string())?;
                            let expected = reply["expected_samples"]
                                .as_u64()
                                .ok_or("Missing Libra duration")?;
                            if bytes.is_empty() || !bytes.len().is_multiple_of(2) {
                                return Err("Invalid Libra PCM block".into());
                            }
                            *emitted = true;
                            on_pcm.as_mut().ok_or("Unexpected Libra audio block")?(
                                bytes, expected,
                            )?;
                        }
                        continue;
                    }
                    if reply["ok"] != true {
                        return Err("Unexpected Libra synthesis reply".into());
                    }
                    if let Some(mode) = reply["batch_mode"].as_str() {
                        crate::log_debug(&format!("Libra batch synthesis mode: {mode}"));
                    }
                    return Ok(());
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("Libra synthesis process exited".into());
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::TtsEngine;
    use crate::tts_engine::*;
    use std::sync::Arc;

    #[test]
    fn retired_libra_is_not_offered_or_started() {
        assert!(!ENABLED);
        assert!(voices().is_empty());
        assert!(!request_install(HWND(0), Language::English));
        let cancel = Arc::new(AtomicBool::new(false));
        assert!(
            synthesize(
                "Test",
                "Maya",
                Default::default(),
                Language::English,
                Some("it"),
                &cancel
            )
            .is_err()
        );
        assert!(WORKER_SLOT.lock().unwrap().is_none());
    }

    #[test]
    fn libra_dialogue_voices_and_cursor_offsets_survive_profile_round_trip() {
        use crate::settings::{
            AppSettings, TtsTuning, set_tts_tuning_for_engine, tts_tuning_for_engine,
        };
        let mut settings = AppSettings {
            use_dialogue_voice: true,
            dialogue_tts_engine: TtsEngine::Libra,
            dialogue_voice: "Aliya".into(),
            dialogue_use_secondary_voice: true,
            dialogue_secondary_tts_engine: TtsEngine::Libra,
            dialogue_secondary_voice: "Jon".into(),
            dialogue_opening_quote: "«".into(),
            dialogue_closing_quote: "»".into(),
            ..Default::default()
        };
        let tuning = TtsTuning::new(-15, 3, 70);
        set_tts_tuning_for_engine(&mut settings, TtsEngine::Libra, tuning);
        let saved: AppSettings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(tts_tuning_for_engine(&saved, TtsEngine::Libra) == tuning);
        let text = "«Ciao!» disse. «A domani.»";
        let tagged = crate::dialogue_voice::apply_dialogue_tags_from_settings(text, &saved);
        let chunks = split_into_tts_chunks(&tagged, false, &[], TtsEngine::Edge);
        assert_eq!(
            chunks.iter().map(|c| c.original_len).sum::<usize>(),
            text.encode_utf16().count()
        );
        for expected in ["Aliya", "Jon"] {
            assert!(
                chunks
                    .iter()
                    .filter_map(|c| c.override_voice.as_ref())
                    .any(|v| v.engine == TtsEngine::Sapi5 && v.voice == expected)
            );
        }
    }

    #[test]
    #[ignore = "requires an installed model and a physical NVIDIA GPU"]
    fn libra_cuda_renders_and_retries_the_same_segment_on_cpu() {
        let cancel = Arc::new(AtomicBool::new(false));
        let paths = prepare_gpu(&cancel).unwrap();
        let dir = directory();
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("speech.wav");
        let job = serde_json::json!({"text":"Oggi splende il sole.", "voice":"Nina",
            "volume":100, "rate":0, "pitch":0, "language":"it", "output":output});
        let mut slot = Some(Worker::start(&dir, true, Some(paths)).unwrap());
        render_job(&mut slot, &dir, true, &job, &cancel, &mut None).unwrap();
        assert!(slot.as_ref().unwrap().using_gpu);
        assert!(fs::metadata(&output).unwrap().len() > 24000);
        fs::remove_file(&output).unwrap();
        // Simulate a provider exiting between two segments of a book.
        slot.as_mut().unwrap().child.kill().unwrap();
        slot.as_mut().unwrap().child.wait().unwrap();
        render_job(&mut slot, &dir, true, &job, &cancel, &mut None).unwrap();
        assert!(!slot.as_ref().unwrap().using_gpu);
        assert!(fs::metadata(&output).unwrap().len() > 24000);
    }

    #[test]
    #[ignore = "requires an installed Libra model in the isolated test profile"]
    fn libra_batched_book_preserves_voice_order_and_explicit_pauses() {
        assert!(std::env::var_os("SONARPAD_FOLDER_TEST_ROOT").is_some());
        let text = r#"Il sole sorge. <voice engine="libra" voice="Omar" rate="15" pitch="2" volume="75">Sono pronto.</voice> <pause ms="375"/> La porta si apre. Arriva il treno."#;
        let chunks = split_into_tts_chunks(text, false, &[], TtsEngine::Libra);
        assert!(chunks.iter().any(|chunk| chunk.pause_ms == Some(375)));
        let temp = tempfile::tempdir().unwrap();
        let render = |selected: &[TtsChunk], path: &Path| {
            let options = AudiobookCommonOptions {
                voice: "Nina",
                output: path,
                progress_hwnd: HWND(0),
                cancel: Arc::new(AtomicBool::new(false)),
                language: Language::Italian,
                part_naming_mode: Default::default(),
                part_announcement_mode: Default::default(),
                audiobook_title: "",
                audiobook_bitrate_kbps: 96,
                rate: 0,
                pitch: 0,
                volume: 100,
                sapi4_threads: None,
            };
            let mut progress = 0;
            render_mixed_audiobook_part(
                selected,
                &mut progress,
                path,
                &options,
                &MixedAudiobookConfig {
                    main_engine: TtsEngine::Libra,
                },
            )
            .unwrap();
            assert_eq!(progress, selected.len());
        };
        let batched = temp.path().join("batch.wav");
        render(&chunks, &batched);
        let parts: Vec<_> = chunks
            .iter()
            .enumerate()
            .map(|(i, chunk)| {
                let path = temp.path().join(format!("part{i}.wav"));
                render(std::slice::from_ref(chunk), &path);
                path
            })
            .collect();
        let reference = temp.path().join("reference.wav");
        crate::audio_utils::join_wav_files(&parts, &reference).unwrap();
        assert!(
            fs::read(batched).unwrap() == fs::read(reference).unwrap(),
            "The assembled audiobook must preserve each segment and pause in order"
        );
    }

    #[test]
    #[ignore = "downloads the original model and runtime into the isolated test profile"]
    fn libra_installs_and_renders_tagged_book() {
        if !directory().is_dir() {
            install(&AtomicBool::new(false), |_| {}).unwrap();
        }
        crate::embedded_deps::extract_all().unwrap();
        let text = r#"Inizia la storia. <voice engine="libra" voice="Omar" rate="15" pitch="2" volume="75">Sono pronto.</voice> A domani."#;
        let chunks = split_into_tts_chunks(text, false, &[], TtsEngine::Libra);
        let voice = chunks
            .iter()
            .find_map(|c| c.override_voice.as_ref())
            .unwrap();
        assert_eq!(voice.engine, TtsEngine::Libra);
        assert_eq!(voice.voice, "Omar");
        assert_eq!(
            (voice.rate, voice.pitch, voice.volume),
            (Some(15), Some(2), Some(75))
        );
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("libra.mp3");
        let options = AudiobookCommonOptions {
            voice: "Sofia",
            output: &output,
            progress_hwnd: HWND(0),
            cancel: Arc::new(AtomicBool::new(false)),
            language: Language::Italian,
            part_naming_mode: Default::default(),
            part_announcement_mode: Default::default(),
            audiobook_title: "",
            audiobook_bitrate_kbps: 96,
            rate: 0,
            pitch: 0,
            volume: 100,
            sapi4_threads: None,
        };
        let mut progress = 0;
        render_mixed_audiobook_part(
            &chunks,
            &mut progress,
            &output,
            &options,
            &MixedAudiobookConfig {
                main_engine: TtsEngine::Libra,
            },
        )
        .unwrap();
        assert_eq!(progress, chunks.len());
        assert!(mp3_duration::from_path(output).unwrap().as_secs_f32() > 1.0);
    }
}
