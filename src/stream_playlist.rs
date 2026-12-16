//! A streaming queue owns only catalogue entries and the next direct resolution.
//! mpv startup, audio tracks, downloads and the player tab use the single-video path.
use super::*;
use crate::app_windows::youtube_transcript_window as tube;

pub(crate) type Resolution = Result<(String, Option<String>, String), String>;

pub(crate) struct Track {
    pub url: String,
    pub title: String,
    pub remember: Box<dyn Fn(HWND) + Send>,
}

pub(crate) struct Batch {
    pub tracks: Vec<Track>,
    pub more: Option<Box<dyn FnOnce() -> Result<Batch, String> + Send>>,
}

struct Prepared {
    index: usize,
    video: bool,
    worker: std::thread::JoinHandle<Resolution>,
}

pub(crate) struct Playlist {
    batch: Batch,
    current: Option<usize>,
    prepared: Option<Prepared>,
    path: PathBuf,
}

impl Playlist {
    fn adjacent(&self, previous: bool) -> Option<usize> {
        if previous {
            self.current?.checked_sub(1)
        } else {
            let index = self.current.map_or(0, |i| i + 1);
            (index < self.batch.tracks.len() || self.batch.more.is_some()).then_some(index)
        }
    }

    fn extend(&mut self, next: Batch) {
        self.batch.tracks.extend(next.tracks);
        self.batch.more = next.more;
    }

    fn resolve(&mut self, index: usize, video: bool) -> Resolution {
        if let Some(p) = self.prepared.take()
            && p.index == index
            && p.video == video
            && let Ok(result) = p.worker.join()
        {
            return result;
        }
        let watch = sonartube::direct_watch_url(&self.batch.tracks[index].url, false)
            .ok_or("Invalid video URL")?;
        sonarmusic::resolve_playback_with_title(&watch, video)
    }

    fn prepare_next(&mut self, video: bool) {
        let Some(index) = self.adjacent(false) else {
            return;
        };
        let Some(track) = self.batch.tracks.get(index) else {
            return;
        };
        let Some(url) = sonartube::direct_watch_url(&track.url, false) else {
            return;
        };
        self.prepared = std::thread::Builder::new()
            .name("playlist-next".into())
            .spawn(move || sonarmusic::resolve_playback_with_title(&url, video))
            .ok()
            .map(|worker| Prepared {
                index,
                video,
                worker,
            });
    }
}

pub(crate) fn is_player_tab(hwnd: HWND, url: &str) -> bool {
    with_state(hwnd, |s| {
        s.docs.get(s.current).is_some_and(|doc| {
            is_remote_mpv_player_document(doc) && doc.path.as_deref() == Some(Path::new(url))
        })
    })
    .unwrap_or(false)
}

pub(crate) fn has_next(hwnd: HWND) -> bool {
    with_state(hwnd, |s| {
        s.stream_playlist
            .as_ref()
            .and_then(|q| q.adjacent(false))
            .is_some()
    })
    .unwrap_or(false)
}

pub(crate) fn start(hwnd: HWND, batch: Batch, path: PathBuf) {
    play(
        hwnd,
        Playlist {
            batch,
            path,
            current: None,
            prepared: None,
        },
        0,
        false,
    );
}

pub(crate) fn step(hwnd: HWND, previous: bool) -> bool {
    // Take ownership before pumping window messages. A nested timer cannot advance twice.
    let Some(queue) = with_state(hwnd, |s| s.stream_playlist.take()).flatten() else {
        return false;
    };
    if let Some(index) = queue.adjacent(previous) {
        play(hwnd, queue, index, previous);
    } else {
        with_state(hwnd, |s| s.stream_playlist = Some(queue));
    }
    true
}

