//! Public Dailymotion catalog and native HLS playback for DailyEmotion.
use reqwest::{Url, blocking::Client};
use serde_json::{Value, json};
use std::time::Duration;

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!("SonarPad/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(18))
        .build()
        .map_err(|e| e.to_string())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub fn video_id(input: &str) -> Option<String> {
    let url = Url::parse(input).ok()?;
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let path: Vec<_> = url.path_segments()?.collect();
    let raw = match (url.host_str()?, path.as_slice()) {
        ("dai.ly", [id])
        | ("dailymotion.com" | "www.dailymotion.com", ["video", id] | ["embed", "video", id]) => {
            *id
        }
        _ => return None,
    };
    let id = raw.split('_').next()?;
    valid_id(id).then(|| id.to_owned())
}

pub fn channel_id(input: &str) -> Option<String> {
    let url = Url::parse(input).ok()?;
    let id = url.path().strip_prefix("/user/")?;
    (matches!(
        url.host_str(),
        Some("www.dailymotion.com" | "dailymotion.com")
    ) && valid_id(id))
    .then(|| id.to_string())
}

pub fn page(query: &str, channels: bool, number: usize) -> Result<(Vec<Value>, bool), String> {
    let user = channel_id(query);
    let channels = channels && user.is_none();
    let path = match user.as_deref() {
        Some(id) => format!("user/{id}/videos"),
        None if channels => "users".into(),
        None => "videos".into(),
    };
    let mut request = client()?
        .get(format!("https://api.dailymotion.com/{path}"))
        .query(&[
            (
                "fields",
                if channels {
                    "id,screenname"
                } else {
                    "id,title,duration,owner.screenname,created_time,views_total"
                },
            ),
            ("limit", "25"),
        ])
        .query(&[("page", number + 1)]);
    if user.is_none() {
        request = request.query(&[("search", query)]);
    }
    let data: Value = request
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json())
        .map_err(|e| e.without_url().to_string())?;
    let mut rows = Vec::new();
    for row in data["list"].as_array().ok_or("DailyEmotion: list")? {
        let Some(id) = row["id"].as_str().filter(|v| valid_id(v)) else {
            continue;
        };
        let item = if channels {
            json!({
                "kind": "channel", "url": format!("https://www.dailymotion.com/user/{id}"),
                "title": row["screenname"]
            })
        } else {
            json!({
                "kind": "video", "url": format!("https://www.dailymotion.com/video/{id}"),
                "title": row["title"], "duration": row["duration"], "channel": row["owner.screenname"],
                "timestamp": row["created_time"], "view_count": row["views_total"]
            })
        };
        rows.push(item);
    }
    Ok((rows, data["has_more"].as_bool().unwrap_or(false)))
}

pub struct Playback {
    pub title: String,
    pub video: String,
    pub audio: Option<String>,
}

pub enum VideoStatus {
    Available(Playback),
    Deleted,
}

fn valid_stream(value: &str) -> bool {
    Url::parse(value)
        .is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}

fn metadata_reports_deletion(metadata: &Value) -> bool {
    let error = &metadata["error"];
    error["code"] == "DM002" || error["status_code"] == 410
}

// None means confirmed deletion. Network errors must leave the download available.
fn video_metadata(http: &Client, id: &str, timeout: Duration) -> Result<Option<Value>, String> {
    if !valid_id(id) {
        return Err("DailyEmotion: id".into());
    }
    let response = http
        .get(format!(
            "https://www.dailymotion.com/player/metadata/video/{id}"
        ))
        .query(&[("app", "com.dailymotion.neon")])
        .timeout(timeout)
        .send()
        .map_err(|e| e.without_url().to_string())?;
    if response.status() == reqwest::StatusCode::GONE {
        return Ok(None);
    }
    let metadata: Value = response
        .error_for_status()
        .and_then(|r| r.json())
        .map_err(|e| e.without_url().to_string())?;
    Ok((!metadata_reports_deletion(&metadata)).then_some(metadata))
}

pub fn is_deleted(id: &str) -> Result<bool, String> {
    Ok(video_metadata(&client()?, id, Duration::from_secs(4))?.is_none())
}

