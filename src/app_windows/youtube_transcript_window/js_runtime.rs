use super::{compare_versions, download_tool_with_progress, settings_dir, stream_task_responsive};
use std::cmp::Ordering;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;

// Pin the archive and its GitHub release digest together.
#[cfg(target_arch = "aarch64")]
const DENO: (&str, &str) = (
    "https://github.com/denoland/deno/releases/download/v2.9.10/deno-aarch64-pc-windows-msvc.zip",
    "e596785f62cff5b634258f31b09bb13dc4ed5d545e8a6daad387d48821ca009f",
);
#[cfg(not(target_arch = "aarch64"))]
const DENO: (&str, &str) = (
    "https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip",
    "a450f28de01bcad49005eb4a1963883e871c19a0a1f642292882e5d079f3482d",
);

fn compatible(name: &str, output: &str) -> bool {
    let (version, minimum) = match name {
        "deno" => (
            output
                .strip_prefix("deno ")
                .and_then(|v| v.split_whitespace().next()),
            "2.3.0",
        ),
        "node" => (output.trim().strip_prefix('v'), "22.0.0"),
        _ => return false,
    };
    version
        .and_then(|v| compare_versions(v, minimum))
        .is_some_and(|ord| ord != Ordering::Less)
}

fn probe(name: &str, path: &Path) -> Option<String> {
    if !path.is_file() || !path.is_absolute() {
        return None;
    }
    let output = Command::new(path)
        .arg("--version")
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() || !compatible(name, &String::from_utf8_lossy(&output.stdout)) {
        return None;
    }
    crate::log_debug(&format!("YouTube yt-dlp JavaScript runtime: {name}"));
    Some(format!("{name}:{}", path.display()))
}

fn install_deno(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let staging = tempfile::tempdir_in(dir).map_err(|e| e.to_string())?;
    let archive = staging.path().join("deno.zip");
    crate::log_debug("YouTube: downloading Deno 2.9.10 for yt-dlp");
    download_tool_with_progress(DENO.0, &archive, |_| {})?;
    let hash = crate::google_tts::file_sha256_with_progress(&archive, None, |_| {})?;
    if hash != DENO.1 {
        return Err("Deno archive SHA-256 mismatch".into());
    }
    let file = std::fs::File::open(&archive).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut entry = zip.by_name("deno.exe").map_err(|e| e.to_string())?;
    let exe = staging.path().join("deno.exe");
    {
        let mut output = std::fs::File::create(&exe).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut output).map_err(|e| e.to_string())?;
    }
    std::fs::rename(exe, dir.join("deno.exe")).map_err(|e| e.to_string())
}

fn resolve() -> Option<String> {
    let dir = settings_dir();
    let local = dir.join("deno.exe");
    if let Some(runtime) = probe("deno", &local) {
        return Some(runtime);
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for name in ["deno", "node"] {
        let exe = format!("{name}.exe");
        for folder in std::env::split_paths(&path) {
            if let Some(runtime) = probe(name, &folder.join(&exe)) {
                return Some(runtime);
            }
        }
    }
    if let Err(error) = install_deno(&dir) {
        crate::log_debug(&format!(
            "YouTube Deno unavailable, keeping yt-dlp defaults: {error}"
        ));
        return None;
    }
    probe("deno", &local)
}

// Keep the first download off the UI thread, including when a title probe runs
// before MPV. Concurrent requests share the same attempt, even if it fails.
pub(crate) fn argument(parent: HWND) -> Option<&'static str> {
    static RUNTIME: OnceLock<Option<String>> = OnceLock::new();
    if cfg!(test) {
        return None;
    }
    if let Some(value) = RUNTIME.get() {
        return value.as_deref();
    }
    let init = || RUNTIME.get_or_init(resolve).as_deref();
    if unsafe { GetActiveWindow() }.0 == 0 {
        return init();
    }
    stream_task_responsive(
        parent,
        "stream_audio.prompt_title",
        "podcasts.loading",
        || Ok(init()),
    )
    .unwrap_or_else(|err| {
        crate::log_debug(&format!("YouTube runtime setup failed: {err}"));
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ytdlp_runtime_versions() {
        assert!(compatible(
            "deno",
            "deno 2.3.0 (stable, x86_64-pc-windows-msvc)\nv8 1"
        ));
        assert!(!compatible("deno", "deno 2.2.9"));
        assert!(compatible("node", "v22.0.0\r\n"));
        assert!(!compatible("node", "v20.19.0"));
        assert!(!compatible("node", "unknown"));
    }

    #[test]
    #[ignore = "Downloads the official Deno archive to a temporary directory"]
    fn ytdlp_deno_install() {
        let tmp = tempfile::tempdir().unwrap();
        install_deno(tmp.path()).unwrap();
        assert!(probe("deno", &tmp.path().join("deno.exe")).is_some());
    }
}