fn play(hwnd: HWND, mut queue: Playlist, mut index: usize, previous: bool) {
    let mut error = None;
    loop {
        let Some((generation, video)) = with_state(hwnd, |s| {
            (
                s.active_mpv_playback_generation,
                s.settings.show_video_during_playback,
            )
        }) else {
            return;
        };
        if index == queue.batch.tracks.len() {
            let Some(more) = queue.batch.more.take() else {
                break;
            };
            let page = tube::stream_task_responsive(
                hwnd,
                "stream_audio.prompt_title",
                "stream_audio.player_loading",
                more,
            );
            if !is_current_mpv_playback_generation(hwnd, generation) {
                return;
            }
            match page {
                Ok(page) => queue.extend(page),
                Err(err) => {
                    error = Some(err);
                    break;
                }
            }
        }
        if index >= queue.batch.tracks.len() {
            break;
        }
        let prepared = tube::stream_task_responsive(
            hwnd,
            "stream_audio.prompt_title",
            "stream_audio.player_loading",
            || queue.resolve(index, video),
        );
        let track = &queue.batch.tracks[index];
        if !is_current_mpv_playback_generation(hwnd, generation) {
            return;
        }
        let previous_url = queue
            .current
            .map(|i| queue.batch.tracks[i].url.as_str())
            .unwrap_or("");
        let options = StreamMpvOptions {
            title: Some(&track.title),
            ytdlp_path: queue.path.is_file().then_some(queue.path.as_path()),
            ytdl_format: Some(tube::YOUTUBE_MPV_STREAM_FORMAT),
            ytdlp_credentials: None,
            user_agent: None,
            prefer_audio_description: false,
            allow_bookmark_resume: false,
            force_video: false,
            live_tv: false,
            configure_tv_tracks_async: false,
            playlist_previous: Some(previous_url),
        };
        match launch_youtube_stream(hwnd, &track.url, options, Some(prepared)) {
            Ok(()) => {
                (track.remember)(hwnd);
                tube::remember_playlist_media(hwnd, &track.url, &track.title, &queue.path);
                screen_reader_speak(&track.title);
                queue.current = Some(index);
                queue.prepare_next(video);
                with_state(hwnd, |s| s.stream_playlist = Some(queue));
                return;
            }
            Err(err) if err.contains("richiesta più recente") => return,
            Err(err) => {
                log_debug(&format!("Playlist skipping item {}: {err}", index + 1));
                error = Some(err);
            }
        }
        if previous {
            let Some(prev) = index.checked_sub(1) else {
                break;
            };
            index = prev;
        } else {
            index += 1;
        }
    }
    if queue.current.is_some() && is_mpv_playback_active(hwnd) {
        // Avoid retrying an unavailable tail on every EOF tick.
        if !previous {
            queue
                .batch
                .tracks
                .truncate(queue.current.unwrap_or_default() + 1);
            queue.batch.more = None;
        }
        with_state(hwnd, |s| s.stream_playlist = Some(queue));
    }
    if let Some(err) = error {
        let language = with_state(hwnd, |s| s.settings.language).unwrap_or_default();
        show_error(
            hwnd,
            language,
            &tube::youtube_mpv_playback_error_message(language, &err),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str) -> Track {
        Track {
            url: id.into(),
            title: id.into(),
            remember: Box::new(|_| {}),
        }
    }

    #[test]
    #[ignore = "Requires public YouTube access and SONARPAD_TEST_MPV"]
    fn live_stream_playlist_eof_and_prefetch() -> Result<(), Box<dyn std::error::Error>> {
        let mpv = std::env::var("SONARPAD_TEST_MPV")?;
        let url = "https://www.youtube.com/playlist?list=PL0SqtI95X6o2In080Fh5QE3mBjwOjm34y";
        let page = sonartube::page(url, true, "it", 0)?.ok_or("No native page")?;
        let tracks: Vec<_> = page
            .entries
            .iter()
            .take(2)
            .filter_map(|v| v["url"].as_str().map(track))
            .collect();
        assert_eq!(tracks.len(), 2);
        let mut queue = Playlist {
            batch: Batch { tracks, more: None },
            current: None,
            prepared: None,
            path: PathBuf::new(),
        };
        while let Some(index) = queue.adjacent(false) {
            assert_eq!(queue.prepared.is_some(), index == 1);
            let (input, _, title) = queue.resolve(index, false)?;
            let ipc = PathBuf::from(format!(r"\\.\pipe\sonarpad-queue-{}", uuid::Uuid::new_v4()));
            let mut child = std::process::Command::new(&mpv)
                .args([
                    "--no-config",
                    "--no-terminal",
                    "--no-video",
                    "--ao=null",
                    "--keep-open=yes",
                    "--length=4",
                    "--ytdl=no",
                ])
                .arg(format!("--input-ipc-server={}", ipc.display()))
                .arg(input)
                .spawn()?;
            queue.current = Some(index);
            queue.prepare_next(false);
            let mut played = false;
            let mut ended = false;
            for tick in 1..=90 {
                std::thread::sleep(std::time::Duration::from_millis(350));
                if child.try_wait()?.is_some() {
                    break;
                }
                let Ok(mut pipe) = open_mpv_ipc_pipe(&ipc) else {
                    continue;
                };
                let property = if played { "eof-reached" } else { "audio-pts" };
                let request = serde_json::json!({"command":["get_property", property]}).to_string();
                let Ok(value) = send_mpv_ipc_request_with_id(&ipc, &mut pipe, &request, tick)
                else {
                    continue;
                };
                if played && value["data"] == true {
                    ended = true;
                    break;
                }
                played |= value["data"].as_f64().is_some_and(|pts| pts > 0.0);
            }
            child.kill()?;
            child.wait()?;
            println!("{title}: audio={played} eof={ended}");
            assert!(played && ended);
        }
        assert_eq!(queue.current, Some(1));
        Ok(())
    }

    #[test]
    fn stream_playlist_advances_across_pages_and_stops_at_bounds() {
        let mut queue = Playlist {
            batch: Batch {
                tracks: vec![track("a"), track("b")],
                more: Some(Box::new(|| {
                    Ok(Batch {
                        tracks: vec![track("c")],
                        more: None,
                    })
                })),
            },
            current: Some(0),
            prepared: None,
            path: PathBuf::new(),
        };
        assert_eq!(queue.adjacent(true), None);
        queue.current = queue.adjacent(false);
        assert_eq!(queue.current, Some(1));
        assert_eq!(queue.adjacent(false), Some(2));
        let next = queue.batch.more.take().unwrap()().unwrap();
        queue.extend(next);
        queue.current = queue.adjacent(false);
        assert_eq!(queue.batch.tracks[queue.current.unwrap()].url, "c");
        assert_eq!(queue.adjacent(false), None);
        assert_eq!(queue.adjacent(true), Some(1));
    }
}