pub fn resolve(id: &str) -> Result<VideoStatus, String> {
    let http = client()?;
    let Some(metadata) = video_metadata(&http, id, Duration::from_secs(18))? else {
        return Ok(VideoStatus::Deleted);
    };
    let streams = metadata["qualities"]
        .as_object()
        .ok_or("DailyEmotion: qualities")?;
    for entry in streams.values().filter_map(Value::as_array).flatten() {
        let Some(url) = entry["url"].as_str() else {
            continue;
        };
        if !entry["type"]
            .as_str()
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("mpegurl")
        {
            continue;
        }
        let response = http
            .get(url)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.without_url().to_string())?;
        let base = response.url().clone();
        let body = response.text().map_err(|e| e.without_url().to_string())?;
        if !body.trim_start().starts_with("#EXTM3U") {
            continue;
        }
        let (video, audio) = if let Some(inputs) =
            crate::ffmpeg_export::parse_hls_inputs(&body, false, |uri| {
                base.join(uri).map(String::from).unwrap_or_default()
            }) {
            let audio = (inputs.video_url != inputs.audio_url).then_some(inputs.audio_url);
            (inputs.video_url, audio)
        } else if body.lines().any(|line| line.starts_with("#EXTINF:")) {
            (base.to_string(), None)
        } else {
            continue;
        };
        if !valid_stream(&video) || audio.as_ref().is_some_and(|url| !valid_stream(url)) {
            continue;
        }
        return Ok(VideoStatus::Available(Playback {
            title: metadata["title"].as_str().unwrap_or("DailyEmotion").into(),
            video,
            audio,
        }));
    }
    Err("DailyEmotion: HLS".into())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn dailyemotion_public_urls() {
        assert_eq!(video_id("https://dai.ly/x123").as_deref(), Some("x123"));
        assert_eq!(
            video_id("https://www.dailymotion.com/video/x123_test").as_deref(),
            Some("x123")
        );
        assert!(video_id("https://example.com/video/x123").is_none());
    }
    #[test]
    fn only_confirmed_deletions_block_saving() {
        for error in [json!({"code": "DM002"}), json!({"status_code": 410})] {
            assert!(metadata_reports_deletion(&json!({"error": error})));
        }
        for metadata in [
            json!({"qualities": {"auto": []}}),
            json!({"error": {"status_code": 403}}),
            json!({"error": {"status_code": 500}}),
            json!({}),
        ] {
            assert!(!metadata_reports_deletion(&metadata));
        }
    }

    #[test]
    #[ignore = "live Dailymotion metadata"]
    fn dailyemotion_deleted_videos() {
        for id in ["xaftkjy", "x967i6s", "x923u3w"] {
            assert!(is_deleted(id).unwrap(), "{id}");
            assert!(matches!(resolve(id).unwrap(), VideoStatus::Deleted), "{id}");
        }
        assert!(!is_deleted("x8ob9l9").unwrap());
        assert!(matches!(
            resolve("x8ob9l9").unwrap(),
            VideoStatus::Available(_)
        ));
    }

    #[test]
    #[ignore = "live public Dailymotion catalog and mpv"]
    fn dailyemotion_live() {
        let (videos, more) = page("musica italiana", false, 0).unwrap();
        assert!(
            more && videos.len() == 25 && videos != page("musica italiana", false, 1).unwrap().0
        );
        let channels = page("musica", true, 0).unwrap().0;
        assert!(
            !page(channels[0]["url"].as_str().unwrap(), false, 0)
                .unwrap()
                .0
                .is_empty()
        );
        let mut direct_count = 0;
        for id in ["x9n9s0w", "xb490vi", "x8abcde", "x56m92"] {
            let url = format!("https://www.dailymotion.com/video/{id}");
            let mut cmd =
                std::process::Command::new(std::env::var("DAILYEMOTION_TEST_MPV").unwrap());
            cmd.args(["--no-config", "--vo=null", "--ao=null", "--frames=30"]);
            match resolve(id) {
                Ok(VideoStatus::Deleted) => panic!("Deleted test video: {id}"),
                Ok(VideoStatus::Available(media)) => {
                    direct_count += 1;
                    println!("{id}: native");
                    cmd.arg("--ytdl=no");
                    if let Some(audio) = media.audio {
                        cmd.arg(format!("--audio-file={audio}"));
                    }
                    cmd.arg(media.video);
                }
                Err(error) => {
                    println!("{id}: yt-dlp fallback ({error})");
                    cmd.arg("--ytdl=yes").arg(format!("ytdl://{url}"));
                }
            }
            let out = cmd.output().unwrap();
            let log = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && log.contains("VO:") && log.contains("AO:"),
                "{id}"
            );
        }
        assert!(direct_count > 0, "No native playback tested");
    }
}
