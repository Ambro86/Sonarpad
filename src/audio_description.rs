use crate::ffmpeg_export::{
    AudioDescriptionExportOptions, AudioDescriptionMixCue, export_audio_description_mp3,
    remux_media_file_to_mp4_with_external_audio_stream,
};
use crate::settings::{
    AudiobookPartAnnouncementMode, AudiobookPartNamingMode, DictionaryEntry, Language, TtsEngine,
};
use crate::tools::audio_description_bridge::{
    AudioDescriptionBridgeCallbacks, AudioDescriptionBridgeCheckpoint,
    AudioDescriptionBridgeRequest, AudioDescriptionBridgeResume, AudioDescriptionOverloadDecision,
    AudioDescriptionPreparedChunk, AudioDescriptionQuotaDecision, BridgeCharacter,
    BridgeDescription, BridgeInterval, run_audio_description_bridge,
};
use crate::tts_engine::{
    AudiobookCommonOptions, MixedAudiobookConfig, TtsChunk, audiobook_synthesis_parallelism,
    split_into_tts_chunks,
};
use rodio::Source;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::HWND;

pub(crate) const AUDIO_DESCRIPTION_BITRATES: [u32; 5] = [64, 96, 128, 192, 256];

pub(crate) fn default_audio_description_bitrate() -> u32 {
    AUDIO_DESCRIPTION_BITRATE_KBPS
}

pub(crate) fn normalize_audio_description_bitrate(value: u32) -> u32 {
    if AUDIO_DESCRIPTION_BITRATES.contains(&value) {
        value
    } else {
        default_audio_description_bitrate()
    }
}

pub(crate) fn default_source_volume() -> f32 {
    1.0
}

pub(crate) fn normalize_source_volume(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 2.0)
    } else {
        default_source_volume()
    }
}

const MAX_SHIFT_SEC: f64 = 5.0;
const MIN_EXTENDED_ANCHOR_SEC: f64 = 1.0;
const EDGE_TRAILING_MIN_REMOVE_MS: u64 = 60;
const EDGE_TRAILING_KEEP_MS: u64 = 30;
const EDGE_TRAILING_SEEK_MS: u64 = 5;
const EDGE_TRAILING_WINDOW_MS: u64 = 60;
const PYANNOTE_SAMPLE_RATE: u32 = 16_000;
const GEMINI_CHUNK_SECONDS: u32 = 180;
const GEMINI_MAX_CHUNK_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const GEMINI_INLINE_TARGET_CHUNK_BYTES: u64 = 40 * 1024 * 1024;
const GEMINI_MIN_SEGMENT_SECONDS: u32 = 30;
const GEMINI_SEGMENT_RETRY_LIMIT: usize = 5;
const GEMINI_COMPAT_TARGET_CHUNK_BYTES: u64 = 15 * 1024 * 1024;
const GEMINI_COMPAT_MIN_SEGMENT_SECONDS: u32 = 10;
const GEMINI_COMPAT_SEGMENT_RETRY_LIMIT: usize = 6;
const AUDIO_DESCRIPTION_DUCKING_DB: f32 = -12.0;
const AUDIO_DESCRIPTION_FADE_MS: u32 = 280;
const AUDIO_DESCRIPTION_PRE_DUCK_MS: u32 = 180;
const AUDIO_DESCRIPTION_RELEASE_MS: u32 = 600;
const AUDIO_DESCRIPTION_BITRATE_KBPS: u32 = 192;
const MAX_CHARACTER_DESCRIPTION_CHARS: usize = 2_000;
const AUDIO_DESCRIPTION_PARTIAL_FORMAT: &str = "sonarpad-audio-description-partial";
const AUDIO_DESCRIPTION_PARTIAL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioDescriptionVerbosity {
    Brief,
    Standard,
    Detailed,
}

impl AudioDescriptionVerbosity {
    pub fn as_bridge_value(self) -> &'static str {
        match self {
            Self::Brief => "short",
            Self::Standard => "standard",
            Self::Detailed => "detailed",
        }
    }

    fn from_bridge_value(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "short" => Self::Brief,
            "standard" => Self::Standard,
            _ => Self::Detailed,
        }
    }
}

#[derive(Clone)]
pub struct AudioDescriptionJob {
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub audio_stream_index: Option<i32>,
    pub language_code: String,
    pub tts_language: Language,
    pub verbosity: AudioDescriptionVerbosity,
    pub allow_extended_pauses: bool,
    pub allow_nonverbal_vocals: bool,
    pub allow_dialogue_overlap: bool,
    pub recognize_characters: bool,
    pub recognize_screen_text: bool,
    pub user_prompt: String,
    pub character_catalog: Option<AudioDescriptionCharacterCatalogContext>,
    pub save_project: bool,
    pub create_video_output: bool,
    pub tts_engine: TtsEngine,
    pub tts_voice: String,
    pub tts_rate: i32,
    pub tts_pitch: i32,
    pub tts_volume: i32,
    pub source_volume: f32,
    pub dictionary: Vec<DictionaryEntry>,
    pub gemini_api_key: String,
    pub sonarpad_ai_service_url: String,
    pub sonarpad_ai_access_code: String,
    pub sonarpad_ai_device_id: String,
    pub gemini_model: String,
    pub audiobook_bitrate_kbps: u32,
    pub output_bitrate_kbps: u32,
    pub resume_checkpoint_path: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionCharacterCatalogContext {
    pub name: String,
    pub path: PathBuf,
    pub characters: Vec<BridgeCharacter>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDescriptionCharacterCatalogSummary {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AudioDescriptionPartialCatalog {
    name: String,
    path: PathBuf,
    #[serde(default)]
    characters: Vec<BridgeCharacter>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum AudioDescriptionChunkMode {
    #[default]
    Normal,
    SmallMkv,
    Mp4,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AudioDescriptionChunkLayout {
    mode: AudioDescriptionChunkMode,
    timeline: Vec<[f64; 2]>,
}

impl AudioDescriptionChunkLayout {
    fn from_chunks(
        mode: AudioDescriptionChunkMode,
        chunks: &[AudioDescriptionPreparedChunk],
    ) -> Self {
        Self {
            mode,
            timeline: chunks
                .iter()
                .map(|chunk| [chunk.start_sec, chunk.end_sec])
                .collect(),
        }
    }

    fn matches(&self, chunks: &[AudioDescriptionPreparedChunk]) -> bool {
        self.timeline.len() == chunks.len()
            && self.timeline.iter().zip(chunks).all(|(saved, chunk)| {
                (saved[0] - chunk.start_sec).abs() <= 0.05
                    && (saved[1] - chunk.end_sec).abs() <= 0.05
            })
    }
}

#[derive(Clone)]
struct AudioDescriptionAnalysisProgress {
    layout: AudioDescriptionChunkLayout,
    resume: AudioDescriptionBridgeResume,
}

impl AudioDescriptionAnalysisProgress {
    fn resume_on(
        &self,
        chunks: &[AudioDescriptionPreparedChunk],
    ) -> Result<AudioDescriptionBridgeResume, String> {
        let mut resume = self.resume.clone();
        if resume.completed_chunks == 0 {
            return Ok(resume);
        }
        let boundary = self
            .layout
            .timeline
            .get(resume.completed_chunks - 1)
            .ok_or("Audio description: invalid saved progress boundary")?[1];
        // An index is only meaningful within its original layout. A container
        // fallback may split the same covered interval into more chunks; reuse
        // it only when the new layout has the exact same completed boundary.
        let starts_match = self
            .layout
            .timeline
            .first()
            .zip(chunks.first())
            .is_some_and(|(saved, chunk)| (saved[0] - chunk.start_sec).abs() <= 0.05);
        let completed = chunks
            .iter()
            .position(|chunk| (chunk.end_sec - boundary).abs() <= 0.05);
        let Some(completed) = completed.filter(|_| starts_match) else {
            return Err("Audio description: compatibility chunks cannot preserve the completed boundary; saved progress was preserved".to_string());
        };
        resume.completed_chunks = completed + 1;
        Ok(resume)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AudioDescriptionPartialCheckpoint {
    format: String,
    version: u32,
    source_path: PathBuf,
    output_mp3_path: PathBuf,
    #[serde(default)]
    audio_stream_index: Option<i32>,
    source_file_size: u64,
    source_duration_sec: f64,
    language: Language,
    language_code: String,
    verbosity: String,
    allow_extended_pauses: bool,
    #[serde(default)]
    allow_nonverbal_vocals: bool,
    #[serde(default)]
    allow_dialogue_overlap: bool,
    recognize_characters: bool,
    #[serde(default)]
    recognize_screen_text: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    user_prompt: String,
    save_project: bool,
    #[serde(default)]
    create_video_output: bool,
    tts_engine: TtsEngine,
    tts_voice: String,
    tts_rate: i32,
    tts_pitch: i32,
    tts_volume: i32,
    #[serde(default = "default_source_volume")]
    source_volume: f32,
    #[serde(default)]
    dictionary: Vec<DictionaryEntry>,
    gemini_model: String,
    audiobook_bitrate_kbps: u32,
    #[serde(default = "default_audio_description_bitrate")]
    output_bitrate_kbps: u32,
    character_catalog: Option<AudioDescriptionPartialCatalog>,
    completed_chunks: usize,
    total_chunks: usize,
    #[serde(default)]
    chunk_layout: Option<AudioDescriptionChunkLayout>,
    #[serde(default)]
    descriptions: Vec<BridgeDescription>,
    #[serde(default)]
    character_glossary: Vec<BridgeCharacter>,
    #[serde(default)]
    verified_nonverbal_ids: Vec<String>,
}

impl AudioDescriptionPartialCheckpoint {
    fn resume_for_chunks(
        &self,
        chunks: &[AudioDescriptionPreparedChunk],
    ) -> Result<AudioDescriptionBridgeResume, String> {
        if self.completed_chunks > self.total_chunks
            || self
                .chunk_layout
                .as_ref()
                .is_some_and(|layout| layout.timeline.len() != self.total_chunks)
            || (self.chunk_layout.is_none() && self.total_chunks != chunks.len())
        {
            return Err("Audio description: cannot reproduce the saved chunk layout; saved progress was preserved".to_string());
        }
        let resume = AudioDescriptionBridgeResume {
            completed_chunks: self.completed_chunks,
            descriptions: self.descriptions.clone(),
            character_glossary: self.character_glossary.clone(),
            verified_nonverbal_ids: self.verified_nonverbal_ids.clone(),
        };
        if let Some(layout) = self.chunk_layout.as_ref()
            && !layout.matches(chunks)
        {
            return AudioDescriptionAnalysisProgress {
                layout: layout.clone(),
                resume,
            }
            .resume_on(chunks);
        }
        Ok(resume)
    }
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionResumeSettings {
    pub checkpoint_path: PathBuf,
    pub tts_pitch: i32,
    pub output_bitrate_kbps: u32,
    pub source_volume: f32,
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub description_language: Language,
    pub verbosity: AudioDescriptionVerbosity,
    pub allow_extended_pauses: bool,
    pub allow_nonverbal_vocals: bool,
    pub allow_dialogue_overlap: bool,
    pub recognize_characters: bool,
    pub recognize_screen_text: bool,
    pub user_prompt: String,
    pub save_project: bool,
    pub create_video_output: bool,
    pub tts_engine: TtsEngine,
    pub tts_voice: String,
    pub gemini_model: String,
    pub completed_chunks: usize,
    pub total_chunks: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AudioDescriptionCharacterCatalogFile {
    format: String,
    version: u32,
    name: String,
    created_at_utc: String,
    updated_at_utc: String,
    #[serde(default)]
    characters: Vec<BridgeCharacter>,
}

fn normalized_catalog_character(character: &BridgeCharacter) -> Option<BridgeCharacter> {
    let name = character
        .name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let description = character
        .description
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() || description.is_empty() {
        return None;
    }
    Some(BridgeCharacter {
        id: character.id.trim().to_string(),
        name,
        description,
        anilist: character.anilist.clone(),
        tmdb: character.tmdb.clone(),
        provisional: character.provisional,
    })
}

fn catalog_name_tokens(name: &str) -> Vec<String> {
    name.split_whitespace()
        .map(|token| {
            token
                .chars()
                .filter(|character| character.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .filter(|token| !token.is_empty())
        .collect()
}

fn find_catalog_identity(
    characters: &[BridgeCharacter],
    candidate: &BridgeCharacter,
) -> Option<usize> {
    let candidate_id = candidate.id.trim().to_lowercase();
    // Cast candidates must not overwrite user-verified identities with the same name.
    if candidate.has_reference() {
        return characters
            .iter()
            .position(|entry| entry.has_reference() && entry.id == candidate.id);
    }
    if !candidate_id.is_empty() {
        let mut matches = characters
            .iter()
            .enumerate()
            .filter(|(_, character)| character.id.trim().eq_ignore_ascii_case(&candidate.id))
            .map(|(index, _)| index);
        if let Some(first) = matches.next()
            && matches.next().is_none()
        {
            return Some(first);
        }
    }

    let mut name_matches = characters
        .iter()
        .enumerate()
        .filter(|(_, character)| character.name.trim().eq_ignore_ascii_case(&candidate.name))
        .map(|(index, _)| index);
    if let Some(first) = name_matches.next()
        && name_matches.next().is_none()
    {
        return Some(first);
    }

    let candidate_tokens = catalog_name_tokens(&candidate.name);
    if candidate_id.is_empty() || candidate_tokens.len() != 1 || candidate_tokens[0].len() < 3 {
        return None;
    }
    let candidate_token = &candidate_tokens[0];
    let id_prefix = format!("{candidate_id}_");
    let alias_matches = characters
        .iter()
        .enumerate()
        .filter(|(_, character)| {
            character.id.to_lowercase().starts_with(&id_prefix)
                && catalog_name_tokens(&character.name).contains(candidate_token)
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    match alias_matches.as_slice() {
        [index] => Some(*index),
        _ => None,
    }
}

fn catalog_description_tokens(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .map(|token| token.to_lowercase())
        .filter(|token| !token.is_empty())
        .fold(Vec::<String>::new(), |mut tokens, token| {
            if !tokens.contains(&token) {
                tokens.push(token);
            }
            tokens
        })
}

fn catalog_description_coverage(candidate: &str, established: &str) -> f32 {
    let candidate_tokens = catalog_description_tokens(candidate);
    if candidate_tokens.is_empty() {
        return 1.0;
    }
    let established_tokens = catalog_description_tokens(established);
    if established_tokens.is_empty() {
        return 0.0;
    }
    let shared = candidate_tokens
        .iter()
        .filter(|token| established_tokens.contains(token))
        .count();
    shared as f32 / candidate_tokens.len() as f32
}

fn catalog_description_sentences(text: &str) -> Vec<String> {
    text.split_inclusive(['.', '!', '?'])
        .map(str::trim)
        .filter(|sentence| !sentence.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn merge_catalog_description(existing: &str, observed: &str) -> String {
    let existing = existing.trim();
    let observed = observed.trim();
    if existing.is_empty() {
        return observed.to_string();
    }
    if observed.is_empty() {
        return existing.to_string();
    }

    let mut merged = existing.to_string();
    for sentence in catalog_description_sentences(observed) {
        let words = catalog_description_tokens(&sentence);
        if words.len() <= 2 {
            continue;
        }

        // The saved catalog is authoritative. Gemini often restates the same
        // biography with different punctuation, apostrophes, or one corrupted
        // word (for example "Padre di Dio" instead of "Padre di Flo"). If most
        // of the candidate sentence is already represented by the established
        // description, treat it as a paraphrase/corruption rather than new data.
        if catalog_description_coverage(&sentence, &merged) >= 0.65 {
            continue;
        }

        let separator = if matches!(merged.chars().last(), Some('.' | '!' | '?')) {
            " "
        } else {
            ". "
        };
        let candidate = format!("{merged}{separator}{sentence}");
        if candidate.chars().count() > MAX_CHARACTER_DESCRIPTION_CHARS {
            break;
        }
        merged = candidate;
    }
    merged
}

fn merge_catalog_characters(
    established: &[BridgeCharacter],
    detected: &[BridgeCharacter],
) -> Vec<BridgeCharacter> {
    let mut merged = Vec::<BridgeCharacter>::new();
    for character in established {
        let Some(candidate) = normalized_catalog_character(character) else {
            continue;
        };
        if let Some(index) = find_catalog_identity(&merged, &candidate) {
            if merged[index].provisional && !merged[index].has_reference() {
                merged[index] = candidate;
                continue;
            }
            let description =
                merge_catalog_description(&merged[index].description, &candidate.description);
            merged[index].description = description;
            if merged[index].id.is_empty() && !candidate.id.is_empty() {
                merged[index].id = candidate.id;
            }
        } else {
            merged.push(candidate);
        }
    }

    let authoritative_count = merged.len();
    for character in detected {
        let Some(candidate) = normalized_catalog_character(character) else {
            continue;
        };
        if let Some(index) = find_catalog_identity(&merged, &candidate) {
            // Never turn an inferred face match into permanent TMDB evidence.
            // The cast row contains verified casting, not a verified visual biography.
            if merged[index].has_reference() && !candidate.has_reference() {
                continue;
            }
            if merged[index].provisional && !merged[index].has_reference() {
                merged[index] = candidate;
                continue;
            }
            let description =
                merge_catalog_description(&merged[index].description, &candidate.description);
            merged[index].description = description;
            if index >= authoritative_count
                && merged[index].id.is_empty()
                && !candidate.id.is_empty()
            {
                merged[index].id = candidate.id;
            }
        } else {
            merged.push(candidate);
        }
    }
    merged
}

fn normalize_catalog_characters(characters: &[BridgeCharacter]) -> Vec<BridgeCharacter> {
    merge_catalog_characters(&[], characters)
}

pub fn audio_description_character_catalog_dir(save_folder: &str) -> PathBuf {
    PathBuf::from(save_folder).join("Catalogs")
}

fn safe_catalog_file_stem(name: &str) -> String {
    let mut result = String::new();
    for character in name.trim().chars() {
        if matches!(
            character,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
        ) || character.is_control()
        {
            result.push('_');
        } else {
            result.push(character);
        }
    }
    let result = result
        .trim()
        .trim_end_matches(['.', ' '])
        .trim()
        .to_string();
    if result.is_empty() {
        "characters".to_string()
    } else {
        result.chars().take(120).collect()
    }
}

pub fn audio_description_character_catalog_path(save_folder: &str, name: &str) -> PathBuf {
    audio_description_character_catalog_dir(save_folder)
        .join(format!("{}.json", safe_catalog_file_stem(name)))
}

pub fn list_audio_description_character_catalogs(
    save_folder: &str,
) -> Vec<AudioDescriptionCharacterCatalogSummary> {
    let directory = audio_description_character_catalog_dir(save_folder);
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut catalogs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file()
            || !path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("json"))
        {
            continue;
        }
        let name = load_audio_description_character_catalog(&path)
            .map(|catalog| catalog.name)
            .unwrap_or_else(|_| {
                path.file_stem()
                    .and_then(|value| value.to_str())
                    .unwrap_or("Catalog")
                    .to_string()
            });
        catalogs.push(AudioDescriptionCharacterCatalogSummary { name, path });
    }
    catalogs.sort_by_key(|catalog| catalog.name.to_lowercase());
    catalogs
}

fn load_audio_description_character_catalog(
    path: &Path,
) -> Result<AudioDescriptionCharacterCatalogFile, String> {
    let raw = fs::read_to_string(path)
        .map_err(|error| format!("Audio description: could not read character catalog: {error}"))?;
    let mut catalog: AudioDescriptionCharacterCatalogFile = serde_json::from_str(&raw)
        .map_err(|error| format!("Audio description: invalid character catalog: {error}"))?;
    if catalog.format != "sonarpad-character-catalog" || catalog.version == 0 {
        return Err("Audio description: unsupported character catalog format".to_string());
    }
    catalog.name = catalog.name.trim().to_string();
    Ok(catalog)
}

pub fn load_audio_description_character_catalog_context(
    name: String,
    path: PathBuf,
) -> Result<AudioDescriptionCharacterCatalogContext, String> {
    if !path.exists() {
        return Ok(AudioDescriptionCharacterCatalogContext {
            name,
            path,
            characters: Vec::new(),
        });
    }
    let catalog = load_audio_description_character_catalog(&path)?;
    Ok(AudioDescriptionCharacterCatalogContext {
        name: if catalog.name.is_empty() {
            name
        } else {
            catalog.name
        },
        path,
        characters: normalize_catalog_characters(&catalog.characters),
    })
}

fn save_audio_description_character_catalog(
    context: &AudioDescriptionCharacterCatalogContext,
    characters: &[BridgeCharacter],
) -> Result<(), String> {
    // An optional TMDB lookup may supply a catalog for this job only.
    if context.path.as_os_str().is_empty() {
        return Ok(());
    }
    let characters = merge_catalog_characters(&context.characters, characters);
    let parent = context.path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        format!("Audio description: could not create character catalog folder: {error}")
    })?;
    let existing_created = load_audio_description_character_catalog(&context.path)
        .ok()
        .map(|catalog| catalog.created_at_utc)
        .filter(|value| !value.trim().is_empty());
    let now = chrono::Utc::now().to_rfc3339();
    let catalog = AudioDescriptionCharacterCatalogFile {
        format: "sonarpad-character-catalog".to_string(),
        version: 1,
        name: context.name.trim().to_string(),
        created_at_utc: existing_created.unwrap_or_else(|| now.clone()),
        updated_at_utc: now,
        characters,
    };
    let temporary = temporary_sibling_path(&context.path, "new");
    let raw = serde_json::to_vec_pretty(&catalog).map_err(|error| {
        format!("Audio description: character catalog serialization failed: {error}")
    })?;
    fs::write(&temporary, raw)
        .map_err(|error| format!("Audio description: character catalog write failed: {error}"))?;
    if context.path.exists() {
        fs::remove_file(&context.path).map_err(|error| {
            crate::log_if_err!(
                fs::remove_file(&temporary),
                "Audio description cleanup operation failed"
            );
            format!("Audio description: character catalog replacement failed: {error}")
        })?;
    }
    fs::rename(&temporary, &context.path).map_err(|error| {
        crate::log_if_err!(
            fs::remove_file(&temporary),
            "Audio description cleanup operation failed"
        );
        format!("Audio description: character catalog commit failed: {error}")
    })
}

pub type AudioDescriptionStatusCallback = Box<dyn FnMut(&str, &str) + Send>;
pub type AudioDescriptionProgressCallback = Box<dyn FnMut(u32) + Send>;
pub type AudioDescriptionQuotaCallback =
    Box<dyn FnMut(&str, &str) -> AudioDescriptionQuotaDecision + Send>;
pub type AudioDescriptionOverloadCallback =
    Box<dyn FnMut(&str, &str) -> AudioDescriptionOverloadDecision + Send>;

pub struct AudioDescriptionCallbacks {
    pub status: Option<AudioDescriptionStatusCallback>,
    pub progress: Option<AudioDescriptionProgressCallback>,
    pub quota: Option<AudioDescriptionQuotaCallback>,
    pub overload: Option<AudioDescriptionOverloadCallback>,
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionOutcome {
    pub output_path: PathBuf,
    pub project_path: Option<PathBuf>,
    pub project_warning: Option<String>,
    pub character_catalog_path: Option<PathBuf>,
    pub character_catalog_warning: Option<String>,
    pub generated_descriptions: usize,
    pub normal_descriptions: usize,
    pub extended_pauses: usize,
    pub dropped_after_tts: usize,
}

#[derive(Clone)]
struct SynthesizedDescription {
    tts_rate_override: Option<i32>,
    original_index: usize,
    text: String,
    desired_start_sec: f64,
    visual_start_sec: f64,
    visual_evidence_time_sec: Option<f64>,
    mandatory: bool,
    slot_start_sec: Option<f64>,
    slot_end_sec: Option<f64>,
    samples: Arc<[f32]>,
    sample_rate: u32,
    channels: u16,
}

#[derive(Clone)]
struct AudioDescriptionSynthesisTask {
    tts_rate_override: Option<i32>,
    synthesis_index: usize,
    original_index: usize,
    text: String,
    desired_start_sec: f64,
    visual_start_sec: f64,
    visual_evidence_time_sec: Option<f64>,
    mandatory: bool,
    slot_start_sec: Option<f64>,
    slot_end_sec: Option<f64>,
}

#[derive(Clone)]
struct ScheduledDescription {
    tts_rate_override: Option<i32>,
    original_index: usize,
    text: String,
    desired_start_sec: f64,
    visual_evidence_time_sec: Option<f64>,
    start_sec: f64,
    samples: Arc<[f32]>,
    sample_rate: u32,
    channels: u16,
    extended_pause: bool,
}

#[derive(Clone, Debug)]
struct DroppedDescription {
    original_index: usize,
    text: String,
    desired_start_sec: f64,
    tts_duration_sec: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioDescriptionProjectInterval {
    pub start_sec: f64,
    pub end_sec: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioDescriptionProjectDescription {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts_rate_override: Option<i32>,
    pub id: usize,
    pub text: String,
    pub original_text: String,
    #[serde(default)]
    pub rendered_text: String,
    pub modified: bool,
    pub gemini_start_sec: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual_evidence_time_sec: Option<f64>,
    pub source_start_sec: f64,
    pub output_start_sec: f64,
    pub output_end_sec: f64,
    pub tts_duration_sec: f64,
    pub extended_pause: bool,
    pub extended_pause_duration_sec: f64,
    pub duck_start_sec: Option<f64>,
    pub duck_end_sec: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioDescriptionProjectExcluded {
    pub id: usize,
    pub text: String,
    pub gemini_start_sec: f64,
    pub tts_duration_sec: f64,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioDescriptionProject {
    pub format: String,
    pub version: u32,
    pub created_at_utc: String,
    pub updated_at_utc: String,
    pub source_path: PathBuf,
    pub output_mp3_path: PathBuf,
    #[serde(default)]
    pub output_is_video: bool,
    #[serde(default)]
    pub audio_stream_index: Option<i32>,
    pub source_duration_sec: f64,
    pub output_duration_sec: f64,
    pub language: Language,
    pub language_code: String,
    pub verbosity: String,
    pub allow_extended_pauses: bool,
    #[serde(default)]
    pub allow_nonverbal_vocals: bool,
    #[serde(default)]
    pub allow_dialogue_overlap: bool,
    #[serde(default = "default_true")]
    pub recognize_characters: bool,
    #[serde(default = "default_true")]
    pub recognize_screen_text: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub user_prompt: String,
    pub gemini_model: String,
    pub tts_engine: TtsEngine,
    pub tts_voice: String,
    pub tts_rate: i32,
    pub tts_pitch: i32,
    pub tts_volume: i32,
    #[serde(default = "default_source_volume")]
    pub source_volume: f32,
    #[serde(default)]
    pub dictionary: Vec<DictionaryEntry>,
    pub bitrate_kbps: u32,
    pub ducking_db: f32,
    pub fade_ms: u32,
    pub protected_intervals: Vec<AudioDescriptionProjectInterval>,
    pub descriptions: Vec<AudioDescriptionProjectDescription>,
    pub excluded_descriptions: Vec<AudioDescriptionProjectExcluded>,
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionProjectEditOutcome {
    pub project: AudioDescriptionProject,
    pub applied_count: usize,
}

#[derive(Debug)]
pub struct AudioDescriptionProjectBatchEditError {
    pub index: Option<usize>,
    pub error: AudioDescriptionProjectEditError,
}

#[derive(Debug)]
struct AudioDescriptionProjectPreviewCacheDir {
    path: PathBuf,
}

impl Drop for AudioDescriptionProjectPreviewCacheDir {
    fn drop(&mut self) {
        crate::log_if_err!(
            fs::remove_dir_all(&self.path),
            "Audio description cleanup operation failed"
        );
    }
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionProjectPreviewAudio {
    path: PathBuf,
    _cache_dir: Arc<AudioDescriptionProjectPreviewCacheDir>,
    duration_sec: f64,
}

#[derive(Clone, Debug)]
pub struct AudioDescriptionProjectSegmentReanalysis {
    pub focus_index: usize,
    pub project: AudioDescriptionProject,
    pub segment_description_ids: Vec<usize>,
    pub preview_audio: HashMap<usize, AudioDescriptionProjectPreviewAudio>,
}

impl AudioDescriptionProjectPreviewAudio {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn duration_sec(&self) -> f64 {
        self.duration_sec
    }
}

#[derive(Debug)]
pub enum AudioDescriptionProjectEditError {
    Cancelled,
    TooLong {
        available_sec: f64,
        synthesized_sec: f64,
    },
    Other(String),
}

impl std::fmt::Display for AudioDescriptionProjectEditError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => formatter.write_str("cancelled"),
            Self::TooLong {
                available_sec,
                synthesized_sec,
            } => write!(
                formatter,
                "Audio description: synthesized description is too long ({synthesized_sec:.3}s; available {available_sec:.3}s)"
            ),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for AudioDescriptionProjectEditError {}

#[derive(Clone, Debug)]
pub struct AudioDescriptionProjectVoiceSettings {
    pub engine: TtsEngine,
    pub voice: String,
    pub rate: i32,
    pub volume: i32,
}

#[derive(Debug)]
pub enum AudioDescriptionProjectVoiceError {
    Cancelled,
    DoesNotFit {
        source_start_sec: f64,
        synthesized_sec: f64,
    },
    Other(String),
}

impl std::fmt::Display for AudioDescriptionProjectVoiceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => formatter.write_str("cancelled"),
            Self::DoesNotFit {
                source_start_sec,
                synthesized_sec,
            } => write!(
                formatter,
                "Audio description: selected voice does not fit near {source_start_sec:.3}s ({synthesized_sec:.3}s)"
            ),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for AudioDescriptionProjectVoiceError {}

fn default_true() -> bool {
    true
}

fn notify_status(callbacks: &mut AudioDescriptionCallbacks, stage: &str, message: &str) {
    if let Some(callback) = callbacks.status.as_mut() {
        callback(stage, message);
    }
}

fn notify_progress(callbacks: &mut AudioDescriptionCallbacks, progress: u32) {
    if let Some(callback) = callbacks.progress.as_mut() {
        callback(progress.min(100));
    }
}

pub fn language_code(language: Language) -> &'static str {
    match language {
        Language::Italian => "it",
        Language::English => "en",
        Language::German => "de",
        Language::Spanish => "es",
        Language::Portuguese => "pt",
        Language::PortugueseBrazilian => "pt-BR",
        Language::Swedish => "sv",
        Language::Vietnamese => "vi",
        Language::Czech => "cs",
        Language::Polish => "pl",
        Language::French => "fr",
        Language::Serbian => "sr",
        Language::Ukrainian => "uk",
        Language::Lithuanian => "lt",
        Language::Russian => "ru",
        Language::Chinese => "zh",
        Language::Hindi => "hi",
        Language::Indonesian => "id",
        Language::Turkish => "tr",
    }
}

fn temporary_job_dir() -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = crate::settings::settings_dir()
        .join("audio_description_cache")
        .join(format!("{}_{}", std::process::id(), stamp));
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Audio description: create cache failed: {error}"))?;
    Ok(dir)
}

fn write_pyannote_wav(
    input_path: &Path,
    output_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    let mut source = crate::ffmpeg_source::FfmpegSource::try_new(
        input_path,
        0,
        None,
        preferred_audio_stream_index,
    )
    .map_err(|error| format!("Audio description: FFmpeg audio decode failed: {error}"))?;
    let input_rate = source.sample_rate().max(1);
    let input_channels = source.channels().max(1) as usize;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: PYANNOTE_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(output_path, spec)
        .map_err(|error| format!("Audio description: create Pyannote WAV failed: {error}"))?;
    let output_step = input_rate as f64 / PYANNOTE_SAMPLE_RATE as f64;
    let mut next_output_position = 0.0_f64;
    let mut frame_index = 0_u64;
    let mut channel_count = 0_usize;
    let mut frame_sum = 0.0_f32;
    let mut previous_mono: Option<f32> = None;
    let mut written = 0_u64;

    for sample in source.by_ref() {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        frame_sum += sample;
        channel_count += 1;
        if channel_count < input_channels {
            continue;
        }

        let mono = (frame_sum / input_channels as f32).clamp(-1.0, 1.0);
        let current_position = frame_index as f64;
        if let Some(previous) = previous_mono {
            let previous_position = current_position - 1.0;
            while next_output_position <= current_position + f64::EPSILON {
                if next_output_position >= previous_position {
                    let fraction = (next_output_position - previous_position).clamp(0.0, 1.0);
                    let interpolated = previous + (mono - previous) * fraction as f32;
                    let pcm = (interpolated * i16::MAX as f32)
                        .round()
                        .clamp(i16::MIN as f32, i16::MAX as f32)
                        as i16;
                    writer.write_sample(pcm).map_err(|error| {
                        format!("Audio description: write Pyannote WAV failed: {error}")
                    })?;
                    written = written.saturating_add(1);
                }
                next_output_position += output_step;
            }
        } else {
            let pcm = (mono * i16::MAX as f32)
                .round()
                .clamp(i16::MIN as f32, i16::MAX as f32) as i16;
            writer.write_sample(pcm).map_err(|error| {
                format!("Audio description: write Pyannote WAV failed: {error}")
            })?;
            written = written.saturating_add(1);
            next_output_position = output_step;
        }
        previous_mono = Some(mono);
        frame_index = frame_index.saturating_add(1);
        channel_count = 0;
        frame_sum = 0.0;
    }

    // The iterator normally ends at EOF; a corruption guard ends it early.
    // Never pass a truncated analysis WAV to Pyannote as if it were complete.
    let decode_failure = source.decoding_failure().map(str::to_owned);
    writer
        .finalize()
        .map_err(|error| format!("Audio description: finalize Pyannote WAV failed: {error}"))?;
    if let Some(failure) = decode_failure {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description: remove truncated Pyannote WAV after decode failure"
        );
        return Err(format!(
            "Audio description: FFmpeg DLL Pyannote recovery needed: {failure}"
        ));
    }
    if written == 0 {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description cleanup operation failed"
        );
        return Err("Audio description: decoded soundtrack is empty".to_string());
    }
    Ok(())
}

/// Recover severely corrupted audio using Sonarpad's existing FFmpeg DLLs.
/// The ordinary WAV decoder runs first and is left unchanged. Only after its
/// corruption guard stops decoding do we seek past a small damaged interval,
/// reset FFmpeg's decoder/resampler and keep the original media clock by
/// inserting silence in the *missing* interval. No ffmpeg.exe is involved.
fn recover_pyannote_wav_with_ffmpeg_libraries(
    input_path: &Path,
    output_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    source_duration_sec: f64,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }
    if !source_duration_sec.is_finite() || source_duration_sec <= 0.0 {
        return Err(
            "Audio description: invalid duration for FFmpeg DLL audio recovery".to_string(),
        );
    }
    if output_path.exists() {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description: remove failed Pyannote WAV before native recovery"
        );
    }

    // Force mono through the already bundled libswresample; the analysis
    // sample-rate conversion remains Sonarpad's established WAV algorithm.
    let mut source = crate::ffmpeg_source::FfmpegSource::try_new_with_forced_channels(
        input_path,
        0,
        None,
        preferred_audio_stream_index,
        1,
    )
    .map_err(|error| format!("Audio description: FFmpeg DLL recovery decoder failed: {error}"))?;
    let input_rate = source.sample_rate().max(1);
    let output_step = input_rate as f64 / PYANNOTE_SAMPLE_RATE as f64;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: PYANNOTE_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(output_path, spec).map_err(|error| {
        format!("Audio description: create native recovery WAV failed: {error}")
    })?;
    let mut next_output_position = 0.0_f64;
    let mut frame_index = 0_u64;
    let mut previous_mono: Option<f32> = None;
    let mut written = 0_u64;
    let mut decoded_samples = 0_u64;
    let mut resync_count = 0_u32;
    let mut skipped_seconds = 0.0_f64;
    // Restrict the amount of synthesized silence: the fallback must never
    // transform a mostly broken soundtrack into apparently valid analysis.
    let max_skipped_seconds = (source_duration_sec * 0.02).clamp(2.0, 45.0);
    let max_output_samples = (source_duration_sec * PYANNOTE_SAMPLE_RATE as f64)
        .ceil()
        .min(u64::MAX as f64) as u64;

    loop {
        if cancel.load(Ordering::Relaxed) {
            crate::log_if_err!(
                writer.finalize(),
                "Audio description: finalize cancelled native recovery WAV"
            );
            crate::log_if_err!(
                fs::remove_file(output_path),
                "Audio description: remove cancelled native recovery WAV"
            );
            return Err("cancelled".to_string());
        }
        if written >= max_output_samples {
            break;
        }
        let Some(mono) = source.next() else {
            let Some(failure) = source.decoding_failure() else {
                break; // Genuine end-of-file.
            };
            let current_sec = written as f64 / PYANNOTE_SAMPLE_RATE as f64;
            let next_sec = (current_sec + 1.0).min(source_duration_sec);
            resync_count = resync_count.saturating_add(1);
            skipped_seconds += next_sec - current_sec;
            if resync_count > 45
                || skipped_seconds > max_skipped_seconds
                || next_sec <= current_sec + f64::EPSILON
            {
                crate::log_if_err!(
                    writer.finalize(),
                    "Audio description: finalize failed native FFmpeg recovery WAV"
                );
                crate::log_if_err!(
                    fs::remove_file(output_path),
                    "Audio description: remove failed native FFmpeg recovery WAV"
                );
                return Err(format!(
                    "Audio description: FFmpeg DLL recovery exhausted corruption budget: {failure}"
                ));
            }
            crate::log_debug(&format!(
                "Audio description: FFmpeg DLL recovery seek={next_sec:.3}s attempt={resync_count} skipped={skipped_seconds:.3}s: {failure}"
            ));
            if let Err(error) = source.try_seek(Duration::from_secs_f64(next_sec)) {
                crate::log_if_err!(
                    writer.finalize(),
                    "Audio description: finalize FFmpeg DLL failed seek WAV"
                );
                crate::log_if_err!(
                    fs::remove_file(output_path),
                    "Audio description: remove FFmpeg DLL failed seek WAV"
                );
                return Err(format!(
                    "Audio description: FFmpeg DLL decoder could not resynchronize: {error}"
                ));
            }
            let target_samples = (next_sec * PYANNOTE_SAMPLE_RATE as f64)
                .round()
                .min(max_output_samples as f64) as u64;
            for _ in written..target_samples {
                writer.write_sample(0_i16).map_err(|error| {
                    format!("Audio description: write native recovery silence failed: {error}")
                })?;
            }
            written = target_samples;
            frame_index = (next_sec * input_rate as f64).round() as u64;
            next_output_position = frame_index as f64;
            previous_mono = None;
            continue;
        };

        let mono = mono.clamp(-1.0, 1.0);
        let current_position = frame_index as f64;
        if let Some(previous) = previous_mono {
            let previous_position = current_position - 1.0;
            while next_output_position <= current_position + f64::EPSILON
                && written < max_output_samples
            {
                if next_output_position >= previous_position {
                    let fraction = (next_output_position - previous_position).clamp(0.0, 1.0);
                    let interpolated = previous + (mono - previous) * fraction as f32;
                    let pcm = (interpolated * i16::MAX as f32)
                        .round()
                        .clamp(i16::MIN as f32, i16::MAX as f32)
                        as i16;
                    writer.write_sample(pcm).map_err(|error| {
                        format!("Audio description: write native recovery WAV failed: {error}")
                    })?;
                    written = written.saturating_add(1);
                    decoded_samples = decoded_samples.saturating_add(1);
                }
                next_output_position += output_step;
            }
        } else if written < max_output_samples {
            let pcm = (mono * i16::MAX as f32)
                .round()
                .clamp(i16::MIN as f32, i16::MAX as f32) as i16;
            writer.write_sample(pcm).map_err(|error| {
                format!("Audio description: write native recovery WAV failed: {error}")
            })?;
            written = written.saturating_add(1);
            decoded_samples = decoded_samples.saturating_add(1);
            next_output_position = current_position + output_step;
        }
        previous_mono = Some(mono);
        frame_index = frame_index.saturating_add(1);
    }

    writer.finalize().map_err(|error| {
        format!("Audio description: finalize native recovery WAV failed: {error}")
    })?;
    let decoded_seconds = written as f64 / PYANNOTE_SAMPLE_RATE as f64;
    if decoded_samples == 0
        || (source_duration_sec > 30.0 && decoded_seconds < source_duration_sec * 0.8)
    {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description: remove incomplete FFmpeg DLL recovery WAV"
        );
        return Err(format!(
            "Audio description: FFmpeg DLL recovery produced incomplete audio ({decoded_seconds:.1}s, expected about {source_duration_sec:.1}s)"
        ));
    }
    crate::log_debug(&format!(
        "Audio description: FFmpeg DLL audio fallback succeeded; Pyannote WAV duration={decoded_seconds:.3}s resyncs={resync_count} silence={skipped_seconds:.3}s, normal Gemini/chunk pipeline unchanged"
    ));
    Ok(())
}

fn normalize_audio_description_source_duration(
    path: &Path,
    measured_duration_sec: f64,
    format_start_sec: f64,
) -> f64 {
    if !measured_duration_sec.is_finite() || measured_duration_sec <= 0.0 {
        return measured_duration_sec;
    }
    let is_matroska = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("mkv") || extension.eq_ignore_ascii_case("webm")
        });
    if !is_matroska
        || !format_start_sec.is_finite()
        || format_start_sec <= GEMINI_CHUNK_SECONDS as f64
        || measured_duration_sec <= format_start_sec
    {
        return measured_duration_sec;
    }

    // Matroska/WebM can report format duration as the absolute end timestamp
    // when the source starts far from zero. Sonarpad needs the local media span
    // for its analysis timeline, not that container clock value.
    let local_span_sec = measured_duration_sec - format_start_sec;
    if local_span_sec > 0.001 {
        local_span_sec
    } else {
        measured_duration_sec
    }
}

fn normalize_prepared_gemini_chunk_duration(
    measured_duration_sec: f64,
    format_start_sec: f64,
    segment_seconds: u32,
) -> f64 {
    let expected_sec = segment_seconds.max(1) as f64;
    if !measured_duration_sec.is_finite() || measured_duration_sec <= 0.0 {
        return expected_sec;
    }

    // Some Matroska chunks produced from sources with a very large non-zero
    // start_time expose AVFormatContext.duration as an absolute end timestamp
    // instead of a local duration. Only normalize that unmistakable case;
    // ordinary media, including files with small offsets, keeps the historical
    // duration path unchanged.
    if format_start_sec.is_finite()
        && format_start_sec > expected_sec * 4.0
        && measured_duration_sec > format_start_sec
    {
        let local_span_sec = measured_duration_sec - format_start_sec;
        if local_span_sec > 0.001 && local_span_sec <= expected_sec * 4.0 {
            return local_span_sec;
        }
    }

    measured_duration_sec
}

fn build_gemini_chunk_timeline(
    measured_chunks: &[(PathBuf, f64)],
    duration_sec: f64,
    reconcile_small_drift: bool,
) -> Option<Vec<AudioDescriptionPreparedChunk>> {
    if measured_chunks.is_empty() || !duration_sec.is_finite() || duration_sec <= 0.0 {
        return None;
    }

    let scale = if reconcile_small_drift {
        let measured_total = measured_chunks
            .iter()
            .map(|(_, measured)| *measured)
            .sum::<f64>();
        if !measured_total.is_finite() || measured_total <= duration_sec {
            return None;
        }
        let excess_ratio = (measured_total - duration_sec) / duration_sec;
        if !excess_ratio.is_finite() || excess_ratio <= 0.0 || excess_ratio > 0.02 {
            return None;
        }
        duration_sec / measured_total
    } else {
        1.0
    };

    let mut chunks = Vec::with_capacity(measured_chunks.len());
    let mut cursor = 0.0_f64;
    let chunk_count = measured_chunks.len();
    for (index, (path, measured)) in measured_chunks.iter().enumerate() {
        if !measured.is_finite() || *measured <= 0.0 {
            return None;
        }
        let start_sec = cursor;
        let end_sec = if index + 1 == chunk_count {
            duration_sec
        } else {
            (start_sec + measured * scale).min(duration_sec)
        };
        if !end_sec.is_finite() || end_sec <= start_sec {
            return None;
        }
        chunks.push(AudioDescriptionPreparedChunk {
            path: path.to_string_lossy().to_string(),
            start_sec,
            end_sec,
        });
        if index + 1 < chunk_count {
            cursor = end_sec;
        }
    }
    Some(chunks)
}

fn build_gemini_chunk_timeline_with_repeated_small_start_offset(
    raw_chunks: &[(PathBuf, f64, f64)],
    duration_sec: f64,
    segment_seconds: u32,
) -> Option<(Vec<AudioDescriptionPreparedChunk>, usize, f64)> {
    if raw_chunks.len() < 2 || !duration_sec.is_finite() || duration_sec <= 0.0 {
        return None;
    }

    let expected_sec = segment_seconds.max(1) as f64;
    let max_small_start_sec = (expected_sec * 0.20).min(10.0);
    let mut candidates = raw_chunks
        .iter()
        .enumerate()
        .filter_map(|(index, (_, raw_duration, start_time))| {
            if !raw_duration.is_finite()
                || *raw_duration <= 0.0
                || !start_time.is_finite()
                || *start_time < 0.250
                || *start_time > max_small_start_sec
                || *raw_duration <= *start_time + 0.001
            {
                return None;
            }
            let local_duration = *raw_duration - *start_time;
            if !local_duration.is_finite() || local_duration <= 0.001 {
                return None;
            }
            let improves_expected = index + 1 == raw_chunks.len()
                || (local_duration - expected_sec).abs() + 0.050
                    < (*raw_duration - expected_sec).abs();
            improves_expected.then_some(*start_time)
        })
        .collect::<Vec<_>>();

    let minimum_candidates = (raw_chunks.len() * 7).div_ceil(10);
    if candidates.len() < minimum_candidates.max(2) {
        return None;
    }

    candidates.sort_by(|a, b| a.total_cmp(b));
    let median_start = candidates[candidates.len() / 2];
    let tolerance_sec = (median_start * 0.20).clamp(0.250, 1.0);
    let mut adjusted_count = 0usize;
    let mut adjusted_chunks = Vec::with_capacity(raw_chunks.len());

    for (index, (path, raw_duration, start_time)) in raw_chunks.iter().enumerate() {
        let mut duration = *raw_duration;
        if start_time.is_finite()
            && (*start_time - median_start).abs() <= tolerance_sec
            && *raw_duration > *start_time + 0.001
        {
            let local_duration = *raw_duration - *start_time;
            let improves_expected = index + 1 == raw_chunks.len()
                || (local_duration - expected_sec).abs() + 0.050
                    < (*raw_duration - expected_sec).abs();
            if improves_expected && local_duration <= expected_sec * 2.0 {
                duration = local_duration;
                adjusted_count = adjusted_count.saturating_add(1);
            }
        }
        adjusted_chunks.push((path.clone(), duration));
    }

    if adjusted_count < minimum_candidates.max(2) {
        return None;
    }

    let raw_total = raw_chunks
        .iter()
        .map(|(_, duration, _)| *duration)
        .sum::<f64>();
    let adjusted_total = adjusted_chunks
        .iter()
        .map(|(_, duration)| *duration)
        .sum::<f64>();
    if !raw_total.is_finite()
        || !adjusted_total.is_finite()
        || adjusted_total <= 0.0
        || adjusted_total >= raw_total
    {
        return None;
    }
    let correction_ratio = (raw_total - adjusted_total) / raw_total;
    if !correction_ratio.is_finite() || correction_ratio <= 0.0 || correction_ratio > 0.10 {
        return None;
    }

    if let Some(timeline) = build_gemini_chunk_timeline(&adjusted_chunks, duration_sec, false) {
        return Some((timeline, adjusted_count, median_start));
    }
    build_gemini_chunk_timeline(&adjusted_chunks, duration_sec, true)
        .map(|timeline| (timeline, adjusted_count, median_start))
}

fn build_gemini_chunk_timeline_with_segment_schedule_fallback(
    raw_chunks: &[(PathBuf, f64, f64)],
    duration_sec: f64,
    segment_seconds: u32,
) -> Option<(Vec<AudioDescriptionPreparedChunk>, usize, usize, f64)> {
    if raw_chunks.len() < 2 || !duration_sec.is_finite() || duration_sec <= 0.0 {
        return None;
    }

    let expected_sec = segment_seconds.max(1) as f64;
    let expected_count = (duration_sec / expected_sec).ceil() as usize;
    if expected_count != raw_chunks.len() {
        return None;
    }

    let last_nominal_sec = duration_sec - expected_sec * (raw_chunks.len() - 1) as f64;
    if !last_nominal_sec.is_finite()
        || last_nominal_sec <= 0.001
        || last_nominal_sec > expected_sec * 1.25
    {
        return None;
    }

    // FFmpeg's segment muxer can cut a little before/after the requested boundary
    // because of keyframes. Preserve those real variations. Broadcast H.264 normally
    // has frequent keyframes, so only durations more than about 8% away from the known
    // segment schedule are treated as suspect metadata. This fallback is used only
    // after the historical timeline paths failed.
    let normal_tolerance_sec = (expected_sec * 0.08).clamp(2.0, 8.0);
    let non_last_count = raw_chunks.len() - 1;
    let plausible_non_last = raw_chunks[..non_last_count]
        .iter()
        .filter(|chunk| {
            let duration = chunk.1;
            duration.is_finite()
                && duration > 0.001
                && (duration - expected_sec).abs() <= normal_tolerance_sec
        })
        .count();
    let minimum_plausible = (non_last_count * 6).div_ceil(10);
    if plausible_non_last < minimum_plausible.max(1) {
        return None;
    }

    // reset_timestamps=1 should make prepared analysis chunks local/zero-based. A
    // small muxer rounding offset is fine, but if most chunks retain a real source
    // clock this is not the pattern this fallback is designed to repair.
    let near_zero_start_count = raw_chunks
        .iter()
        .filter(|chunk| {
            let start_time = chunk.2;
            start_time.is_finite() && start_time.abs() <= 0.500
        })
        .count();
    let minimum_zero_starts = (raw_chunks.len() * 8).div_ceil(10);
    if near_zero_start_count < minimum_zero_starts.max(2) {
        return None;
    }

    let mut replaced_count = 0usize;
    let mut repaired = Vec::with_capacity(raw_chunks.len());
    for (index, (path, raw_duration, _)) in raw_chunks.iter().enumerate() {
        let nominal = if index + 1 == raw_chunks.len() {
            last_nominal_sec
        } else {
            expected_sec
        };
        let tolerance = if index + 1 == raw_chunks.len() {
            (last_nominal_sec * 0.75).clamp(2.0, 8.0)
        } else {
            normal_tolerance_sec
        };
        let duration = if raw_duration.is_finite()
            && *raw_duration > 0.001
            && (*raw_duration - nominal).abs() <= tolerance
        {
            *raw_duration
        } else {
            replaced_count = replaced_count.saturating_add(1);
            nominal
        };
        repaired.push((path.clone(), duration));
    }

    if replaced_count * 10 > raw_chunks.len() * 4 {
        return None;
    }
    if replaced_count == 0 && plausible_non_last * 10 < non_last_count * 8 {
        return None;
    }

    let repaired_total = repaired.iter().map(|(_, duration)| *duration).sum::<f64>();
    if !repaired_total.is_finite() || repaired_total <= 0.0 {
        return None;
    }
    let residual_ratio = (repaired_total - duration_sec).abs() / duration_sec;
    if !residual_ratio.is_finite() || residual_ratio > 0.06 {
        return None;
    }

    let scale = duration_sec / repaired_total;
    if !scale.is_finite() || !(0.94..=1.06).contains(&scale) {
        return None;
    }

    let mut timeline = Vec::with_capacity(repaired.len());
    let mut cursor = 0.0_f64;
    for (index, (path, duration)) in repaired.iter().enumerate() {
        let start_sec = cursor;
        let end_sec = if index + 1 == repaired.len() {
            duration_sec
        } else {
            (start_sec + duration * scale).min(duration_sec)
        };
        if !end_sec.is_finite() || end_sec <= start_sec {
            return None;
        }
        timeline.push(AudioDescriptionPreparedChunk {
            path: path.to_string_lossy().to_string(),
            start_sec,
            end_sec,
        });
        cursor = end_sec;
    }

    Some((timeline, replaced_count, plausible_non_last, repaired_total))
}

fn clear_prepared_gemini_chunks(cache_dir: &Path) -> Result<(), String> {
    for entry in fs::read_dir(cache_dir)
        .map_err(|error| format!("Audio description: read chunk folder failed: {error}"))?
    {
        let path = entry
            .map_err(|error| format!("Audio description: read chunk entry failed: {error}"))?
            .path();
        let is_prepared_chunk = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("gemini_chunk_") && name.ends_with(".mkv"));
        if is_prepared_chunk {
            fs::remove_file(&path).map_err(|error| {
                format!(
                    "Audio description: remove stale Gemini chunk {} failed: {error}",
                    path.display()
                )
            })?;
        }
    }
    Ok(())
}

fn prepare_gemini_chunks_with_header_recovery(
    input_path: &Path,
    duration_sec: f64,
    cache_dir: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<AudioDescriptionPreparedChunk>, String> {
    let primary_error = match prepare_gemini_chunks(
        input_path,
        duration_sec,
        cache_dir,
        preferred_audio_stream_index,
        cancel,
    ) {
        Err(error) if both_chunk_headers_invalid(&error) => error,
        result => return result,
    };
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    crate::log_debug(&format!(
        "Audio description: both MKV segment headers failed; normalizing a temporary analysis copy with bundled FFmpeg. {primary_error}"
    ));
    let normalized = cache_dir.join("gemini_normalized.mp4");
    let result = (|| {
        let stream = audio_description_selected_audio_stream_index(
            input_path,
            preferred_audio_stream_index,
        )?;
        write_normalized_analysis_video(input_path, &normalized, stream, cancel)?;
        prepare_gemini_chunks(&normalized, duration_sec, cache_dir, None, cancel)
    })();
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    result.map_err(|error| format!("{primary_error}; normalized analysis copy failed: {error}"))
}

fn both_chunk_headers_invalid(error: &str) -> bool {
    let Some((primary, video_only)) = error.split_once("; video-only fallback failed: ") else {
        return false;
    };
    let invalid = "FFmpeg: failed to write segment header: Invalid argument (-22)";
    primary.strip_prefix("Audio description: FFmpeg chunk preparation failed: ") == Some(invalid)
        && video_only == invalid
}

fn prepare_gemini_chunks(
    input_path: &Path,
    duration_sec: f64,
    cache_dir: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<AudioDescriptionPreparedChunk>, String> {
    let input_size = fs::metadata(input_path)
        .map_err(|error| format!("Audio description: read media metadata failed: {error}"))?
        .len();
    if input_size == 0 {
        return Err(format!(
            "Audio description: Gemini input has unsupported size: {}",
            input_path.display()
        ));
    }
    if preferred_audio_stream_index.is_none()
        && duration_sec <= GEMINI_CHUNK_SECONDS as f64
        && input_size <= GEMINI_INLINE_TARGET_CHUNK_BYTES
    {
        return Ok(vec![AudioDescriptionPreparedChunk {
            path: input_path.to_string_lossy().to_string(),
            start_sec: 0.0,
            end_sec: duration_sec,
        }]);
    }

    let output_pattern = cache_dir.join("gemini_chunk_%04d.mkv");
    let mut segment_seconds = duration_sec.ceil().clamp(
        GEMINI_MIN_SEGMENT_SECONDS as f64,
        GEMINI_CHUNK_SECONDS as f64,
    ) as u32;
    let mut attempt = 1usize;
    let paths = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        clear_prepared_gemini_chunks(cache_dir)?;

        let primary_segment_result = crate::ffmpeg_export::segment_media_file_for_analysis(
            input_path,
            &output_pattern,
            segment_seconds,
            1,
            preferred_audio_stream_index,
            cancel,
            None,
        );
        if let Err(primary_error) = primary_segment_result {
            if primary_error == "cancelled" {
                return Err(primary_error);
            }
            if !primary_error.starts_with("FFmpeg: failed to write segment header:") {
                return Err(format!(
                    "Audio description: FFmpeg chunk preparation failed: {primary_error}"
                ));
            }

            crate::log_debug(&format!(
                "Audio description: Gemini chunk header failed with selected audio; retrying video-only analysis chunks. primary_error={primary_error}"
            ));
            clear_prepared_gemini_chunks(cache_dir)?;
            crate::ffmpeg_export::segment_media_file_for_analysis_video_only(
                input_path,
                &output_pattern,
                segment_seconds,
                1,
                cancel,
                None,
            )
            .map_err(|fallback_error| {
                if fallback_error == "cancelled" {
                    fallback_error
                } else {
                    format!(
                        "Audio description: FFmpeg chunk preparation failed: {primary_error}; video-only fallback failed: {fallback_error}"
                    )
                }
            })?;
            crate::log_debug(
                "Audio description: video-only Gemini chunk fallback succeeded; dialogue/silence analysis remains unchanged.",
            );
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }

        let mut prepared_paths = fs::read_dir(cache_dir)
            .map_err(|error| format!("Audio description: read chunk folder failed: {error}"))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("gemini_chunk_") && name.ends_with(".mkv"))
            })
            .collect::<Vec<_>>();
        prepared_paths.sort();
        if prepared_paths.is_empty() {
            return Err("Audio description: FFmpeg produced no Gemini chunks".to_string());
        }

        let max_chunk_bytes = prepared_paths
            .iter()
            .map(|path| {
                fs::metadata(path)
                    .map(|metadata| metadata.len())
                    .map_err(|error| {
                        format!("Audio description: read chunk metadata failed: {error}")
                    })
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .max()
            .unwrap_or(0);
        if max_chunk_bytes == 0 {
            return Err("Audio description: FFmpeg produced an empty Gemini chunk".to_string());
        }
        if max_chunk_bytes <= GEMINI_INLINE_TARGET_CHUNK_BYTES {
            crate::log_debug(&format!(
                "Audio description: adaptive analysis chunks ready segment_seconds={} max_chunk_mb={:.1}",
                segment_seconds,
                max_chunk_bytes as f64 / (1024.0 * 1024.0)
            ));
            break prepared_paths;
        }

        if attempt >= GEMINI_SEGMENT_RETRY_LIMIT || segment_seconds <= GEMINI_MIN_SEGMENT_SECONDS {
            crate::log_debug(&format!(
                "Audio description: adaptive Gemini chunk fallback segment_seconds={} max_chunk_mb={:.1}; Files API may be used",
                segment_seconds,
                max_chunk_bytes as f64 / (1024.0 * 1024.0)
            ));
            break prepared_paths;
        }

        let ratio = GEMINI_INLINE_TARGET_CHUNK_BYTES as f64 / max_chunk_bytes as f64;
        let proposed = (segment_seconds as f64 * ratio * 0.82).floor() as u32;
        let next_segment_seconds = proposed.max(GEMINI_MIN_SEGMENT_SECONDS).min(
            segment_seconds
                .saturating_sub(1)
                .max(GEMINI_MIN_SEGMENT_SECONDS),
        );
        crate::log_debug(&format!(
            "Audio description: adaptive Gemini chunk retry segment_seconds={} next_segment_seconds={} max_chunk_mb={:.1}",
            segment_seconds,
            next_segment_seconds,
            max_chunk_bytes as f64 / (1024.0 * 1024.0)
        ));
        segment_seconds = next_segment_seconds;
        attempt = attempt.saturating_add(1);
    };

    let path_count = paths.len();
    let mut measured_chunks = Vec::with_capacity(path_count);
    let mut raw_chunk_timings = Vec::with_capacity(path_count);
    for path in paths {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        let file_size = fs::metadata(&path)
            .map_err(|error| format!("Audio description: read chunk metadata failed: {error}"))?
            .len();
        if file_size == 0 || file_size >= GEMINI_MAX_CHUNK_BYTES {
            return Err(format!(
                "Audio description: Gemini chunk has unsupported size: {}",
                path.display()
            ));
        }
        let (raw_measured, format_start_sec) =
            crate::ffmpeg_export::media_duration_and_start_seconds(&path)
                .unwrap_or((segment_seconds as f64, 0.0));
        raw_chunk_timings.push((path.clone(), raw_measured, format_start_sec));
        let measured = normalize_prepared_gemini_chunk_duration(
            raw_measured,
            format_start_sec,
            segment_seconds,
        )
        .max(0.001);
        if (measured - raw_measured).abs() > 0.001 {
            crate::log_debug(&format!(
                "Audio description: normalized Gemini chunk duration {} raw={:.3}s start_time={:.3}s local={:.3}s",
                path.display(),
                raw_measured,
                format_start_sec,
                measured
            ));
        }
        measured_chunks.push((path, measured));
    }

    if let Some(chunks) = build_gemini_chunk_timeline(&measured_chunks, duration_sec, false) {
        return Ok(chunks);
    }

    // Keep the historical timeline untouched for every source where it is valid.
    // Some remuxed/segmented media report a small per-chunk duration overhead; over
    // many chunks that metadata drift can make the cursor reach the source duration
    // before the final file. Only in that already-invalid case, and only when the
    // total drift is small, proportionally reconcile measured chunk durations to the
    // known source duration. Large discrepancies remain hard failures rather than
    // being hidden by a fallback.
    let measured_total = measured_chunks
        .iter()
        .map(|(_, measured)| *measured)
        .sum::<f64>();
    let excess_ratio = if duration_sec > 0.0 {
        (measured_total - duration_sec) / duration_sec
    } else {
        f64::INFINITY
    };
    if measured_total.is_finite()
        && measured_total > duration_sec
        && excess_ratio.is_finite()
        && excess_ratio > 0.0
        && excess_ratio <= 0.02
    {
        crate::log_debug(&format!(
            "Audio description: Gemini chunk timeline fallback measured_total={:.3}s source_duration={:.3}s excess={:.3}% chunks={}",
            measured_total,
            duration_sec,
            excess_ratio * 100.0,
            path_count
        ));
        if let Some(chunks) = build_gemini_chunk_timeline(&measured_chunks, duration_sec, true) {
            return Ok(chunks);
        }
    }

    // A live/HLS recording can be a perfectly playable MP4 while carrying a small
    // positive timestamp origin inherited from the broadcaster. When Sonarpad later
    // remuxes that source into Matroska analysis chunks, the same small start_time can
    // be reflected in the reported duration of nearly every chunk. The historical
    // path and the existing <=2% drift fallback above intentionally stay unchanged.
    // Only after both have failed, recognize a repeated, coherent, sub-10-second
    // start_time and subtract it where doing so makes the chunk duration more
    // plausible for the requested segment size. Inconsistent/large offsets remain a
    // hard error so genuinely damaged files are never silently accepted.
    if let Some((chunks, adjusted_count, median_start)) =
        build_gemini_chunk_timeline_with_repeated_small_start_offset(
            &raw_chunk_timings,
            duration_sec,
            segment_seconds,
        )
    {
        crate::log_debug(&format!(
            "Audio description: Gemini chunk timeline repeated-start fallback activated start_time={:.3}s adjusted_chunks={}/{} source_duration={:.3}s measured_total={:.3}s",
            median_start, adjusted_count, path_count, duration_sec, measured_total
        ));
        return Ok(chunks);
    }

    // A second live-stream pattern keeps zero-based chunk timestamps but reports
    // implausible duration metadata for a small minority of segments. Summing those
    // container durations can exceed the source by several percent even though the
    // FFmpeg segment count exactly matches the requested schedule. Repair only the
    // outlier durations, preserve normal keyframe-sized variations, and accept the
    // result only if the segment structure is strong enough for a bounded final
    // reconciliation. The normal path and the historical <=2% fallback have already
    // failed before this code is reached.
    let segment_schedule_fallback = if measured_total.is_finite()
        && measured_total > duration_sec
        && excess_ratio.is_finite()
        && excess_ratio > 0.02
        && excess_ratio <= 0.10
    {
        build_gemini_chunk_timeline_with_segment_schedule_fallback(
            &raw_chunk_timings,
            duration_sec,
            segment_seconds,
        )
    } else {
        None
    };
    if let Some((chunks, replaced_count, plausible_count, repaired_total)) =
        segment_schedule_fallback
    {
        crate::log_debug(&format!(
            "Audio description: Gemini chunk timeline segment-schedule fallback activated replaced_chunks={}/{} plausible_non_last={} segment_seconds={} source_duration={:.3}s measured_total={:.3}s repaired_total={:.3}s",
            replaced_count,
            path_count,
            plausible_count,
            segment_seconds,
            duration_sec,
            measured_total,
            repaired_total
        ));
        return Ok(chunks);
    }

    let timing_preview = raw_chunk_timings
        .iter()
        .take(8)
        .enumerate()
        .map(|(index, (_, duration, start))| format!("{}:{:.3}/{:.3}", index + 1, duration, start))
        .collect::<Vec<_>>()
        .join(",");
    let mut largest_timings = raw_chunk_timings
        .iter()
        .enumerate()
        .map(|(index, (_, duration, start))| (index + 1, *duration, *start))
        .collect::<Vec<_>>();
    largest_timings.sort_by(|left, right| right.1.total_cmp(&left.1));
    let largest_preview = largest_timings
        .iter()
        .take(8)
        .map(|(index, duration, start)| format!("{}:{:.3}/{:.3}", index, duration, start))
        .collect::<Vec<_>>()
        .join(",");
    crate::log_debug(&format!(
        "Audio description: invalid Gemini chunk timeline diagnostics source_duration={:.3}s measured_total={:.3}s excess={:.3}% segment_seconds={} chunks={} expected_chunks={} first_raw_duration/start=[{}] largest_raw_duration/start=[{}]",
        duration_sec,
        measured_total,
        excess_ratio * 100.0,
        segment_seconds,
        path_count,
        (duration_sec / segment_seconds.max(1) as f64).ceil() as usize,
        timing_preview,
        largest_preview
    ));

    Err("Audio description: invalid Gemini chunk timeline".to_string())
}

fn gemini_media_invalid_argument(error: &str) -> bool {
    if error.starts_with("QWEN_MKV_TOO_LARGE:") {
        return true;
    }
    let lower = error.to_ascii_lowercase();
    let is_invalid_argument = lower.contains("invalid_argument")
        || lower.contains("invalid argument")
        || lower.contains("invalid value");
    let is_http_400 =
        lower.contains("400") || lower.contains("code': 400") || lower.contains("\"code\":400");
    let looks_like_credentials = lower.contains("api key")
        || lower.contains("api_key")
        || lower.contains("permission denied")
        || lower.contains("unauthenticated");
    is_http_400 && is_invalid_argument && !looks_like_credentials
}

fn gemini_media_processing_failed(error: &str) -> bool {
    if error.starts_with("QWEN_INVALID_MKV:") {
        return true;
    }
    let lower = error.to_ascii_lowercase();
    let looks_like_terminal_file_failure = (lower
        .contains("video processing failed on gemini's servers")
        && lower.contains("final state: failed"))
        || lower.contains("file_verification_failed")
        || (lower.contains("http 400 sonarpad ai request failed:")
            && lower.contains("file or media data")
            && lower.contains("empty, corrupted or malformed"));
    let looks_like_credentials = lower.contains("api key")
        || lower.contains("api_key")
        || lower.contains("permission denied")
        || lower.contains("unauthenticated")
        || lower.contains("invalid_session");
    looks_like_terminal_file_failure && !looks_like_credentials
}

fn prepare_gemini_compatibility_chunks(
    input_path: &Path,
    duration_sec: f64,
    cache_dir: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
    extension: &str,
    video_only_on_any_mux_error: bool,
) -> Result<Vec<AudioDescriptionPreparedChunk>, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }
    if cache_dir.exists() {
        fs::remove_dir_all(cache_dir).map_err(|error| {
            format!("Audio description: remove Gemini compatibility folder failed: {error}")
        })?;
    }
    fs::create_dir_all(cache_dir).map_err(|error| {
        format!("Audio description: create Gemini compatibility folder failed: {error}")
    })?;

    let extension = extension.trim_start_matches('.').to_ascii_lowercase();
    if extension != "mkv" && extension != "mp4" {
        return Err(format!(
            "Audio description: unsupported Gemini compatibility container: {extension}"
        ));
    }
    let output_pattern = cache_dir.join(format!("gemini_compat_%04d.{extension}"));
    let mut segment_seconds = duration_sec
        .ceil()
        .max(1.0)
        .min(GEMINI_CHUNK_SECONDS as f64) as u32;
    let mut attempt = 1usize;

    let paths = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        for entry in fs::read_dir(cache_dir).map_err(|error| {
            format!("Audio description: read Gemini compatibility folder failed: {error}")
        })? {
            let path = entry
                .map_err(|error| {
                    format!("Audio description: read Gemini compatibility entry failed: {error}")
                })?
                .path();
            if path.is_file() {
                fs::remove_file(&path).map_err(|error| {
                    format!(
                        "Audio description: remove stale Gemini compatibility chunk {} failed: {error}",
                        path.display()
                    )
                })?;
            }
        }

        let primary_result = crate::ffmpeg_export::segment_media_file_for_analysis(
            input_path,
            &output_pattern,
            segment_seconds,
            1,
            preferred_audio_stream_index,
            cancel,
            None,
        );
        if let Err(primary_error) = primary_result {
            if primary_error == "cancelled" {
                return Err(primary_error);
            }
            let may_drop_audio = video_only_on_any_mux_error
                || primary_error.starts_with("FFmpeg: failed to write segment header:");
            if !may_drop_audio {
                return Err(format!(
                    "Audio description: Gemini compatibility chunk preparation failed: {primary_error}"
                ));
            }
            crate::log_debug(&format!(
                "Audio description: Gemini compatibility {extension} mux failed; retrying video-only. error={primary_error}"
            ));
            for entry in fs::read_dir(cache_dir).map_err(|error| {
                format!("Audio description: read Gemini compatibility folder failed: {error}")
            })? {
                let path = entry
                    .map_err(|error| {
                        format!(
                            "Audio description: read Gemini compatibility entry failed: {error}"
                        )
                    })?
                    .path();
                if path.is_file() {
                    crate::log_if_err!(
                        fs::remove_file(path),
                        "Audio description: failed to remove Gemini compatibility chunk"
                    );
                }
            }
            crate::ffmpeg_export::segment_media_file_for_analysis_video_only(
                input_path,
                &output_pattern,
                segment_seconds,
                1,
                cancel,
                None,
            )
            .map_err(|fallback_error| {
                if fallback_error == "cancelled" {
                    fallback_error
                } else {
                    format!(
                        "Audio description: Gemini compatibility chunk preparation failed: {primary_error}; video-only fallback failed: {fallback_error}"
                    )
                }
            })?;
        }

        let mut prepared_paths = fs::read_dir(cache_dir)
            .map_err(|error| {
                format!("Audio description: read Gemini compatibility folder failed: {error}")
            })?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.starts_with("gemini_compat_")
                            && name.ends_with(&format!(".{extension}"))
                    })
            })
            .collect::<Vec<_>>();
        prepared_paths.sort();
        if prepared_paths.is_empty() {
            return Err(
                "Audio description: FFmpeg produced no Gemini compatibility chunks".to_string(),
            );
        }

        let max_chunk_bytes = prepared_paths
            .iter()
            .map(|path| {
                fs::metadata(path)
                    .map(|metadata| metadata.len())
                    .map_err(|error| {
                        format!(
                            "Audio description: read compatibility chunk metadata failed: {error}"
                        )
                    })
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .max()
            .unwrap_or(0);
        if max_chunk_bytes == 0 {
            return Err(
                "Audio description: FFmpeg produced an empty compatibility chunk".to_string(),
            );
        }
        if max_chunk_bytes <= GEMINI_COMPAT_TARGET_CHUNK_BYTES {
            crate::log_debug(&format!(
                "Audio description: Gemini compatibility chunks ready container={extension} segment_seconds={} max_chunk_mb={:.1}",
                segment_seconds,
                max_chunk_bytes as f64 / (1024.0 * 1024.0)
            ));
            break prepared_paths;
        }

        if attempt >= GEMINI_COMPAT_SEGMENT_RETRY_LIMIT
            || segment_seconds <= GEMINI_COMPAT_MIN_SEGMENT_SECONDS
        {
            return Err(format!(
                "Audio description: Gemini compatibility chunks remain too large: container={extension} segment_seconds={segment_seconds} max_chunk_mb={:.1}",
                max_chunk_bytes as f64 / (1024.0 * 1024.0)
            ));
        }

        let ratio = GEMINI_COMPAT_TARGET_CHUNK_BYTES as f64 / max_chunk_bytes as f64;
        let proposed = (segment_seconds as f64 * ratio * 0.80).floor() as u32;
        let next_segment_seconds = proposed.max(GEMINI_COMPAT_MIN_SEGMENT_SECONDS).min(
            segment_seconds
                .saturating_sub(1)
                .max(GEMINI_COMPAT_MIN_SEGMENT_SECONDS),
        );
        crate::log_debug(&format!(
            "Audio description: Gemini compatibility chunk retry container={extension} segment_seconds={} next_segment_seconds={} max_chunk_mb={:.1}",
            segment_seconds,
            next_segment_seconds,
            max_chunk_bytes as f64 / (1024.0 * 1024.0)
        ));
        segment_seconds = next_segment_seconds;
        attempt = attempt.saturating_add(1);
    };

    let path_count = paths.len();
    let mut measured_chunks = Vec::with_capacity(path_count);
    for path in paths {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        let file_size = fs::metadata(&path)
            .map_err(|error| {
                format!("Audio description: read compatibility chunk metadata failed: {error}")
            })?
            .len();
        if file_size == 0 || file_size >= GEMINI_MAX_CHUNK_BYTES {
            return Err(format!(
                "Audio description: Gemini compatibility chunk has unsupported size: {}",
                path.display()
            ));
        }
        let (raw_measured, format_start_sec) =
            crate::ffmpeg_export::media_duration_and_start_seconds(&path)
                .unwrap_or((segment_seconds as f64, 0.0));
        let measured = normalize_prepared_gemini_chunk_duration(
            raw_measured,
            format_start_sec,
            segment_seconds,
        )
        .max(0.001);
        measured_chunks.push((path, measured));
    }

    if let Some(chunks) = build_gemini_chunk_timeline(&measured_chunks, duration_sec, false) {
        return Ok(chunks);
    }
    if let Some(chunks) = build_gemini_chunk_timeline(&measured_chunks, duration_sec, true) {
        crate::log_debug(&format!(
            "Audio description: Gemini compatibility timeline reconciled container={extension} chunks={path_count}"
        ));
        return Ok(chunks);
    }
    Err(format!(
        "Audio description: invalid Gemini compatibility chunk timeline ({extension})"
    ))
}

fn read_wav_as_f32(path: &Path) -> Result<(Vec<f32>, u32, u16), String> {
    let reader = hound::WavReader::open(path)
        .map_err(|error| format!("Audio description: open synthesized WAV failed: {error}"))?;
    let spec = reader.spec();
    let sample_rate = spec.sample_rate.max(1);
    let channels = spec.channels.max(1);
    let mut samples = Vec::new();
    match spec.sample_format {
        hound::SampleFormat::Float => {
            for sample in reader.into_samples::<f32>() {
                samples.push(
                    sample
                        .map_err(|error| format!("Audio description: WAV sample failed: {error}"))?
                        .clamp(-1.0, 1.0),
                );
            }
        }
        hound::SampleFormat::Int if spec.bits_per_sample <= 16 => {
            let reader = hound::WavReader::open(path).map_err(|error| {
                format!("Audio description: reopen synthesized WAV failed: {error}")
            })?;
            for sample in reader.into_samples::<i16>() {
                samples.push(
                    sample
                        .map_err(|error| format!("Audio description: WAV sample failed: {error}"))?
                        as f32
                        / 32768.0,
                );
            }
        }
        hound::SampleFormat::Int => {
            let reader = hound::WavReader::open(path).map_err(|error| {
                format!("Audio description: reopen synthesized WAV failed: {error}")
            })?;
            let denominator = ((1_i64 << (spec.bits_per_sample - 1)) - 1).max(1) as f32;
            for sample in reader.into_samples::<i32>() {
                samples.push(
                    sample
                        .map_err(|error| format!("Audio description: WAV sample failed: {error}"))?
                        as f32
                        / denominator,
                );
            }
        }
    }
    if samples.is_empty() {
        return Err("Audio description: synthesized audio is empty".to_string());
    }
    Ok((samples, sample_rate, channels))
}

fn rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    let sum = samples
        .iter()
        .map(|sample| {
            let value = *sample as f64;
            value * value
        })
        .sum::<f64>();
    let rms = (sum / samples.len() as f64).sqrt();
    if rms <= 1.0e-9 {
        -120.0
    } else {
        (20.0 * rms.log10()) as f32
    }
}

/// Reproduces Omni's Edge cleanup rule on decoded PCM: threshold is the louder
/// of -55 dBFS and average-35 dB, scan in 5 ms steps using a 60 ms window,
/// preserve 30 ms after the last non-silent window, and trim only at least 60 ms.
fn trim_edge_trailing_silence(samples: &mut Vec<f32>, sample_rate: u32, channels: u16) -> usize {
    if samples.is_empty() {
        return 0;
    }
    let channels = channels.max(1) as usize;
    let frames = samples.len() / channels;
    let minimum_input_frames = ((sample_rate as u64 * 100) / 1000).max(1) as usize;
    if frames < minimum_input_frames {
        return 0;
    }

    let threshold_db = (-55.0_f32).max(rms_dbfs(samples) - 35.0);
    let seek_frames = ((sample_rate as u64 * EDGE_TRAILING_SEEK_MS) / 1000).max(1) as usize;
    let window_frames = ((sample_rate as u64 * EDGE_TRAILING_WINDOW_MS) / 1000).max(1) as usize;
    if frames < window_frames {
        return 0;
    }
    let keep_frames = ((sample_rate as u64 * EDGE_TRAILING_KEEP_MS) / 1000) as usize;
    let minimum_remove_frames =
        ((sample_rate as u64 * EDGE_TRAILING_MIN_REMOVE_MS) / 1000).max(1) as usize;

    // Match pydub.detect_nonsilent(min_silence_len=60, seek_step=5):
    // collect every silent 60 ms window, merge overlapping windows, then take
    // the end of the final non-silent range and retain another 30 ms.
    let last_slice_start = frames.saturating_sub(window_frames);
    let mut slice_starts: Vec<usize> = (0..=last_slice_start).step_by(seek_frames).collect();
    if slice_starts.last().copied() != Some(last_slice_start) {
        slice_starts.push(last_slice_start);
    }
    let mut silent_starts = Vec::new();
    for start in slice_starts {
        let end = start.saturating_add(window_frames).min(frames);
        let start_sample = start.saturating_mul(channels);
        let end_sample = end.saturating_mul(channels).min(samples.len());
        if rms_dbfs(&samples[start_sample..end_sample]) <= threshold_db {
            silent_starts.push(start);
        }
    }
    let Some(mut previous) = silent_starts.first().copied() else {
        return 0;
    };
    let mut current_start = previous;
    let mut silent_ranges = Vec::new();
    for start in silent_starts.into_iter().skip(1) {
        let continuous = start == previous.saturating_add(seek_frames);
        let has_gap = start > previous.saturating_add(window_frames);
        if !continuous && has_gap {
            silent_ranges.push((
                current_start,
                previous.saturating_add(window_frames).min(frames),
            ));
            current_start = start;
        }
        previous = start;
    }
    silent_ranges.push((
        current_start,
        previous.saturating_add(window_frames).min(frames),
    ));

    if silent_ranges.len() == 1 && silent_ranges[0] == (0, frames) {
        return 0;
    }
    let mut previous_silence_end = 0_usize;
    let mut last_nonsilent_end = None;
    for (silence_start, silence_end) in &silent_ranges {
        if *silence_start > previous_silence_end {
            last_nonsilent_end = Some(*silence_start);
        }
        previous_silence_end = previous_silence_end.max(*silence_end);
    }
    if previous_silence_end < frames {
        last_nonsilent_end = Some(frames);
    }
    let Some(last_active_frame) = last_nonsilent_end else {
        return 0;
    };

    let keep_until = last_active_frame.saturating_add(keep_frames).min(frames);
    let removable_frames = frames.saturating_sub(keep_until);
    if removable_frames < minimum_remove_frames {
        return 0;
    }
    let old_len = samples.len();
    samples.truncate(keep_until.saturating_mul(channels));
    old_len.saturating_sub(samples.len())
}

fn normalize_audio_description_pronunciation(text: &str) -> String {
    text.replace('_', " ")
        .split_inclusive(|c: char| !c.is_alphanumeric())
        .map(|part| {
            if part.eq_ignore_ascii_case("dr.") {
                "dr"
            } else if part.eq_ignore_ascii_case("mr.") {
                "mr"
            } else if let Some(initial) = part.strip_suffix('.')
                && initial.chars().count() == 1
                && initial.chars().all(char::is_alphabetic)
            {
                initial
            } else {
                part
            }
        })
        .collect()
}

fn audio_description_tts_chunks(text: &str, job: &AudioDescriptionJob) -> Vec<TtsChunk> {
    // Pronunciation-only normalization: keep the generated description and the
    // scheduling pipeline untouched; avoid underscores and pauses after Dr./Mr. or initials.
    let pronunciation_text = normalize_audio_description_pronunciation(text);
    split_into_tts_chunks(&pronunciation_text, false, &job.dictionary, job.tts_engine)
}

fn audio_description_samples_have_signal(samples: &[f32]) -> bool {
    samples
        .iter()
        .any(|sample| sample.is_finite() && sample.abs() > 0.00001)
}

fn audio_description_tts_error_is_empty_output(error: &str) -> bool {
    let normalized = error.to_ascii_lowercase();
    normalized.contains("decoded audio contains no samples")
        || normalized.contains("audio contains no samples")
        || normalized.contains("empty wav")
        || normalized.contains("zero samples")
}

fn audio_description_tts_error_is_empty_after_dictionary(error: &str) -> bool {
    error.starts_with("Audio description: TTS cue ")
        && error.ends_with(" is empty after dictionary/normalization")
}

fn wait_for_empty_tts_retry(cancel: &AtomicBool) -> Result<(), String> {
    const RETRY_DELAY: Duration = Duration::from_millis(750);
    const POLL_DELAY: Duration = Duration::from_millis(75);
    let mut waited = Duration::ZERO;
    while waited < RETRY_DELAY {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        let remaining = RETRY_DELAY.saturating_sub(waited);
        let sleep_for = remaining.min(POLL_DELAY);
        std::thread::sleep(sleep_for);
        waited = waited.saturating_add(sleep_for);
    }
    Ok(())
}

fn synthesize_description(
    text: &str,
    index: usize,
    job: &AudioDescriptionJob,
    cache_dir: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<(Arc<[f32]>, u32, u16), String> {
    synthesize_description_with_recovery(text, index, job, cache_dir, cancel, false)
}

// Internal batch recovery only: this signal never reaches the UI. Once the batch
// is serial, empty outputs continue retrying indefinitely until success/cancel.
const SAPI5_EMPTY_OUTPUT_RETRY: &str =
    "SAPI5 isolated synthesis failed: repeated empty WAV; retry with lower concurrency";

fn empty_tts_needs_batch_recovery(engine: TtsEngine, parallel_batch: bool, attempts: u64) -> bool {
    engine == TtsEngine::Sapi5 && parallel_batch && attempts >= 3
}

fn wait_for_empty_description_retry(
    engine: TtsEngine,
    parallel_batch: bool,
    attempts: u64,
    cancel: &AtomicBool,
) -> Result<(), String> {
    wait_for_empty_tts_retry(cancel)?;
    if empty_tts_needs_batch_recovery(engine, parallel_batch, attempts) {
        return Err(SAPI5_EMPTY_OUTPUT_RETRY.to_string());
    }
    Ok(())
}

fn synthesize_description_with_recovery(
    text: &str,
    index: usize,
    job: &AudioDescriptionJob,
    cache_dir: &Path,
    cancel: Arc<AtomicBool>,
    parallel_batch: bool,
) -> Result<(Arc<[f32]>, u32, u16), String> {
    let output = cache_dir.join(format!("description_{index:05}.wav"));
    let chunks = audio_description_tts_chunks(text, job);
    if chunks.is_empty() {
        return Err(format!(
            "Audio description: TTS cue {} is empty after dictionary/normalization",
            index
        ));
    }
    let options = AudiobookCommonOptions {
        voice: &job.tts_voice,
        output: &output,
        progress_hwnd: HWND(0),
        cancel: cancel.clone(),
        language: job.tts_language,
        part_naming_mode: AudiobookPartNamingMode::TitleNumber,
        part_announcement_mode: AudiobookPartAnnouncementMode::None,
        audiobook_title: "",
        audiobook_bitrate_kbps: job.audiobook_bitrate_kbps,
        rate: job.tts_rate,
        pitch: job.tts_pitch,
        volume: job.tts_volume,
        sapi4_threads: None,
    };
    let config = MixedAudiobookConfig {
        main_engine: job.tts_engine,
    };
    let mut empty_attempt = 0_u64;

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        if output.exists() {
            crate::log_if_err!(
                fs::remove_file(&output),
                "Audio description stale TTS output cleanup failed"
            );
        }

        let mut progress = 0_usize;
        if let Err(error) = crate::tts_engine::render_mixed_audiobook_part_in_language(
            &chunks,
            &mut progress,
            &output,
            &options,
            &config,
            Some(&job.language_code),
        ) {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".to_string());
            }
            if audio_description_tts_error_is_empty_output(&error) {
                empty_attempt = empty_attempt.saturating_add(1);
                crate::log_debug(&format!(
                    "Audio description: cue {} TTS renderer reported empty audio, retrying indefinitely; empty_attempt={} error={}",
                    index, empty_attempt, error
                ));
                crate::log_if_err!(
                    fs::remove_file(&output),
                    "Audio description empty TTS output cleanup failed"
                );
                wait_for_empty_description_retry(
                    job.tts_engine,
                    parallel_batch,
                    empty_attempt,
                    cancel.as_ref(),
                )?;
                continue;
            }
            return Err(error);
        }
        if !output.is_file() {
            empty_attempt = empty_attempt.saturating_add(1);
            crate::log_debug(&format!(
                "Audio description: cue {} TTS returned success without an output WAV, retrying indefinitely; empty_attempt={} path={}",
                index,
                empty_attempt,
                output.display()
            ));
            wait_for_empty_description_retry(
                job.tts_engine,
                parallel_batch,
                empty_attempt,
                cancel.as_ref(),
            )?;
            continue;
        }

        let output_len = fs::metadata(&output)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if output_len <= 44 {
            empty_attempt = empty_attempt.saturating_add(1);
            crate::log_debug(&format!(
                "Audio description: cue {} produced an empty WAV ({} bytes), retrying indefinitely; empty_attempt={}",
                index, output_len, empty_attempt
            ));
            crate::log_if_err!(
                fs::remove_file(&output),
                "Audio description empty TTS output cleanup failed"
            );
            wait_for_empty_description_retry(
                job.tts_engine,
                parallel_batch,
                empty_attempt,
                cancel.as_ref(),
            )?;
            continue;
        }

        let (mut samples, sample_rate, channels) = match read_wav_as_f32(&output) {
            Ok(audio) => audio,
            Err(error) if output_len <= 128 => {
                empty_attempt = empty_attempt.saturating_add(1);
                crate::log_debug(&format!(
                    "Audio description: cue {} produced an unreadable tiny WAV ({} bytes: {}), retrying indefinitely; empty_attempt={}",
                    index, output_len, error, empty_attempt
                ));
                crate::log_if_err!(
                    fs::remove_file(&output),
                    "Audio description empty TTS output cleanup failed"
                );
                wait_for_empty_description_retry(
                    job.tts_engine,
                    parallel_batch,
                    empty_attempt,
                    cancel.as_ref(),
                )?;
                continue;
            }
            Err(error) => return Err(error),
        };
        if job.tts_engine == TtsEngine::Edge {
            let removed = trim_edge_trailing_silence(&mut samples, sample_rate, channels);
            if removed > 0 {
                crate::log_debug(&format!(
                    "Audio description: removed {} trailing Edge PCM samples from cue {}",
                    removed, index
                ));
            }
        }
        crate::log_if_err!(
            fs::remove_file(&output),
            "Audio description cleanup operation failed"
        );

        if samples.is_empty() || !audio_description_samples_have_signal(&samples) {
            empty_attempt = empty_attempt.saturating_add(1);
            crate::log_debug(&format!(
                "Audio description: TTS cue {} contains no audible PCM signal, retrying indefinitely; empty_attempt={}",
                index, empty_attempt
            ));
            wait_for_empty_description_retry(
                job.tts_engine,
                parallel_batch,
                empty_attempt,
                cancel.as_ref(),
            )?;
            continue;
        }
        return Ok((Arc::from(samples), sample_rate, channels));
    }
}

fn synthesize_description_tasks_parallel<F>(
    tasks: &[AudioDescriptionSynthesisTask],
    job: &AudioDescriptionJob,
    cache_dir: &Path,
    cancel: Arc<AtomicBool>,
    on_completed: F,
) -> Result<Vec<SynthesizedDescription>, String>
where
    F: FnMut(usize, usize),
{
    if tasks.is_empty() {
        return Ok(Vec::new());
    }
    let parallelism = audiobook_synthesis_parallelism(job.tts_engine, &job.tts_voice)
        .min(tasks.len())
        .max(1);
    crate::log_debug(&format!(
        "Audio description: parallel TTS enabled engine={:?} descriptions={} concurrency={}",
        job.tts_engine,
        tasks.len(),
        parallelism
    ));

    let (synthesized, final_limit) = run_description_batches(
        tasks.len(),
        job.tts_engine,
        parallelism,
        cancel.as_ref(),
        |batch_indices| {
            let parallel_batch = batch_indices.len() > 1;
            std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(batch_indices.len());
                for &index in batch_indices {
                    let task = &tasks[index];
                    let cancel = cancel.clone();
                    handles.push(scope.spawn(move || {
                        let mut overridden_job;
                        let synthesis_job = if let Some(rate) = task.tts_rate_override.filter(|_| job.tts_engine != TtsEngine::Gemini) {
                            overridden_job = job.clone();
                            overridden_job.tts_rate = rate;
                            &overridden_job
                        } else {
                            job
                        };
                        let synthesis = synthesize_description_with_recovery(
                            &task.text,
                            task.synthesis_index,
                            synthesis_job,
                            cache_dir,
                            cancel.clone(),
                            parallel_batch,
                        );
                        let (samples, sample_rate, channels) = match synthesis {
                            Ok(values) => values,
                            Err(error)
                                if audio_description_tts_error_is_empty_after_dictionary(&error) =>
                            {
                                crate::log_debug(&format!(
                                    "Audio description: skipping TTS cue {} because it is empty after dictionary/normalization",
                                    task.synthesis_index
                                ));
                                return Ok::<Option<SynthesizedDescription>, String>(None);
                            }
                            Err(error) => return Err(error),
                        };
                        let samples = if job.tts_engine == TtsEngine::Gemini {
                            if let Some(rate) = task.tts_rate_override {
                                crate::bass_output::accelerate_description_pcm(&samples, sample_rate, channels,
                                    ((f64::from(rate) + 100.0) / (f64::from(job.tts_rate) + 100.0)).clamp(1.0, 1.2), &cancel)?
                            } else { samples }
                        } else { samples };
                        Ok::<Option<SynthesizedDescription>, String>(Some(
                            SynthesizedDescription {
                                tts_rate_override: task.tts_rate_override,
                                original_index: task.original_index,
                                text: task.text.clone(),
                                desired_start_sec: task.desired_start_sec,
                                visual_start_sec: task.visual_start_sec,
                                visual_evidence_time_sec: task.visual_evidence_time_sec,
                                mandatory: task.mandatory,
                                slot_start_sec: task.slot_start_sec,
                                slot_end_sec: task.slot_end_sec,
                                samples,
                                sample_rate,
                                channels,
                            },
                        ))
                    }));
                }
                handles
                    .into_iter()
                    .map(|handle| {
                        handle.join().unwrap_or_else(|_| {
                            Err("Audio description: parallel TTS worker panicked".to_string())
                        })
                    })
                    .collect::<Vec<_>>()
            })
        },
        on_completed,
    )?;
    if final_limit < parallelism {
        crate::tts_engine::remember_audio_description_sapi5_limit(&job.tts_voice, final_limit);
        crate::log_debug(&format!(
            "Audio description: SAPI5 export completed; remembering concurrency={final_limit} voice={:?}",
            job.tts_voice
        ));
    }
    Ok(synthesized.into_iter().flatten().collect())
}

fn run_description_batches<T, B, P>(
    count: usize,
    engine: TtsEngine,
    mut parallelism: usize,
    cancel: &AtomicBool,
    mut synthesize_batch: B,
    mut on_completed: P,
) -> Result<(Vec<T>, usize), String>
where
    B: FnMut(&[usize]) -> Vec<Result<T, String>>,
    P: FnMut(usize, usize),
{
    let mut synthesized: Vec<Option<T>> = (0..count).map(|_| None).collect();
    let mut pending: std::collections::VecDeque<usize> = (0..count).collect();
    let mut completed = 0_usize;
    while !pending.is_empty() {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        let batch_indices: Vec<usize> = pending.drain(..pending.len().min(parallelism)).collect();
        let batch_results = synthesize_batch(&batch_indices);
        if batch_results.len() != batch_indices.len() {
            return Err("Audio description: incomplete synthesis batch".to_string());
        }

        let mut worker_error = None;
        for (index, result) in batch_indices.into_iter().zip(batch_results) {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".to_string());
            }
            match result {
                Ok(description) => {
                    synthesized[index] = Some(description);
                    completed += 1;
                    on_completed(completed, count);
                }
                Err(error)
                    if audio_description_sapi5_retry_limit(engine, parallelism, &error)
                        .is_some() =>
                {
                    pending.push_front(index);
                    worker_error = Some(error);
                }
                Err(error) => return Err(error),
            }
        }
        if let Some(error) = worker_error {
            let previous = parallelism;
            parallelism = (parallelism / 2).max(1);
            crate::log_debug(&format!(
                "Audio description: isolated SAPI5 failure; concurrency={previous} retry_concurrency={parallelism} completed={completed} pending={} error={error}",
                pending.len()
            ));
        }
    }
    let result = synthesized
        .into_iter()
        .map(|item| item.ok_or_else(|| "Audio description: missing synthesis result".to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((result, parallelism))
}

fn audio_description_sapi5_retry_limit(
    engine: TtsEngine,
    current: usize,
    error: &str,
) -> Option<usize> {
    (engine == TtsEngine::Sapi5
        && current > 1
        && error.contains("SAPI5 isolated synthesis failed:"))
    .then(|| (current / 2).max(1))
}

fn normalize_intervals(intervals: &[BridgeInterval], duration_sec: f64) -> Vec<(f64, f64)> {
    let mut values: Vec<(f64, f64)> = intervals
        .iter()
        .filter_map(|interval| {
            let start = interval.start_sec.max(0.0).min(duration_sec);
            let end = interval.end_sec.max(start).min(duration_sec);
            (end > start).then_some((start, end))
        })
        .collect();
    values.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in values {
        if let Some(last) = merged.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    merged
}

fn speech_free_intervals(protected: &[(f64, f64)], duration_sec: f64) -> Vec<(f64, f64)> {
    let mut free = Vec::new();
    let mut cursor = 0.0_f64;
    for (start, end) in protected {
        if *start > cursor {
            free.push((cursor, *start));
        }
        cursor = cursor.max(*end);
    }
    if duration_sec > cursor {
        free.push((cursor, duration_sec));
    }
    free
}

#[cfg(test)]
#[test]
fn maximum_description_space_matches_actual_reserved_gap() {
    let free = subtract_reserved_intervals(&[(1050.406, 1053.695)], &[(1050.406, 1050.806)]);
    let available = maximum_description_space(&free, 1050.331);
    assert!((available - 2.889).abs() < 0.00001);
    assert!(choose_slot(&free, 1050.406, 1050.331, 3.120, 0.0).is_none());
    assert!(choose_slot(&free, 1050.406, 1050.331, available - 0.001, 0.0).is_some());
    assert_eq!(maximum_description_space(&[(0.0, 3.0)], 20.0), 0.0);
    assert_eq!(maximum_description_space(&[(0.0, 10.0)], 8.0), 7.0);
}

// Use the same visual-start bounds as choose_slot, on gaps after reservations.
fn maximum_description_space(free: &[(f64, f64)], visual_start: f64) -> f64 {
    let lower = (visual_start - MAX_SHIFT_SEC).max(0.0);
    let upper = visual_start + MAX_SHIFT_SEC;
    free.iter()
        .filter_map(|(start, end)| {
            let start = start.max(lower);
            (start <= upper && *end > start).then_some(*end - start)
        })
        .fold(0.0, f64::max)
}

fn choose_slot(
    free: &[(f64, f64)],
    desired_start: f64,
    visual_start: f64,
    required_duration: f64,
    earliest_start: f64,
) -> Option<f64> {
    let visual_lower = (visual_start - MAX_SHIFT_SEC).max(0.0);
    let visual_upper = visual_start + MAX_SHIFT_SEC;
    free.iter()
        .filter_map(|(gap_start, gap_end)| {
            let lower = gap_start.max(earliest_start).max(visual_lower);
            let upper = (gap_end - required_duration).min(visual_upper);
            if upper < lower {
                return None;
            }
            let start = desired_start.clamp(lower, upper);
            let distance_from_visual_origin = (start - visual_start).abs();
            (distance_from_visual_origin <= MAX_SHIFT_SEC + f64::EPSILON)
                .then_some(((start - desired_start).abs(), start))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, start)| start)
}

fn choose_pause_anchor(
    free: &[(f64, f64)],
    desired_start: f64,
    visual_start: f64,
    earliest_start: f64,
) -> Option<f64> {
    let visual_lower = (visual_start - MAX_SHIFT_SEC).max(0.0);
    let visual_upper = visual_start + MAX_SHIFT_SEC;
    free.iter()
        .filter_map(|(gap_start, gap_end)| {
            let lower = gap_start.max(earliest_start).max(visual_lower);
            let upper = (gap_end - MIN_EXTENDED_ANCHOR_SEC).min(visual_upper);
            if upper < lower {
                return None;
            }
            let start = desired_start.clamp(lower, upper);
            let distance_from_visual_origin = (start - visual_start).abs();
            (distance_from_visual_origin <= MAX_SHIFT_SEC + f64::EPSILON)
                .then_some(((start - desired_start).abs(), start))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, start)| start)
}

fn subtract_reserved_intervals(free: &[(f64, f64)], reserved: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut blocks = reserved.to_vec();
    blocks.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in blocks {
        if let Some(last) = merged.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
        } else if end > start {
            merged.push((start, end));
        }
    }

    let mut available = Vec::new();
    for (free_start, free_end) in free {
        let mut cursor = *free_start;
        for (block_start, block_end) in &merged {
            if *block_end <= cursor || *block_start >= *free_end {
                continue;
            }
            if *block_start > cursor {
                available.push((cursor, (*block_start).min(*free_end)));
            }
            cursor = cursor.max(*block_end);
            if cursor >= *free_end {
                break;
            }
        }
        if cursor < *free_end {
            available.push((cursor, *free_end));
        }
    }
    available
}

fn restrict_to_mandatory_slot(
    free: &[(f64, f64)],
    description: &SynthesizedDescription,
) -> Vec<(f64, f64)> {
    let (Some(slot_start), Some(slot_end)) = (description.slot_start_sec, description.slot_end_sec)
    else {
        return free.to_vec();
    };
    free.iter()
        .filter_map(|(start, end)| {
            let clipped_start = (*start).max(slot_start);
            let clipped_end = (*end).min(slot_end);
            (clipped_end > clipped_start).then_some((clipped_start, clipped_end))
        })
        .collect()
}

fn schedule_synthesized_descriptions(
    descriptions: &[SynthesizedDescription],
    protected_intervals: &[BridgeInterval],
    duration_sec: f64,
    allow_extended_pauses: bool,
) -> (Vec<ScheduledDescription>, Vec<DroppedDescription>) {
    let protected = normalize_intervals(protected_intervals, duration_sec);
    let free = speech_free_intervals(&protected, duration_sec);
    let mut mandatory: Vec<SynthesizedDescription> = descriptions
        .iter()
        .filter(|description| description.mandatory)
        .cloned()
        .collect();
    let mut optional: Vec<SynthesizedDescription> = descriptions
        .iter()
        .filter(|description| !description.mandatory)
        .cloned()
        .collect();
    mandatory.sort_by(|left, right| left.desired_start_sec.total_cmp(&right.desired_start_sec));
    optional.sort_by(|left, right| left.desired_start_sec.total_cmp(&right.desired_start_sec));

    let mut ordered = mandatory;
    ordered.extend(optional);
    let mut scheduled = Vec::new();
    let mut dropped = Vec::new();
    let mut reserved: Vec<(f64, f64)> = Vec::new();

    for description in ordered {
        let frames = description.samples.len() / description.channels.max(1) as usize;
        let required = frames as f64 / description.sample_rate.max(1) as f64;
        let available = subtract_reserved_intervals(&free, &reserved);
        let candidates = if description.mandatory {
            restrict_to_mandatory_slot(&available, &description)
        } else {
            available
        };

        if let Some(start) = choose_slot(
            &candidates,
            description.desired_start_sec,
            description.visual_start_sec,
            required.max(0.001),
            0.0,
        ) {
            reserved.push((start, start + required.max(0.001)));
            scheduled.push(ScheduledDescription {
                tts_rate_override: description.tts_rate_override,
                original_index: description.original_index,
                text: description.text,
                desired_start_sec: description.visual_start_sec,
                visual_evidence_time_sec: description.visual_evidence_time_sec,
                start_sec: start,
                samples: description.samples,
                sample_rate: description.sample_rate,
                channels: description.channels,
                extended_pause: false,
            });
            continue;
        }
        if allow_extended_pauses
            && let Some(anchor) = choose_pause_anchor(
                &candidates,
                description.desired_start_sec,
                description.visual_start_sec,
                0.0,
            )
        {
            reserved.push((anchor, anchor + MIN_EXTENDED_ANCHOR_SEC));
            scheduled.push(ScheduledDescription {
                tts_rate_override: description.tts_rate_override,
                original_index: description.original_index,
                text: description.text,
                desired_start_sec: description.visual_start_sec,
                visual_evidence_time_sec: description.visual_evidence_time_sec,
                start_sec: anchor,
                samples: description.samples,
                sample_rate: description.sample_rate,
                channels: description.channels,
                extended_pause: true,
            });
        } else {
            dropped.push(DroppedDescription {
                original_index: description.original_index,
                text: description.text,
                desired_start_sec: description.visual_start_sec,
                tts_duration_sec: required,
            });
        }
    }
    scheduled.sort_by(|left, right| left.start_sec.total_cmp(&right.start_sec));
    (scheduled, dropped)
}

// Called only after the normal scheduler has finished. Accepted cues are never moved.
#[allow(clippy::too_many_arguments)]
fn recover_descriptions_with_native_rate<F>(
    gemini_tempo: Option<&Arc<AtomicBool>>,
    descriptions: &[SynthesizedDescription],
    protected_intervals: &[BridgeInterval],
    duration_sec: f64,
    base_rate: i32,
    scheduled: &mut Vec<ScheduledDescription>,
    dropped: &mut Vec<DroppedDescription>,
    mut resynthesize: F,
) -> Result<(), String>
where
    F: FnMut(&SynthesizedDescription, i32) -> Result<(Arc<[f32]>, u32, u16), String>,
{
    if dropped.is_empty() || base_rate <= -100 {
        return Ok(());
    }
    let free = speech_free_intervals(
        &normalize_intervals(protected_intervals, duration_sec),
        duration_sec,
    );
    let mut reserved: Vec<_> = scheduled
        .iter()
        .map(|cue| {
            (
                cue.start_sec,
                cue.start_sec
                    + if cue.extended_pause {
                        MIN_EXTENDED_ANCHOR_SEC
                    } else {
                        scheduled_duration_sec(cue)
                    },
            )
        })
        .collect();
    let mut remaining = Vec::new();
    'rejected: for rejected in dropped.iter() {
        let Some(original) = descriptions
            .iter()
            .find(|cue| cue.original_index == rejected.original_index)
        else {
            remaining.push(rejected.clone());
            continue;
        };
        // A saved accelerated cue must not gain another 10-20% on each export.
        if original.tts_rate_override.is_some() {
            remaining.push(rejected.clone());
            continue;
        }
        let available = subtract_reserved_intervals(&free, &reserved);
        let candidates = if original.mandatory {
            restrict_to_mandatory_slot(&available, original)
        } else {
            available
        };
        let rates = [110_i64, 115, 120].into_iter().filter_map(|percent| {
            let baseline = i64::from(base_rate) + 100;
            let rate = i32::try_from(baseline * percent / 100 - 100).ok()?;
            if rate <= base_rate {
                return None;
            }
            // Gemini must validate the rendered audio, including after a text edit.
            // Never skip local tempo attempts on the basis of the duration estimate.
            if gemini_tempo.is_some() {
                return Some(rate);
            }
            let multiplier = (f64::from(rate) + 100.0) / baseline as f64;
            choose_slot(
                &candidates,
                original.desired_start_sec,
                original.visual_start_sec,
                rejected.tts_duration_sec / multiplier,
                0.0,
            )
            .map(|_| rate)
        });
        for rate in rates {
            let audio = if let Some(cancel) = gemini_tempo {
                crate::bass_output::accelerate_description_pcm(
                    &original.samples,
                    original.sample_rate,
                    original.channels,
                    (f64::from(rate) + 100.0) / (f64::from(base_rate) + 100.0),
                    cancel,
                )
                .map(|samples| (samples, original.sample_rate, original.channels))
            } else {
                resynthesize(original, rate)
            };
            let (samples, sample_rate, channels) = match audio {
                Ok(audio) => audio,
                Err(error) if error == "cancelled" => return Err(error),
                Err(error) => {
                    crate::log_debug(&format!(
                        "Audio description: native-rate fallback failed cue={} rate={} error={error}",
                        original.original_index, rate,
                    ));
                    break;
                }
            };
            let actual = samples.len() as f64 / channels.max(1) as f64 / sample_rate.max(1) as f64;
            let start = if actual > 0.0 && audio_description_samples_have_signal(&samples) {
                choose_slot(
                    &candidates,
                    original.desired_start_sec,
                    original.visual_start_sec,
                    actual,
                    0.0,
                )
            } else {
                None
            };
            crate::log_debug(&format!(
                "Audio description: native-rate fallback cue={} base_rate={} retry_rate={} original={:.3}s actual={:.3}s accepted={}",
                original.original_index,
                base_rate,
                rate,
                rejected.tts_duration_sec,
                actual,
                start.is_some(),
            ));
            if let Some(start) = start {
                reserved.push((start, start + actual));
                scheduled.push(ScheduledDescription {
                    tts_rate_override: Some(rate),
                    original_index: original.original_index,
                    text: original.text.clone(),
                    desired_start_sec: original.visual_start_sec,
                    visual_evidence_time_sec: original.visual_evidence_time_sec,
                    start_sec: start,
                    samples,
                    sample_rate,
                    channels,
                    extended_pause: false,
                });
                continue 'rejected;
            }
        }
        remaining.push(rejected.clone());
    }
    *dropped = remaining;
    scheduled.sort_by(|left, right| left.start_sec.total_cmp(&right.start_sec));
    Ok(())
}

fn retry_dropped_descriptions_at_native_rate(
    descriptions: &[SynthesizedDescription],
    protected_intervals: &[BridgeInterval],
    duration_sec: f64,
    job: &AudioDescriptionJob,
    cancel: &Arc<AtomicBool>,
    scheduled: &mut Vec<ScheduledDescription>,
    dropped: &mut Vec<DroppedDescription>,
) -> Result<(), String> {
    // Allocate a synthesis folder only if a cue actually qualifies for recovery.
    let mut cache_dir = None;
    let result = recover_descriptions_with_native_rate(
        (job.tts_engine == TtsEngine::Gemini).then_some(cancel),
        descriptions,
        protected_intervals,
        duration_sec,
        job.tts_rate,
        scheduled,
        dropped,
        |cue, rate| {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            if cache_dir.is_none() {
                cache_dir = Some(temporary_job_dir()?);
            }
            let mut retry_job = job.clone();
            retry_job.tts_rate = rate;
            synthesize_description(
                &cue.text,
                cue.original_index,
                &retry_job,
                cache_dir
                    .as_deref()
                    .ok_or("Audio description: missing retry folder")?,
                cancel.clone(),
            )
        },
    );
    if let Some(path) = cache_dir {
        crate::log_if_err!(
            fs::remove_dir_all(path),
            "Audio description: retry folder cleanup failed"
        );
    }
    result
}

// Final fallback only: existing cues (including native-rate recoveries) are immutable.
#[allow(clippy::too_many_arguments)]
fn recover_deferred_descriptions<F>(
    gemini_tempo: Option<&Arc<AtomicBool>>,
    candidates: &[BridgeDescription],
    first_index: usize,
    protected_intervals: &[BridgeInterval],
    duration_sec: f64,
    base_rate: i32,
    scheduled: &mut Vec<ScheduledDescription>,
    mut synthesize: F,
) -> Result<Vec<DroppedDescription>, String>
where
    F: FnMut(&BridgeDescription, usize, i32) -> Result<(Arc<[f32]>, u32, u16), String>,
{
    let mut dropped = Vec::new();
    for (index, candidate) in candidates.iter().enumerate() {
        let original_index = first_index + index;
        let visual_start = candidate.visual_start_sec.unwrap_or(candidate.start_sec);
        // Reuse the normal scheduler, protecting every previously accepted cue.
        let mut occupied = protected_intervals.to_vec();
        occupied.extend(scheduled.iter().map(|cue| BridgeInterval {
            start_sec: cue.start_sec,
            end_sec: cue.start_sec
                + if cue.extended_pause {
                    MIN_EXTENDED_ANCHOR_SEC
                } else {
                    scheduled_duration_sec(cue)
                },
        }));
        let free =
            speech_free_intervals(&normalize_intervals(&occupied, duration_sec), duration_sec);
        if candidate.text.trim().is_empty()
            || !candidate.start_sec.is_finite()
            || !visual_start.is_finite()
            || choose_slot(&free, candidate.start_sec, visual_start, 0.001, 0.0).is_none()
        {
            continue;
        }
        let (samples, sample_rate, channels) =
            match synthesize(candidate, original_index, base_rate) {
                Ok(audio) => audio,
                Err(error) if error == "cancelled" => return Err(error),
                Err(error) => {
                    crate::log_debug(&format!(
                        "Audio description: deferred TTS failed cue={original_index} error={error}"
                    ));
                    continue;
                }
            };
        if !audio_description_samples_have_signal(&samples) {
            continue;
        }
        let cue = SynthesizedDescription {
            tts_rate_override: None,
            original_index,
            text: candidate.text.clone(),
            desired_start_sec: candidate.start_sec,
            visual_start_sec: visual_start,
            visual_evidence_time_sec: candidate.visual_evidence_time_sec,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
            samples,
            sample_rate,
            channels,
        };
        let (accepted, mut rejected) = schedule_synthesized_descriptions(
            std::slice::from_ref(&cue),
            &occupied,
            duration_sec,
            false,
        );
        scheduled.extend(accepted);
        recover_descriptions_with_native_rate(
            gemini_tempo,
            std::slice::from_ref(&cue),
            protected_intervals,
            duration_sec,
            base_rate,
            scheduled,
            &mut rejected,
            |_, rate| synthesize(candidate, original_index, rate),
        )?;
        crate::log_debug(&format!(
            "Audio description: deferred TTS cue={original_index} accepted={}",
            rejected.is_empty()
        ));
        dropped.extend(rejected);
    }
    scheduled.sort_by(|left, right| left.start_sec.total_cmp(&right.start_sec));
    Ok(dropped)
}

fn retry_deferred_descriptions_with_exact_tts(
    candidates: &[BridgeDescription],
    first_index: usize,
    protected_intervals: &[BridgeInterval],
    duration_sec: f64,
    job: &AudioDescriptionJob,
    cancel: &Arc<AtomicBool>,
    scheduled: &mut Vec<ScheduledDescription>,
) -> Result<Vec<DroppedDescription>, String> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let initial_count = scheduled.len();
    let mut cache_dir = None;
    let result = recover_deferred_descriptions(
        (job.tts_engine == TtsEngine::Gemini).then_some(cancel),
        candidates,
        first_index,
        protected_intervals,
        duration_sec,
        job.tts_rate,
        scheduled,
        |candidate, index, rate| {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            if cache_dir.is_none() {
                cache_dir = Some(temporary_job_dir()?);
            }
            let mut retry_job = job.clone();
            retry_job.tts_rate = rate;
            synthesize_description(
                &candidate.text,
                index,
                &retry_job,
                cache_dir
                    .as_deref()
                    .ok_or("Audio description: missing deferred TTS folder")?,
                cancel.clone(),
            )
        },
    );
    if let Some(path) = cache_dir {
        crate::log_if_err!(
            fs::remove_dir_all(path),
            "Audio description: deferred TTS folder cleanup failed"
        );
    }
    crate::log_debug(&format!(
        "Audio description: deferred TTS fallback candidates={} recovered={} original_kept={initial_count}",
        candidates.len(),
        scheduled.len().saturating_sub(initial_count),
    ));
    result
}

pub fn audio_description_project_path(output_path: &Path) -> PathBuf {
    let mut path = output_path.to_path_buf();
    path.set_extension("sonarpad-ad.json");
    path
}

pub fn audio_description_partial_checkpoint_path(output_path: &Path) -> PathBuf {
    let mut path = output_path.to_path_buf();
    path.set_extension("sonarpad-ad.partial.json");
    path
}

pub fn audio_description_checkpoint_has_generated_descriptions(output_path: &Path) -> bool {
    let checkpoint_path = audio_description_partial_checkpoint_path(output_path);
    load_audio_description_partial_checkpoint(&checkpoint_path)
        .is_ok_and(|checkpoint| !checkpoint.descriptions.is_empty())
}

fn load_audio_description_partial_checkpoint(
    path: &Path,
) -> Result<AudioDescriptionPartialCheckpoint, String> {
    let raw = fs::read(path).map_err(|error| {
        format!("Audio description: could not read partial checkpoint: {error}")
    })?;
    let checkpoint: AudioDescriptionPartialCheckpoint = serde_json::from_slice(&raw)
        .map_err(|error| format!("Audio description: invalid partial checkpoint: {error}"))?;
    if checkpoint.format != AUDIO_DESCRIPTION_PARTIAL_FORMAT
        || checkpoint.version != AUDIO_DESCRIPTION_PARTIAL_VERSION
    {
        return Err("Audio description: unsupported partial checkpoint format".to_string());
    }
    if checkpoint.total_chunks == 0 || checkpoint.completed_chunks > checkpoint.total_chunks {
        return Err("Audio description: invalid partial checkpoint progress".to_string());
    }
    let source_metadata = fs::metadata(&checkpoint.source_path).map_err(|error| {
        format!("Audio description: source video saved in the checkpoint is unavailable: {error}")
    })?;
    if source_metadata.len() != checkpoint.source_file_size {
        return Err(
            "Audio description: source video no longer matches the interrupted job".to_string(),
        );
    }
    Ok(checkpoint)
}

fn save_audio_description_partial_checkpoint(
    path: &Path,
    job: &AudioDescriptionJob,
    source_duration_sec: f64,
    checkpoint: &AudioDescriptionBridgeCheckpoint,
    chunk_layout: &AudioDescriptionChunkLayout,
) -> Result<(), String> {
    if checkpoint.total_chunks != chunk_layout.timeline.len()
        || checkpoint.completed_chunks > checkpoint.total_chunks
    {
        return Err(
            "Audio description: checkpoint chunk layout does not match worker progress".to_string(),
        );
    }
    let source_file_size = fs::metadata(&job.input_path)
        .map_err(|error| format!("Audio description: source file metadata failed: {error}"))?
        .len();
    let character_catalog =
        job.character_catalog
            .as_ref()
            .map(|catalog| AudioDescriptionPartialCatalog {
                name: catalog.name.clone(),
                path: catalog.path.clone(),
                characters: catalog.characters.clone(),
            });
    let value = AudioDescriptionPartialCheckpoint {
        format: AUDIO_DESCRIPTION_PARTIAL_FORMAT.to_string(),
        version: AUDIO_DESCRIPTION_PARTIAL_VERSION,
        source_path: job.input_path.clone(),
        output_mp3_path: job.output_path.clone(),
        audio_stream_index: job.audio_stream_index,
        source_file_size,
        source_duration_sec,
        language: job.tts_language,
        language_code: job.language_code.clone(),
        verbosity: job.verbosity.as_bridge_value().to_string(),
        allow_extended_pauses: job.allow_extended_pauses,
        allow_nonverbal_vocals: job.allow_nonverbal_vocals,
        allow_dialogue_overlap: job.allow_dialogue_overlap,
        recognize_characters: job.recognize_characters,
        recognize_screen_text: job.recognize_screen_text,
        user_prompt: job.user_prompt.clone(),
        save_project: job.save_project,
        create_video_output: job.create_video_output,
        tts_engine: job.tts_engine,
        tts_voice: job.tts_voice.clone(),
        tts_rate: job.tts_rate,
        tts_pitch: job.tts_pitch,
        tts_volume: job.tts_volume,
        source_volume: job.source_volume,
        dictionary: job.dictionary.clone(),
        gemini_model: if checkpoint.gemini_model.trim().is_empty() {
            job.gemini_model.clone()
        } else {
            checkpoint.gemini_model.trim().to_string()
        },
        audiobook_bitrate_kbps: job.audiobook_bitrate_kbps,
        output_bitrate_kbps: normalize_audio_description_bitrate(job.output_bitrate_kbps),
        character_catalog,
        completed_chunks: checkpoint.completed_chunks,
        total_chunks: checkpoint.total_chunks,
        chunk_layout: Some(chunk_layout.clone()),
        descriptions: checkpoint.descriptions.clone(),
        character_glossary: checkpoint.character_glossary.clone(),
        verified_nonverbal_ids: checkpoint.verified_nonverbal_ids.clone(),
    };
    let raw = serde_json::to_vec_pretty(&value)
        .map_err(|error| format!("Audio description: checkpoint serialization failed: {error}"))?;
    write_audio_description_checkpoint(path, &raw)
}

fn write_audio_description_checkpoint(path: &Path, raw: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let temporary = temporary_sibling_path(path, "partial");
    let write_result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(raw)?;
        file.sync_all()
    })();
    if let Err(error) = write_result {
        if temporary.exists() {
            crate::log_if_err!(
                fs::remove_file(&temporary),
                "Audio description checkpoint cleanup failed"
            );
        }
        return Err(format!(
            "Audio description: checkpoint write failed: {error}"
        ));
    }
    // Rename replaces the destination without first deleting the last valid
    // checkpoint. If replacement fails, the previous checkpoint stays intact.
    fs::rename(&temporary, path).map_err(|error| {
        crate::log_if_err!(
            fs::remove_file(&temporary),
            "Audio description checkpoint cleanup failed"
        );
        format!("Audio description: checkpoint commit failed: {error}")
    })
}

pub fn load_audio_description_resume_settings(
    checkpoint_path: &Path,
) -> Result<AudioDescriptionResumeSettings, String> {
    let checkpoint = load_audio_description_partial_checkpoint(checkpoint_path)?;
    Ok(AudioDescriptionResumeSettings {
        tts_pitch: checkpoint.tts_pitch,
        output_bitrate_kbps: checkpoint.output_bitrate_kbps,
        source_volume: checkpoint.source_volume,
        checkpoint_path: checkpoint_path.to_path_buf(),
        input_path: checkpoint.source_path,
        output_path: checkpoint.output_mp3_path,
        description_language: checkpoint.language,
        verbosity: AudioDescriptionVerbosity::from_bridge_value(&checkpoint.verbosity),
        allow_extended_pauses: checkpoint.allow_extended_pauses,
        allow_nonverbal_vocals: checkpoint.allow_nonverbal_vocals,
        allow_dialogue_overlap: checkpoint.allow_dialogue_overlap,
        recognize_characters: checkpoint.recognize_characters,
        recognize_screen_text: checkpoint.recognize_screen_text,
        user_prompt: checkpoint.user_prompt.clone(),
        save_project: checkpoint.save_project,
        create_video_output: checkpoint.create_video_output,
        tts_engine: checkpoint.tts_engine,
        tts_voice: checkpoint.tts_voice,
        gemini_model: checkpoint.gemini_model,
        completed_chunks: checkpoint.completed_chunks,
        total_chunks: checkpoint.total_chunks,
    })
}

pub fn audio_description_job_from_checkpoint(
    checkpoint_path: &Path,
    gemini_api_key: String,
    sonarpad_ai_service_url: String,
    sonarpad_ai_access_code: String,
    sonarpad_ai_device_id: String,
) -> Result<AudioDescriptionJob, String> {
    let checkpoint = load_audio_description_partial_checkpoint(checkpoint_path)?;
    let character_catalog =
        checkpoint
            .character_catalog
            .map(|catalog| AudioDescriptionCharacterCatalogContext {
                name: catalog.name,
                path: catalog.path,
                characters: catalog.characters,
            });
    Ok(AudioDescriptionJob {
        input_path: checkpoint.source_path,
        output_path: checkpoint.output_mp3_path,
        audio_stream_index: checkpoint.audio_stream_index,
        language_code: checkpoint.language_code,
        tts_language: checkpoint.language,
        verbosity: AudioDescriptionVerbosity::from_bridge_value(&checkpoint.verbosity),
        allow_extended_pauses: checkpoint.allow_extended_pauses,
        allow_nonverbal_vocals: checkpoint.allow_nonverbal_vocals,
        allow_dialogue_overlap: checkpoint.allow_dialogue_overlap,
        recognize_characters: checkpoint.recognize_characters,
        recognize_screen_text: checkpoint.recognize_screen_text,
        user_prompt: checkpoint.user_prompt.clone(),
        character_catalog,
        save_project: checkpoint.save_project,
        create_video_output: checkpoint.create_video_output,
        tts_engine: checkpoint.tts_engine,
        tts_voice: checkpoint.tts_voice,
        tts_rate: checkpoint.tts_rate,
        tts_pitch: checkpoint.tts_pitch,
        tts_volume: checkpoint.tts_volume,
        source_volume: checkpoint.source_volume,
        dictionary: checkpoint.dictionary,
        gemini_api_key,
        sonarpad_ai_service_url,
        sonarpad_ai_access_code,
        sonarpad_ai_device_id,
        gemini_model: checkpoint.gemini_model,
        audiobook_bitrate_kbps: checkpoint.audiobook_bitrate_kbps,
        output_bitrate_kbps: normalize_audio_description_bitrate(checkpoint.output_bitrate_kbps),
        resume_checkpoint_path: Some(checkpoint_path.to_path_buf()),
    })
}

fn scheduled_duration_sec(description: &ScheduledDescription) -> f64 {
    let frames = description.samples.len() / description.channels.max(1) as usize;
    frames as f64 / description.sample_rate.max(1) as f64
}

fn build_audio_description_project(
    job: &AudioDescriptionJob,
    source_duration_sec: f64,
    output_duration_sec: f64,
    protected_intervals: &[BridgeInterval],
    scheduled: &[ScheduledDescription],
    dropped: &[DroppedDescription],
) -> AudioDescriptionProject {
    let now = chrono::Utc::now().to_rfc3339();
    let mut output_offset_sec = 0.0_f64;
    let mut descriptions = Vec::with_capacity(scheduled.len());
    for description in scheduled {
        let tts_duration_sec = scheduled_duration_sec(description);
        let output_start_sec = description.start_sec + output_offset_sec;
        let output_end_sec = output_start_sec + tts_duration_sec;
        let (duck_start_sec, duck_end_sec, extended_pause_duration_sec) =
            if description.extended_pause {
                output_offset_sec += tts_duration_sec;
                (None, None, tts_duration_sec)
            } else {
                (
                    Some(
                        (output_start_sec
                            - (AUDIO_DESCRIPTION_FADE_MS + AUDIO_DESCRIPTION_PRE_DUCK_MS) as f64
                                / 1000.0)
                            .max(0.0),
                    ),
                    Some(output_end_sec + AUDIO_DESCRIPTION_RELEASE_MS as f64 / 1000.0),
                    0.0,
                )
            };
        descriptions.push(AudioDescriptionProjectDescription {
            tts_rate_override: description.tts_rate_override,
            id: description.original_index,
            text: description.text.clone(),
            original_text: description.text.clone(),
            rendered_text: description.text.clone(),
            modified: false,
            gemini_start_sec: description.desired_start_sec,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            source_start_sec: description.start_sec,
            output_start_sec,
            output_end_sec,
            tts_duration_sec,
            extended_pause: description.extended_pause,
            extended_pause_duration_sec,
            duck_start_sec,
            duck_end_sec,
        });
    }
    let excluded_descriptions = dropped
        .iter()
        .map(|description| AudioDescriptionProjectExcluded {
            id: description.original_index,
            text: description.text.clone(),
            gemini_start_sec: description.desired_start_sec,
            tts_duration_sec: description.tts_duration_sec,
            reason: "no_safe_slot_after_real_tts_duration".to_string(),
        })
        .collect();
    AudioDescriptionProject {
        format: "sonarpad-audio-description-project".to_string(),
        version: 1,
        created_at_utc: now.clone(),
        updated_at_utc: now,
        source_path: job.input_path.clone(),
        output_mp3_path: job.output_path.clone(),
        output_is_video: job.create_video_output,
        audio_stream_index: job.audio_stream_index,
        source_duration_sec,
        output_duration_sec,
        language: job.tts_language,
        language_code: job.language_code.clone(),
        verbosity: job.verbosity.as_bridge_value().to_string(),
        allow_extended_pauses: job.allow_extended_pauses,
        allow_nonverbal_vocals: job.allow_nonverbal_vocals,
        allow_dialogue_overlap: job.allow_dialogue_overlap,
        recognize_characters: job.recognize_characters,
        recognize_screen_text: job.recognize_screen_text,
        user_prompt: job.user_prompt.clone(),
        gemini_model: job.gemini_model.clone(),
        tts_engine: job.tts_engine,
        tts_voice: job.tts_voice.clone(),
        tts_rate: job.tts_rate,
        tts_pitch: job.tts_pitch,
        tts_volume: job.tts_volume,
        source_volume: job.source_volume,
        dictionary: job.dictionary.clone(),
        bitrate_kbps: normalize_audio_description_bitrate(job.output_bitrate_kbps),
        ducking_db: AUDIO_DESCRIPTION_DUCKING_DB,
        fade_ms: AUDIO_DESCRIPTION_FADE_MS,
        protected_intervals: protected_intervals
            .iter()
            .filter(|_| !job.allow_dialogue_overlap)
            .map(|interval| AudioDescriptionProjectInterval {
                start_sec: interval.start_sec,
                end_sec: interval.end_sec,
            })
            .collect(),
        descriptions,
        excluded_descriptions,
    }
}

fn export_audio_description_output(
    input_path: &Path,
    output_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    cues: &[AudioDescriptionMixCue],
    options: &AudioDescriptionExportOptions,
    create_video_output: bool,
    mut progress: Option<&mut dyn FnMut(u32)>,
) -> Result<(), String> {
    if !create_video_output {
        return export_audio_description_mp3(
            input_path,
            output_path,
            preferred_audio_stream_index,
            cues,
            options,
            progress,
        );
    }
    if cues.iter().any(|cue| cue.extended_pause) {
        return Err(
            "Audio description: fast video output cannot contain extended pauses because they would desynchronize the copied video stream"
                .to_string(),
        );
    }

    let mut temp_audio = temporary_sibling_path(output_path, "mixed_audio");
    temp_audio.set_extension("mp3");
    let audio_result = {
        let mut audio_progress = |pct: u32| {
            if let Some(callback) = progress.as_deref_mut() {
                callback(pct.saturating_mul(85) / 100);
            }
        };
        export_audio_description_mp3(
            input_path,
            &temp_audio,
            preferred_audio_stream_index,
            cues,
            options,
            Some(&mut audio_progress),
        )
    };
    if let Err(error) = audio_result {
        crate::log_if_err!(
            fs::remove_file(&temp_audio),
            "Audio description cleanup operation failed"
        );
        return Err(error);
    }

    let mux_result = {
        let mut mux_progress = |pct: u32| {
            if let Some(callback) = progress.as_deref_mut() {
                callback(85 + pct.saturating_mul(15) / 100);
            }
        };
        remux_media_file_to_mp4_with_external_audio_stream(
            input_path,
            &temp_audio,
            output_path,
            Some(options.cancel.clone()),
            Some(&mut mux_progress),
        )
    };
    crate::log_if_err!(
        fs::remove_file(&temp_audio),
        "Audio description cleanup operation failed"
    );
    mux_result
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AudioDescriptionVideoExportResult {
    output_path: PathBuf,
    used_mkv_fallback: bool,
}

fn audio_description_mkv_fallback_path(path: &Path) -> PathBuf {
    let mut fallback = path.to_path_buf();
    fallback.set_extension("mkv");
    if !fallback.exists() {
        return fallback;
    }

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("audio_description");
    for index in 1..=9_999 {
        let candidate = parent.join(format!("{stem}_fallback_{index}.mkv"));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!("{stem}_fallback_{}.mkv", std::process::id()))
}

fn audio_description_mp4_mux_error_allows_mkv_fallback(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    if lower.contains("saving canceled")
        || lower.contains("cancelled")
        || lower.contains("canceled")
        || lower.contains("no space left")
        || lower.contains("permission denied")
        || lower.contains("access is denied")
    {
        return false;
    }
    lower.contains("failed to write header") || lower.contains("av_interleaved_write_frame")
}

fn export_audio_description_output_with_video_fallback(
    input_path: &Path,
    output_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    cues: &[AudioDescriptionMixCue],
    options: &AudioDescriptionExportOptions,
    create_video_output: bool,
    mut progress: Option<&mut dyn FnMut(u32)>,
) -> Result<AudioDescriptionVideoExportResult, String> {
    let mut forward_progress = |pct: u32| {
        if let Some(callback) = progress.as_mut() {
            callback(pct);
        }
    };

    let primary_result = export_audio_description_output(
        input_path,
        output_path,
        preferred_audio_stream_index,
        cues,
        options,
        create_video_output,
        Some(&mut forward_progress),
    );
    match primary_result {
        Ok(()) => Ok(AudioDescriptionVideoExportResult {
            output_path: output_path.to_path_buf(),
            used_mkv_fallback: false,
        }),
        Err(primary_error) => {
            let wants_mp4 = create_video_output
                && output_path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("mp4"));
            if !wants_mp4
                || !audio_description_mp4_mux_error_allows_mkv_fallback(&primary_error)
                || options.cancel.load(Ordering::Relaxed)
            {
                return Err(primary_error);
            }

            if output_path.exists() {
                crate::log_if_err!(
                    fs::remove_file(output_path),
                    "Audio description: cleanup partial MP4 before MKV fallback failed"
                );
            }
            let fallback_path = audio_description_mkv_fallback_path(output_path);
            crate::log_debug(&format!(
                "Audio description: MP4 mux failed with a container/packet compatibility error; retrying the same export as MKV without re-encoding the video. error={primary_error} fallback={}",
                fallback_path.display()
            ));
            match export_audio_description_output(
                input_path,
                &fallback_path,
                preferred_audio_stream_index,
                cues,
                options,
                create_video_output,
                Some(&mut forward_progress),
            ) {
                Ok(()) => Ok(AudioDescriptionVideoExportResult {
                    output_path: fallback_path,
                    used_mkv_fallback: true,
                }),
                Err(fallback_error) => {
                    if fallback_path.exists() {
                        crate::log_if_err!(
                            fs::remove_file(&fallback_path),
                            "Audio description: cleanup failed MKV fallback output failed"
                        );
                    }
                    Err(format!(
                        "Audio description: MP4 video export failed: {primary_error}; MKV fallback also failed: {fallback_error}"
                    ))
                }
            }
        }
    }
}

fn temporary_sibling_path(path: &Path, label: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("audio_description");
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    let file_name = if extension.is_empty() {
        format!(".{stem}.{label}.{}.{}", std::process::id(), stamp)
    } else {
        format!(
            ".{stem}.{label}.{}.{}.{}",
            std::process::id(),
            stamp,
            extension
        )
    };
    parent.join(file_name)
}

fn commit_audio_description_pair(
    temporary_mp3: &Path,
    final_mp3: &Path,
    temporary_project: &Path,
    final_project: &Path,
) -> Result<(), String> {
    let mp3_backup = temporary_sibling_path(final_mp3, "backup");
    let project_backup = temporary_sibling_path(final_project, "backup");
    let had_mp3 = final_mp3.exists();
    let had_project = final_project.exists();

    if had_mp3 {
        fs::rename(final_mp3, &mp3_backup)
            .map_err(|error| format!("Audio description: backup old MP3 failed: {error}"))?;
    }
    if had_project && let Err(error) = fs::rename(final_project, &project_backup) {
        if had_mp3 {
            crate::log_if_err!(
                fs::rename(&mp3_backup, final_mp3),
                "Audio description cleanup operation failed"
            );
        }
        return Err(format!(
            "Audio description: backup old project failed: {error}"
        ));
    }

    if let Err(error) = fs::rename(temporary_mp3, final_mp3) {
        if had_project {
            crate::log_if_err!(
                fs::rename(&project_backup, final_project),
                "Audio description cleanup operation failed"
            );
        }
        if had_mp3 {
            crate::log_if_err!(
                fs::rename(&mp3_backup, final_mp3),
                "Audio description cleanup operation failed"
            );
        }
        return Err(format!("Audio description: finalize MP3 failed: {error}"));
    }
    if let Err(error) = fs::rename(temporary_project, final_project) {
        crate::log_if_err!(
            fs::remove_file(final_mp3),
            "Audio description cleanup operation failed"
        );
        if had_mp3 {
            crate::log_if_err!(
                fs::rename(&mp3_backup, final_mp3),
                "Audio description cleanup operation failed"
            );
        }
        if had_project {
            crate::log_if_err!(
                fs::rename(&project_backup, final_project),
                "Audio description cleanup operation failed"
            );
        }
        return Err(format!(
            "Audio description: finalize project failed: {error}"
        ));
    }

    if had_mp3 {
        crate::log_if_err!(
            fs::remove_file(mp3_backup),
            "Audio description cleanup operation failed"
        );
    }
    if had_project {
        crate::log_if_err!(
            fs::remove_file(project_backup),
            "Audio description cleanup operation failed"
        );
    }
    Ok(())
}

pub fn load_audio_description_project(path: &Path) -> Result<AudioDescriptionProject, String> {
    let raw = fs::read(path)
        .map_err(|error| format!("Audio description: read project failed: {error}"))?;
    let mut project: AudioDescriptionProject = serde_json::from_slice(&raw)
        .map_err(|error| format!("Audio description: invalid project JSON: {error}"))?;
    if project.format != "sonarpad-audio-description-project" || project.version != 1 {
        return Err("Audio description: unsupported project format or version".to_string());
    }
    if project.descriptions.is_empty() {
        return Err("Audio description: project contains no inserted descriptions".to_string());
    }
    project.source_volume = normalize_source_volume(project.source_volume);
    for description in &mut project.descriptions {
        if description.rendered_text.is_empty() {
            description.rendered_text = description.text.clone();
        }
    }
    Ok(project)
}

pub fn save_audio_description_project(
    path: &Path,
    project: &AudioDescriptionProject,
) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Audio description: create project folder failed: {error}"))?;
    }
    let temp_path = path.with_extension("sonarpad-ad.json.tmp");
    let bytes = serde_json::to_vec_pretty(project)
        .map_err(|error| format!("Audio description: serialize project failed: {error}"))?;
    fs::write(&temp_path, bytes)
        .map_err(|error| format!("Audio description: write temporary project failed: {error}"))?;
    if path.exists() {
        fs::remove_file(path)
            .map_err(|error| format!("Audio description: replace old project failed: {error}"))?;
    }
    fs::rename(&temp_path, path)
        .map_err(|error| format!("Audio description: finalize project failed: {error}"))?;
    Ok(())
}

pub(crate) fn audio_description_job_from_project(
    project: &AudioDescriptionProject,
) -> AudioDescriptionJob {
    AudioDescriptionJob {
        input_path: project.source_path.clone(),
        output_path: project.output_mp3_path.clone(),
        audio_stream_index: project.audio_stream_index,
        language_code: project.language_code.clone(),
        tts_language: project.language,
        verbosity: verbosity_from_project(&project.verbosity),
        allow_extended_pauses: project.allow_extended_pauses,
        allow_nonverbal_vocals: project.allow_nonverbal_vocals,
        allow_dialogue_overlap: project.allow_dialogue_overlap,
        recognize_characters: project.recognize_characters,
        recognize_screen_text: project.recognize_screen_text,
        user_prompt: project.user_prompt.clone(),
        character_catalog: None,
        save_project: true,
        create_video_output: project.output_is_video,
        tts_engine: project.tts_engine,
        tts_voice: project.tts_voice.clone(),
        tts_rate: project.tts_rate,
        tts_pitch: project.tts_pitch,
        tts_volume: project.tts_volume,
        source_volume: project.source_volume,
        dictionary: project.dictionary.clone(),
        gemini_api_key: String::new(),
        sonarpad_ai_service_url: String::new(),
        sonarpad_ai_access_code: String::new(),
        sonarpad_ai_device_id: String::new(),
        gemini_model: project.gemini_model.clone(),
        audiobook_bitrate_kbps: project.bitrate_kbps,
        output_bitrate_kbps: normalize_audio_description_bitrate(project.bitrate_kbps),
        resume_checkpoint_path: None,
    }
}

pub fn audio_description_project_edit_available_duration(
    project: &AudioDescriptionProject,
    index: usize,
) -> Result<Option<f64>, String> {
    let description = project.descriptions.get(index).ok_or_else(|| {
        "Audio description: selected project description does not exist".to_string()
    })?;
    if description.extended_pause {
        return Ok(None);
    }

    let protected: Vec<BridgeInterval> = project
        .protected_intervals
        .iter()
        .filter(|_| !project.allow_dialogue_overlap)
        .map(|interval| BridgeInterval {
            start_sec: interval.start_sec,
            end_sec: interval.end_sec,
        })
        .collect();
    let normalized = normalize_intervals(&protected, project.source_duration_sec);
    let free = speech_free_intervals(&normalized, project.source_duration_sec);
    let start = description.source_start_sec.max(0.0);
    let Some((_, gap_end)) = free
        .iter()
        .find(|(gap_start, gap_end)| start + 0.001 >= *gap_start && start <= *gap_end + 0.001)
    else {
        return Ok(Some(0.0));
    };
    let next_description_start = project
        .descriptions
        .iter()
        .enumerate()
        .filter(|(candidate_index, candidate)| {
            *candidate_index != index && candidate.source_start_sec > start + 0.001
        })
        .map(|(_, candidate)| candidate.source_start_sec)
        .min_by(f64::total_cmp);
    let available_end = next_description_start
        .map(|next_start| gap_end.min(next_start))
        .unwrap_or(*gap_end);
    Ok(Some((available_end - start).max(0.0)))
}

fn validate_audio_description_project_edit_duration(
    available_duration_sec: Option<f64>,
    synthesized_duration_sec: f64,
) -> Result<(), AudioDescriptionProjectEditError> {
    if let Some(available_sec) = available_duration_sec
        && synthesized_duration_sec > available_sec + 0.010
    {
        return Err(AudioDescriptionProjectEditError::TooLong {
            available_sec,
            synthesized_sec: synthesized_duration_sec,
        });
    }
    Ok(())
}

pub(crate) fn audio_description_preview_job(
    input_path: PathBuf,
    language: Language,
    settings: &crate::settings::AppSettings,
) -> AudioDescriptionJob {
    AudioDescriptionJob {
        input_path,
        output_path: PathBuf::new(),
        audio_stream_index: None,
        language_code: language_code(language).to_string(),
        tts_language: language,
        verbosity: AudioDescriptionVerbosity::Standard,
        allow_extended_pauses: false,
        allow_nonverbal_vocals: false,
        allow_dialogue_overlap: false,
        recognize_characters: false,
        recognize_screen_text: false,
        user_prompt: String::new(),
        character_catalog: None,
        save_project: false,
        create_video_output: false,
        tts_engine: settings.audio_description_tts_engine,
        tts_voice: settings.audio_description_tts_voice.clone(),
        tts_rate: settings
            .audio_description_tts_rate
            .unwrap_or(settings.tts_rate),
        tts_pitch: settings
            .audio_description_tts_pitch
            .unwrap_or(settings.tts_pitch),
        tts_volume: settings
            .audio_description_tts_volume
            .unwrap_or(settings.tts_volume),
        source_volume: normalize_source_volume(settings.audio_description_source_volume),
        dictionary: settings.dictionary.clone(),
        gemini_api_key: String::new(),
        sonarpad_ai_service_url: String::new(),
        sonarpad_ai_access_code: String::new(),
        sonarpad_ai_device_id: String::new(),
        gemini_model: String::new(),
        audiobook_bitrate_kbps: settings.audiobook_m4b_bitrate,
        output_bitrate_kbps: normalize_audio_description_bitrate(
            settings.audio_description_bitrate_kbps,
        ),
        resume_checkpoint_path: None,
    }
}

pub(crate) struct AudioDescriptionMixPreviewCache {
    key: String,
    directory: Arc<AudioDescriptionProjectPreviewCacheDir>,
    source: PathBuf,
    cue: AudioDescriptionMixCue,
    duration_sec: f64,
}

/// Uses the export synthesizer and export mixer, including voice gain and ducking.
/// Cache the unattenuated source and synthesized voice across film-volume changes.
pub(crate) fn render_audio_description_mix_preview(
    job: &AudioDescriptionJob,
    text: &str,
    ducking: Option<(f32, u32)>,
    cache: &mut Option<AudioDescriptionMixPreviewCache>,
    cancel: Arc<AtomicBool>,
) -> Result<AudioDescriptionProjectPreviewAudio, String> {
    let metadata = fs::metadata(&job.input_path).map_err(|error| error.to_string())?;
    let key = format!(
        "{:?}|{}|{:?}|{:?}|{}|{:?}|{}|{}|{}|{}|{}|{}",
        job.input_path,
        metadata.len(),
        metadata.modified(),
        job.audio_stream_index,
        text,
        job.tts_engine,
        job.tts_voice,
        job.tts_rate,
        job.tts_pitch,
        job.tts_volume,
        job.language_code,
        serde_json::to_string(&job.dictionary).map_err(|error| error.to_string())?
    );
    if cache.as_ref().is_none_or(|cached| cached.key != key) {
        let directory = Arc::new(AudioDescriptionProjectPreviewCacheDir {
            path: temporary_job_dir()?,
        });
        let (samples, sample_rate, channels) =
            synthesize_description(text, 0, job, &directory.path, cancel.clone())?;
        let narration_duration =
            samples.len() as f64 / channels.max(1) as f64 / sample_rate.max(1) as f64;
        let duration_sec = (narration_duration + 4.0).max(10.0);
        let streams = crate::ffmpeg_source::list_audio_streams(&job.input_path)?;
        let mut source = if streams.is_empty() {
            None
        } else {
            let initial = crate::ffmpeg_source::FfmpegSource::try_new(
                &job.input_path,
                0,
                None,
                job.audio_stream_index,
            )?;
            let duration = initial
                .total_duration()
                .map(|value| value.as_secs_f64())
                .unwrap_or(0.0);
            let start = (duration / 3.0).min((duration - duration_sec).max(0.0));
            Some(crate::ffmpeg_source::FfmpegSource::try_new_at(
                &job.input_path,
                start,
                None,
                job.audio_stream_index,
            )?)
        };
        let source_rate = source
            .as_ref()
            .map(|value| value.sample_rate())
            .unwrap_or(48000)
            .max(1);
        let source_channels = source
            .as_ref()
            .map(|value| value.channels())
            .unwrap_or(2)
            .max(1);
        let source_path = directory.path.join("source.wav");
        let mut writer = hound::WavWriter::create(
            &source_path,
            hound::WavSpec {
                channels: source_channels,
                sample_rate: source_rate,
                bits_per_sample: 32,
                sample_format: hound::SampleFormat::Float,
            },
        )
        .map_err(|error| error.to_string())?;
        let frame_count = (duration_sec * source_rate as f64).ceil() as usize;
        for frame in 0..frame_count {
            if frame.is_multiple_of(4096) && cancel.load(Ordering::Relaxed) {
                return Err("cancelled".to_string());
            }
            for _channel in 0..source_channels {
                let sample = source.as_mut().and_then(Iterator::next).unwrap_or(0.0);
                writer
                    .write_sample(sample)
                    .map_err(|error| error.to_string())?;
            }
        }
        writer.finalize().map_err(|error| error.to_string())?;
        *cache = Some(AudioDescriptionMixPreviewCache {
            key,
            directory,
            source: source_path,
            duration_sec,
            cue: AudioDescriptionMixCue {
                start_sec: 2.0,
                samples,
                sample_rate,
                channels,
                extended_pause: false,
            },
        });
    }
    let cached = cache
        .as_ref()
        .ok_or("Audio description: preview cache unavailable")?;
    let output = cached.directory.path.join("mix_preview.mp3");
    let (ducking_db, fade_ms) =
        ducking.unwrap_or((AUDIO_DESCRIPTION_DUCKING_DB, AUDIO_DESCRIPTION_FADE_MS));
    export_audio_description_mp3(
        &cached.source,
        &output,
        None,
        std::slice::from_ref(&cached.cue),
        &AudioDescriptionExportOptions {
            source_volume: normalize_source_volume(job.source_volume),
            ducking_db,
            fade_ms,
            bitrate_kbps: normalize_audio_description_bitrate(job.output_bitrate_kbps),
            cancel,
        },
        None,
    )?;
    Ok(AudioDescriptionProjectPreviewAudio {
        path: output,
        _cache_dir: cached.directory.clone(),
        duration_sec: cached.duration_sec,
    })
}

fn write_audio_description_preview_wav(
    output: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: channels.max(1),
        sample_rate: sample_rate.max(1),
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(output, spec)
        .map_err(|error| format!("Audio description: create preview WAV failed: {error}"))?;
    for sample in samples {
        writer
            .write_sample(sample.clamp(-1.0, 1.0))
            .map_err(|error| format!("Audio description: write preview WAV failed: {error}"))?;
    }
    writer
        .finalize()
        .map_err(|error| format!("Audio description: finalize preview WAV failed: {error}"))
}

pub fn synthesize_audio_description_project_preview(
    project: &AudioDescriptionProject,
    index: usize,
    text: &str,
    cancel: Arc<AtomicBool>,
) -> Result<AudioDescriptionProjectPreviewAudio, String> {
    let normalized_text = text.trim();
    if normalized_text.is_empty() {
        return Err("Audio description: description text cannot be empty".to_string());
    }
    let current = project.descriptions.get(index).ok_or_else(|| {
        "Audio description: selected project description does not exist".to_string()
    })?;
    if project.tts_voice.trim().is_empty() {
        return Err("Audio description: project has no synthesis voice".to_string());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }

    let mut job = audio_description_job_from_project(project);
    if let Some(rate) = current
        .tts_rate_override
        .filter(|_| job.tts_engine != TtsEngine::Gemini)
    {
        job.tts_rate = rate;
    }
    let cache_dir = temporary_job_dir()?;
    let synthesis_result = synthesize_description(
        normalized_text,
        current.id,
        &job,
        &cache_dir,
        cancel.clone(),
    );
    let synthesis_result = synthesis_result.and_then(|(samples, sample_rate, channels)| {
        if job.tts_engine == TtsEngine::Gemini
            && let Some(rate) = current.tts_rate_override
        {
            return crate::bass_output::accelerate_description_pcm(
                &samples,
                sample_rate,
                channels,
                ((f64::from(rate) + 100.0) / (f64::from(job.tts_rate) + 100.0)).clamp(1.0, 1.2),
                &cancel,
            )
            .map(|samples| (samples, sample_rate, channels));
        }
        Ok((samples, sample_rate, channels))
    });
    let (samples, sample_rate, channels) = match synthesis_result {
        Ok(values) => values,
        Err(error) => {
            crate::log_if_err!(
                fs::remove_dir_all(&cache_dir),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
    };
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_dir_all(&cache_dir),
            "Audio description cleanup operation failed"
        );
        return Err("cancelled".to_string());
    }
    let frames = samples.len() / channels.max(1) as usize;
    let duration_sec = frames as f64 / sample_rate.max(1) as f64;
    let path = cache_dir.join("modified_description_preview.wav");
    if let Err(error) =
        write_audio_description_preview_wav(&path, samples.as_ref(), sample_rate, channels)
    {
        crate::log_if_err!(
            fs::remove_dir_all(&cache_dir),
            "Audio description cleanup operation failed"
        );
        return Err(error);
    }
    Ok(AudioDescriptionProjectPreviewAudio {
        path,
        _cache_dir: Arc::new(AudioDescriptionProjectPreviewCacheDir { path: cache_dir }),
        duration_sec,
    })
}

fn prepare_audio_description_project_batch_edits(
    project: &AudioDescriptionProject,
    edits: &[(usize, String)],
    cancel: Arc<AtomicBool>,
    mut progress: Option<&mut dyn FnMut(u32)>,
) -> Result<AudioDescriptionProjectEditOutcome, AudioDescriptionProjectBatchEditError> {
    if edits.is_empty() {
        if let Some(callback) = progress.as_deref_mut() {
            callback(100);
        }
        return Ok(AudioDescriptionProjectEditOutcome {
            project: project.clone(),
            applied_count: 0,
        });
    }
    if project.tts_voice.trim().is_empty() {
        return Err(AudioDescriptionProjectBatchEditError {
            index: edits.first().map(|(index, _)| *index),
            error: AudioDescriptionProjectEditError::Other(
                "Audio description: project has no synthesis voice".to_string(),
            ),
        });
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }

    let mut normalized_edits = Vec::new();
    for (index, text) in edits {
        let normalized_text = text.trim();
        if normalized_text.is_empty() {
            return Err(AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: description text cannot be empty".to_string(),
                ),
            });
        }
        let current = project.descriptions.get(*index).ok_or_else(|| {
            AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: selected project description does not exist".to_string(),
                ),
            }
        })?;
        if current.text != normalized_text {
            normalized_edits.push((*index, normalized_text.to_string()));
        }
    }

    if normalized_edits.is_empty() {
        if let Some(callback) = progress.as_deref_mut() {
            callback(100);
        }
        return Ok(AudioDescriptionProjectEditOutcome {
            project: project.clone(),
            applied_count: 0,
        });
    }

    let job = audio_description_job_from_project(project);
    let cache_dir = temporary_job_dir().map_err(|error| AudioDescriptionProjectBatchEditError {
        index: None,
        error: AudioDescriptionProjectEditError::Other(error),
    })?;

    let validation_result = (|| {
        let total = normalized_edits.len().max(1);
        for (position, (index, text)) in normalized_edits.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(AudioDescriptionProjectBatchEditError {
                    index: Some(*index),
                    error: AudioDescriptionProjectEditError::Cancelled,
                });
            }
            let current = project.descriptions.get(*index).ok_or_else(|| {
                AudioDescriptionProjectBatchEditError {
                    index: Some(*index),
                    error: AudioDescriptionProjectEditError::Other(
                        "Audio description: selected project description does not exist"
                            .to_string(),
                    ),
                }
            })?;
            let available_duration_sec = audio_description_project_edit_available_duration(
                project, *index,
            )
            .map_err(|error| AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(error),
            })?;
            let synthesis_result =
                synthesize_description(text, current.id, &job, &cache_dir, cancel.clone());
            let (samples, sample_rate, channels) =
                synthesis_result.map_err(|error| AudioDescriptionProjectBatchEditError {
                    index: Some(*index),
                    error: if error == "cancelled" || cancel.load(Ordering::Relaxed) {
                        AudioDescriptionProjectEditError::Cancelled
                    } else {
                        AudioDescriptionProjectEditError::Other(error)
                    },
                })?;
            if cancel.load(Ordering::Relaxed) {
                return Err(AudioDescriptionProjectBatchEditError {
                    index: Some(*index),
                    error: AudioDescriptionProjectEditError::Cancelled,
                });
            }
            let frames = samples.len() / channels.max(1) as usize;
            let synthesized_duration_sec = frames as f64 / sample_rate.max(1) as f64;
            validate_audio_description_project_edit_duration(
                available_duration_sec,
                synthesized_duration_sec,
            )
            .map_err(|error| AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error,
            })?;
            if let Some(callback) = progress.as_deref_mut() {
                callback(((position + 1) as u32).saturating_mul(100) / total as u32);
            }
        }
        Ok(())
    })();

    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    validation_result?;

    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }

    let mut updated = project.clone();
    for (index, text) in &normalized_edits {
        let description = updated.descriptions.get_mut(*index).ok_or_else(|| {
            AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: selected project description does not exist".to_string(),
                ),
            }
        })?;
        description.text = text.clone();
        description.modified = description.text != description.original_text;
    }
    updated.updated_at_utc = chrono::Utc::now().to_rfc3339();

    Ok(AudioDescriptionProjectEditOutcome {
        project: updated,
        applied_count: normalized_edits.len(),
    })
}

pub fn apply_audio_description_project_batch_edits(
    project_path: &Path,
    project: &AudioDescriptionProject,
    edits: &[(usize, String)],
    cancel: Arc<AtomicBool>,
) -> Result<AudioDescriptionProjectEditOutcome, AudioDescriptionProjectBatchEditError> {
    let outcome =
        prepare_audio_description_project_batch_edits(project, edits, cancel.clone(), None)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }
    save_audio_description_project(project_path, &outcome.project).map_err(|error| {
        AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(error),
        }
    })?;
    Ok(outcome)
}

pub fn apply_reanalyzed_audio_description_project_segment_and_reexport(
    project_path: &Path,
    project: &AudioDescriptionProject,
    edits: &[(usize, String)],
    cancel: Arc<AtomicBool>,
    mut callbacks: AudioDescriptionCallbacks,
) -> Result<AudioDescriptionOutcome, AudioDescriptionProjectBatchEditError> {
    if project.descriptions.is_empty() {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(
                "Audio description: the reanalyzed project contains no descriptions".to_string(),
            ),
        });
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }

    // A reanalyzed segment is a fixed-timeline text replacement. Manual edits made
    // after reanalysis may change the text, but must never change any saved timing.
    let mut prepared_project = project.clone();
    for (index, text) in edits {
        let normalized_text = text.trim();
        if normalized_text.is_empty() {
            return Err(AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: description text cannot be empty".to_string(),
                ),
            });
        }
        let description = prepared_project
            .descriptions
            .get_mut(*index)
            .ok_or_else(|| AudioDescriptionProjectBatchEditError {
                index: Some(*index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: selected project description does not exist".to_string(),
                ),
            })?;
        description.text = normalized_text.to_string();
        description.rendered_text = normalized_text.to_string();
        description.modified = description.text != description.original_text;
    }
    prepared_project.updated_at_utc = chrono::Utc::now().to_rfc3339();

    if !prepared_project.source_path.is_file() {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(format!(
                "Audio description: source file not found: {}",
                prepared_project.source_path.display()
            )),
        });
    }
    if prepared_project.tts_voice.trim().is_empty() {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(
                "Audio description: project has no synthesis voice".to_string(),
            ),
        });
    }

    let job = audio_description_job_from_project(&prepared_project);
    notify_status(
        &mut callbacks,
        "tts_edit",
        "Synthesizing the reanalyzed project at the saved fixed timings...",
    );
    notify_progress(&mut callbacks, 0);

    let cache_dir = temporary_job_dir().map_err(|error| AudioDescriptionProjectBatchEditError {
        index: None,
        error: AudioDescriptionProjectEditError::Other(error),
    })?;
    let tasks = prepared_project
        .descriptions
        .iter()
        .enumerate()
        .map(|(index, description)| AudioDescriptionSynthesisTask {
            tts_rate_override: description.tts_rate_override,
            synthesis_index: index,
            original_index: description.id,
            text: description.text.clone(),
            desired_start_sec: description.source_start_sec,
            visual_start_sec: description.gemini_start_sec,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
        })
        .collect::<Vec<_>>();
    let synthesis_result = synthesize_description_tasks_parallel(
        &tasks,
        &job,
        &cache_dir,
        cancel.clone(),
        |completed, total| {
            notify_progress(
                &mut callbacks,
                (completed as u32).saturating_mul(60) / total.max(1) as u32,
            );
        },
    );
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    let synthesized = synthesis_result.map_err(|error| AudioDescriptionProjectBatchEditError {
        index: None,
        error: if error == "cancelled" || cancel.load(Ordering::Relaxed) {
            AudioDescriptionProjectEditError::Cancelled
        } else {
            AudioDescriptionProjectEditError::Other(error)
        },
    })?;
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }

    // Do NOT run schedule_synthesized_descriptions here. The saved source_start_sec
    // values are authoritative. Validate each real TTS duration against the exact
    // saved speech-free window, then build cues at those exact starts.
    notify_status(
        &mut callbacks,
        "schedule_edit",
        "Checking every reanalyzed sentence against its original saved silence...",
    );
    let mut scheduled = Vec::with_capacity(prepared_project.descriptions.len());
    for (index, description) in prepared_project.descriptions.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(AudioDescriptionProjectBatchEditError {
                index: Some(index),
                error: AudioDescriptionProjectEditError::Cancelled,
            });
        }
        let Some(rendered) = synthesized
            .iter()
            .find(|candidate| candidate.original_index == description.id)
        else {
            if audio_description_tts_chunks(&description.text, &job).is_empty() {
                crate::log_debug(&format!(
                    "Audio description segment apply: skipping fixed-slot cue {} because it is empty after dictionary/normalization",
                    description.id
                ));
                continue;
            }
            return Err(AudioDescriptionProjectBatchEditError {
                index: Some(index),
                error: AudioDescriptionProjectEditError::Other(
                    "Audio description: synthesized fixed-slot description is missing".to_string(),
                ),
            });
        };
        let frames = rendered.samples.len() / rendered.channels.max(1) as usize;
        let synthesized_duration_sec = frames as f64 / rendered.sample_rate.max(1) as f64;
        let available_duration_sec =
            audio_description_project_edit_available_duration(&prepared_project, index).map_err(
                |error| AudioDescriptionProjectBatchEditError {
                    index: Some(index),
                    error: AudioDescriptionProjectEditError::Other(error),
                },
            )?;
        validate_audio_description_project_edit_duration(
            available_duration_sec,
            synthesized_duration_sec,
        )
        .map_err(|error| AudioDescriptionProjectBatchEditError {
            index: Some(index),
            error,
        })?;
        scheduled.push(ScheduledDescription {
            tts_rate_override: rendered.tts_rate_override,
            original_index: description.id,
            text: description.text.clone(),
            desired_start_sec: description.gemini_start_sec,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            start_sec: description.source_start_sec,
            samples: rendered.samples.clone(),
            sample_rate: rendered.sample_rate,
            channels: rendered.channels,
            extended_pause: description.extended_pause,
        });
    }
    crate::log_debug(&format!(
        "Audio description segment apply: fixed timeline validated for {} description(s); no scheduler repositioning will be performed",
        scheduled.len()
    ));
    notify_progress(&mut callbacks, 65);

    let mix_cues: Vec<AudioDescriptionMixCue> = scheduled
        .iter()
        .map(|description| AudioDescriptionMixCue {
            start_sec: description.start_sec,
            samples: description.samples.clone(),
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: description.extended_pause,
        })
        .collect();
    let export_target =
        temporary_sibling_path(&prepared_project.output_mp3_path, "reanalyzed_fixed");
    let export_options = AudioDescriptionExportOptions {
        ducking_db: prepared_project.ducking_db,
        fade_ms: prepared_project.fade_ms,
        bitrate_kbps: prepared_project.bitrate_kbps,
        cancel: cancel.clone(),
        source_volume: prepared_project.source_volume,
    };
    notify_status(
        &mut callbacks,
        "export_edit",
        if prepared_project.output_is_video {
            "Creating the reanalyzed video at the original saved timings..."
        } else {
            "Exporting the reanalyzed MP3 at the original saved timings..."
        },
    );
    let mut export_progress = |pct: u32| {
        notify_progress(&mut callbacks, 65 + pct.saturating_mul(35) / 100);
    };
    if let Err(error) = export_audio_description_output(
        &prepared_project.source_path,
        &export_target,
        prepared_project.audio_stream_index,
        &mix_cues,
        &export_options,
        prepared_project.output_is_video,
        Some(&mut export_progress),
    ) {
        if export_target.exists() {
            crate::log_if_err!(
                fs::remove_file(&export_target),
                "Audio description cleanup operation failed"
            );
        }
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: if error == "cancelled" || cancel.load(Ordering::Relaxed) {
                AudioDescriptionProjectEditError::Cancelled
            } else {
                AudioDescriptionProjectEditError::Other(error)
            },
        });
    }
    let output_metadata =
        fs::metadata(&export_target).map_err(|error| AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(format!(
                "Audio description: reanalyzed output validation failed: {error}"
            )),
        })?;
    if output_metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(
                "Audio description: reanalyzed output is empty".to_string(),
            ),
        });
    }
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }

    let calculated_output_duration = prepared_project.source_duration_sec
        + scheduled
            .iter()
            .filter(|description| description.extended_pause)
            .map(scheduled_duration_sec)
            .sum::<f64>();
    let output_duration_sec = crate::ffmpeg_export::media_duration_seconds(&export_target)
        .unwrap_or(calculated_output_duration);
    let protected_intervals: Vec<BridgeInterval> = prepared_project
        .protected_intervals
        .iter()
        .filter(|_| !prepared_project.allow_dialogue_overlap)
        .map(|interval| BridgeInterval {
            start_sec: interval.start_sec,
            end_sec: interval.end_sec,
        })
        .collect();
    let mut updated = build_audio_description_project(
        &job,
        prepared_project.source_duration_sec,
        output_duration_sec,
        &protected_intervals,
        &scheduled,
        &[],
    );
    updated.created_at_utc = prepared_project.created_at_utc.clone();
    updated.updated_at_utc = chrono::Utc::now().to_rfc3339();
    updated.bitrate_kbps = prepared_project.bitrate_kbps;
    updated.ducking_db = prepared_project.ducking_db;
    updated.fade_ms = prepared_project.fade_ms;
    updated.excluded_descriptions = prepared_project.excluded_descriptions.clone();
    for description in &mut updated.descriptions {
        if let Some(previous) = prepared_project
            .descriptions
            .iter()
            .find(|candidate| candidate.id == description.id)
        {
            // Preserve every timing/evidence field from the candidate. Only text,
            // rendered duration and the derived output timeline may change.
            description.original_text = previous.original_text.clone();
            description.rendered_text = previous.rendered_text.clone();
            description.modified = description.text != description.original_text;
            description.gemini_start_sec = previous.gemini_start_sec;
            description.visual_evidence_time_sec = previous.visual_evidence_time_sec;
            description.source_start_sec = previous.source_start_sec;
            description.extended_pause = previous.extended_pause;
        }
    }

    let temporary_project = temporary_sibling_path(project_path, "reanalyzed_fixed");
    if let Err(error) = save_audio_description_project(&temporary_project, &updated) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(error),
        });
    }
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        crate::log_if_err!(
            fs::remove_file(&temporary_project),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Cancelled,
        });
    }
    if let Err(error) = commit_audio_description_pair(
        &export_target,
        &prepared_project.output_mp3_path,
        &temporary_project,
        project_path,
    ) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        crate::log_if_err!(
            fs::remove_file(&temporary_project),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectBatchEditError {
            index: None,
            error: AudioDescriptionProjectEditError::Other(error),
        });
    }

    let normal_descriptions = scheduled
        .iter()
        .filter(|description| !description.extended_pause)
        .count();
    let extended_pauses = scheduled
        .iter()
        .filter(|description| description.extended_pause)
        .count();
    notify_progress(&mut callbacks, 100);
    notify_status(
        &mut callbacks,
        "complete_edit",
        "Reanalyzed segment exported at the original saved timings.",
    );
    Ok(AudioDescriptionOutcome {
        output_path: prepared_project.output_mp3_path.clone(),
        project_path: Some(project_path.to_path_buf()),
        project_warning: None,
        character_catalog_path: None,
        character_catalog_warning: None,
        generated_descriptions: prepared_project.descriptions.len(),
        normal_descriptions,
        extended_pauses,
        dropped_after_tts: 0,
    })
}

pub fn change_audio_description_project_voice(
    project_path: &Path,
    project: &AudioDescriptionProject,
    settings: &AudioDescriptionProjectVoiceSettings,
    cancel: Arc<AtomicBool>,
    mut callbacks: AudioDescriptionCallbacks,
    mut repair_text: impl FnMut(f64, f64, f64, &str) -> Option<String>,
) -> Result<AudioDescriptionProject, AudioDescriptionProjectVoiceError> {
    let voice = settings.voice.trim();
    if voice.is_empty() {
        return Err(AudioDescriptionProjectVoiceError::Other(
            "Audio description: no synthesis voice is selected".to_string(),
        ));
    }
    if project.descriptions.is_empty() {
        return Err(AudioDescriptionProjectVoiceError::Other(
            "Audio description: project contains no descriptions".to_string(),
        ));
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectVoiceError::Cancelled);
    }

    let mut job = audio_description_job_from_project(project);
    job.tts_engine = settings.engine;
    job.tts_voice = voice.to_string();
    job.tts_rate = settings.rate;
    job.tts_volume = settings.volume;
    notify_status(
        &mut callbacks,
        "voice_check",
        "Checking all project descriptions with the selected voice...",
    );
    notify_progress(&mut callbacks, 0);

    let cache_dir = temporary_job_dir().map_err(AudioDescriptionProjectVoiceError::Other)?;
    let tasks = project
        .descriptions
        .iter()
        .enumerate()
        .map(|(index, description)| AudioDescriptionSynthesisTask {
            tts_rate_override: None,
            synthesis_index: index,
            original_index: description.id,
            text: description.text.clone(),
            desired_start_sec: description.source_start_sec,
            visual_start_sec: description.gemini_start_sec,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
        })
        .collect::<Vec<_>>();
    let synthesis_result = synthesize_description_tasks_parallel(
        &tasks,
        &job,
        &cache_dir,
        cancel.clone(),
        |completed, total| {
            notify_progress(
                &mut callbacks,
                (completed as u32).saturating_mul(90) / total.max(1) as u32,
            );
        },
    )
    .map_err(|error| {
        if error == "cancelled" || cancel.load(Ordering::Relaxed) {
            AudioDescriptionProjectVoiceError::Cancelled
        } else {
            AudioDescriptionProjectVoiceError::Other(error)
        }
    });
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    let synthesized = synthesis_result?;

    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectVoiceError::Cancelled);
    }
    let protected_intervals = project
        .protected_intervals
        .iter()
        .filter(|_| !project.allow_dialogue_overlap)
        .map(|interval| BridgeInterval {
            start_sec: interval.start_sec,
            end_sec: interval.end_sec,
        })
        .collect::<Vec<_>>();
    let (mut scheduled, mut dropped) = schedule_synthesized_descriptions(
        &synthesized,
        &protected_intervals,
        project.source_duration_sec,
        project.allow_extended_pauses,
    );
    retry_dropped_descriptions_at_native_rate(
        &synthesized,
        &protected_intervals,
        project.source_duration_sec,
        &job,
        &cancel,
        &mut scheduled,
        &mut dropped,
    )
    .map_err(|error| {
        if error == "cancelled" || cancel.load(Ordering::Relaxed) {
            AudioDescriptionProjectVoiceError::Cancelled
        } else {
            AudioDescriptionProjectVoiceError::Other(error)
        }
    })?;
    while !dropped.is_empty() {
        if cancel.load(Ordering::Relaxed) {
            return Err(AudioDescriptionProjectVoiceError::Cancelled);
        }
        let first = dropped.remove(0);
        let index = project
            .descriptions
            .iter()
            .position(|d| d.id == first.original_index)
            .ok_or(AudioDescriptionProjectVoiceError::DoesNotFit {
                source_start_sec: first.desired_start_sec,
                synthesized_sec: first.tts_duration_sec,
            })?;
        let mut cue = synthesized
            .iter()
            .find(|d| d.original_index == first.original_index)
            .cloned()
            .ok_or_else(|| {
                AudioDescriptionProjectVoiceError::Other("Synthesized description not found".into())
            })?;
        let mut actual = first.tts_duration_sec;
        loop {
            let start = project.descriptions[index].source_start_sec;
            let free = speech_free_intervals(
                &normalize_intervals(&protected_intervals, project.source_duration_sec),
                project.source_duration_sec,
            );
            let reserved: Vec<_> = scheduled
                .iter()
                .map(|d| {
                    (
                        d.start_sec,
                        d.start_sec
                            + if d.extended_pause {
                                MIN_EXTENDED_ANCHOR_SEC
                            } else {
                                scheduled_duration_sec(d)
                            },
                    )
                })
                .collect();
            let available = maximum_description_space(
                &subtract_reserved_intervals(&free, &reserved),
                cue.visual_start_sec,
            );
            let Some(text) = repair_text(start, actual, available, &cue.text) else {
                return Err(AudioDescriptionProjectVoiceError::Cancelled);
            };
            if text.trim().is_empty() {
                continue;
            }
            cue.text = text.trim().to_string();
            cue.tts_rate_override = None;
            let dir = temporary_job_dir().map_err(AudioDescriptionProjectVoiceError::Other)?;
            let result =
                synthesize_description(&cue.text, cue.original_index, &job, &dir, cancel.clone());
            crate::log_if_err!(fs::remove_dir_all(&dir));
            let (samples, sample_rate, channels) = result.map_err(|error| {
                if cancel.load(Ordering::Relaxed) || error == "cancelled" {
                    AudioDescriptionProjectVoiceError::Cancelled
                } else {
                    AudioDescriptionProjectVoiceError::Other(error)
                }
            })?;
            cue.samples = samples;
            cue.sample_rate = sample_rate;
            cue.channels = channels;
            let mut occupied = protected_intervals.clone();
            occupied.extend(scheduled.iter().map(|d| BridgeInterval {
                start_sec: d.start_sec,
                end_sec: d.start_sec
                    + if d.extended_pause {
                        MIN_EXTENDED_ANCHOR_SEC
                    } else {
                        scheduled_duration_sec(d)
                    },
            }));
            let (accepted, mut rejected) = schedule_synthesized_descriptions(
                std::slice::from_ref(&cue),
                &occupied,
                project.source_duration_sec,
                project.allow_extended_pauses,
            );
            scheduled.extend(accepted);
            retry_dropped_descriptions_at_native_rate(
                std::slice::from_ref(&cue),
                &protected_intervals,
                project.source_duration_sec,
                &job,
                &cancel,
                &mut scheduled,
                &mut rejected,
            )
            .map_err(AudioDescriptionProjectVoiceError::Other)?;
            if rejected.is_empty() {
                break;
            }
            actual = rejected[0].tts_duration_sec;
        }
    }
    scheduled.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    if cancel.load(Ordering::Relaxed) {
        return Err(AudioDescriptionProjectVoiceError::Cancelled);
    }
    if !project.source_path.is_file() {
        return Err(AudioDescriptionProjectVoiceError::Other(format!(
            "Audio description: source file not found: {}",
            project.source_path.display()
        )));
    }
    if let Some(parent) = project.output_mp3_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| {
            AudioDescriptionProjectVoiceError::Other(format!(
                "Audio description: create output folder failed: {error}"
            ))
        })?;
    }

    notify_status(
        &mut callbacks,
        "voice_export",
        "Rebuilding the project MP3 with the verified voice...",
    );
    crate::log_debug(
        "Audio description project voice: all descriptions fit; rebuilding MP3 from verified synthesized audio",
    );
    let mix_cues: Vec<AudioDescriptionMixCue> = scheduled
        .iter()
        .map(|description| AudioDescriptionMixCue {
            start_sec: description.start_sec,
            samples: description.samples.clone(),
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: description.extended_pause,
        })
        .collect();
    let export_target = temporary_sibling_path(&project.output_mp3_path, "voice");
    let export_options = AudioDescriptionExportOptions {
        ducking_db: project.ducking_db,
        fade_ms: project.fade_ms,
        bitrate_kbps: project.bitrate_kbps,
        cancel: cancel.clone(),
        source_volume: project.source_volume,
    };
    let mut export_progress = |pct: u32| {
        notify_progress(&mut callbacks, 90 + pct.saturating_mul(10) / 100);
    };
    if let Err(error) = export_audio_description_output(
        &project.source_path,
        &export_target,
        project.audio_stream_index,
        &mix_cues,
        &export_options,
        project.output_is_video,
        Some(&mut export_progress),
    ) {
        if export_target.exists() {
            crate::log_if_err!(
                fs::remove_file(&export_target),
                "Audio description cleanup operation failed"
            );
        }
        return if error == "cancelled" || cancel.load(Ordering::Relaxed) {
            Err(AudioDescriptionProjectVoiceError::Cancelled)
        } else {
            Err(AudioDescriptionProjectVoiceError::Other(error))
        };
    }
    let output_metadata = fs::metadata(&export_target).map_err(|error| {
        AudioDescriptionProjectVoiceError::Other(format!(
            "Audio description: changed-voice MP3 validation failed: {error}"
        ))
    })?;
    if output_metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectVoiceError::Other(
            "Audio description: changed-voice MP3 is empty".to_string(),
        ));
    }
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectVoiceError::Cancelled);
    }

    let calculated_output_duration = project.source_duration_sec
        + scheduled
            .iter()
            .filter(|description| description.extended_pause)
            .map(scheduled_duration_sec)
            .sum::<f64>();
    let output_duration_sec = crate::ffmpeg_export::media_duration_seconds(&export_target)
        .unwrap_or(calculated_output_duration);
    let mut updated = build_audio_description_project(
        &job,
        project.source_duration_sec,
        output_duration_sec,
        &protected_intervals,
        &scheduled,
        &[],
    );
    updated.created_at_utc = project.created_at_utc.clone();
    updated.updated_at_utc = chrono::Utc::now().to_rfc3339();
    updated.bitrate_kbps = project.bitrate_kbps;
    updated.ducking_db = project.ducking_db;
    updated.fade_ms = project.fade_ms;
    for description in &mut updated.descriptions {
        if let Some(previous) = project
            .descriptions
            .iter()
            .find(|candidate| candidate.id == description.id)
        {
            description.original_text = previous.original_text.clone();
            description.modified = description.text != description.original_text;
            description.gemini_start_sec = previous.gemini_start_sec;
        }
    }
    let scheduled_ids = scheduled
        .iter()
        .map(|description| description.original_index)
        .collect::<std::collections::HashSet<_>>();
    let mut excluded = project.excluded_descriptions.clone();
    excluded.retain(|description| !scheduled_ids.contains(&description.id));
    updated.excluded_descriptions = excluded;

    let temporary_project = temporary_sibling_path(project_path, "voice");
    if let Err(error) = save_audio_description_project(&temporary_project, &updated) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectVoiceError::Other(error));
    }
    if let Err(error) = commit_audio_description_pair(
        &export_target,
        &project.output_mp3_path,
        &temporary_project,
        project_path,
    ) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        crate::log_if_err!(
            fs::remove_file(&temporary_project),
            "Audio description cleanup operation failed"
        );
        return Err(AudioDescriptionProjectVoiceError::Other(error));
    }

    notify_progress(&mut callbacks, 100);
    Ok(updated)
}

pub fn delete_audio_description_project_description(
    project_path: &Path,
    project: &AudioDescriptionProject,
    index: usize,
) -> Result<AudioDescriptionProject, String> {
    if project.descriptions.len() <= 1 {
        return Err(
            "Audio description: the only project description cannot be deleted".to_string(),
        );
    }
    if index >= project.descriptions.len() {
        return Err("Audio description: selected project description does not exist".to_string());
    }
    let mut updated = project.clone();
    updated.descriptions.remove(index);
    updated.updated_at_utc = chrono::Utc::now().to_rfc3339();
    save_audio_description_project(project_path, &updated)?;
    Ok(updated)
}

fn audio_description_recoded_source_path(input_path: &Path) -> PathBuf {
    let parent = input_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = input_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("video");
    parent.join(format!("{stem}_recoded.mp4"))
}

fn audio_description_source_is_recoded(input_path: &Path) -> bool {
    input_path
        .file_stem()
        .and_then(|value| value.to_str())
        .is_some_and(|stem| stem.to_ascii_lowercase().ends_with("_recoded"))
}

fn audio_description_selected_audio_stream_index(
    input_path: &Path,
    preferred_audio_stream_index: Option<i32>,
) -> Result<Option<i32>, String> {
    let streams = crate::ffmpeg_source::list_audio_streams(input_path).map_err(|error| {
        format!("Audio description: FFmpeg stream inspection before recode failed: {error}")
    })?;
    if streams.is_empty() {
        return Ok(None);
    }

    let selected = preferred_audio_stream_index
        .and_then(|preferred| streams.iter().find(|stream| stream.index == preferred))
        .or_else(|| streams.iter().find(|stream| stream.is_default))
        .or_else(|| streams.first());
    Ok(selected.map(|stream| stream.index))
}

fn validate_audio_description_recode_output(output_path: &Path) -> Result<(), String> {
    let metadata = fs::metadata(output_path).map_err(|error| {
        format!("Audio description: timestamp recode output validation failed: {error}")
    })?;
    if metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description: remove empty recode output failed"
        );
        return Err("Audio description: timestamp recode produced an empty file".to_string());
    }
    if !crate::ffmpeg_source::has_real_video_stream(output_path).map_err(|error| {
        format!("Audio description: timestamp recode video validation failed: {error}")
    })? {
        crate::log_if_err!(
            fs::remove_file(output_path),
            "Audio description: remove invalid recode output failed"
        );
        return Err(
            "Audio description: timestamp recode produced a file without usable video".to_string(),
        );
    }
    Ok(())
}

fn write_normalized_analysis_video(
    input_path: &Path,
    output_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    crate::log_debug(
        "Audio description: recoding with bundled FFmpeg DLLs (MPEG-4/AAC), no external executable",
    );
    crate::media_conversion::convert_with_preferred_audio_stream(
        input_path,
        output_path,
        &crate::ffmpeg_export::ConvertAudioSettings {
            format: crate::ffmpeg_export::ConvertAudioFormat::Aac,
            quality: crate::ffmpeg_export::ConvertAudioQuality::BitrateKbps(192),
        },
        true,
        None,
        cancel.clone(),
        &mut |_| {},
        preferred_audio_stream_index,
        None,
    )
    .and_then(|()| validate_audio_description_recode_output(output_path))
}

fn recode_audio_description_source_for_invalid_timeline(
    input_path: &Path,
    preferred_audio_stream_index: Option<i32>,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf, String> {
    if audio_description_source_is_recoded(input_path) {
        return Err(
            "Audio description: the already-recoded source still has an invalid Gemini chunk timeline"
                .to_string(),
        );
    }

    let preferred_audio_stream_index =
        audio_description_selected_audio_stream_index(input_path, preferred_audio_stream_index)?;
    let final_path = audio_description_recoded_source_path(input_path);
    let temporary_path = temporary_sibling_path(&final_path, "recode");
    let result = write_normalized_analysis_video(
        input_path,
        &temporary_path,
        preferred_audio_stream_index,
        cancel,
    );
    if let Err(error) = result {
        if temporary_path.exists() {
            crate::log_if_err!(fs::remove_file(&temporary_path));
        }
        return Err(if cancel.load(Ordering::Relaxed) {
            "cancelled".to_string()
        } else {
            error
        });
    }

    if final_path.exists() {
        fs::remove_file(&final_path).map_err(|error| {
            crate::log_if_err!(
                fs::remove_file(&temporary_path),
                "Audio description: cleanup timestamp recode temporary file failed"
            );
            format!(
                "Audio description: could not replace existing recoded source {}: {error}",
                final_path.display()
            )
        })?;
    }
    fs::rename(&temporary_path, &final_path).map_err(|error| {
        crate::log_if_err!(
            fs::remove_file(&temporary_path),
            "Audio description: cleanup timestamp recode temporary file failed"
        );
        format!(
            "Audio description: could not finalize recoded source {}: {error}",
            final_path.display()
        )
    })?;

    crate::log_debug(&format!(
        "Audio description: persistent timestamp recode completed original={} recoded={}",
        input_path.display(),
        final_path.display()
    ));
    Ok(final_path)
}

fn validate_job(job: &AudioDescriptionJob) -> Result<(), String> {
    if !job.input_path.is_file() {
        return Err(format!(
            "Audio description: input file not found: {}",
            job.input_path.display()
        ));
    }
    if job.output_path.as_os_str().is_empty() {
        return Err("Audio description: output path is empty".to_string());
    }
    if job.gemini_api_key.trim().is_empty()
        && (job.sonarpad_ai_service_url.trim().is_empty()
            || job.sonarpad_ai_access_code.trim().is_empty()
            || job.sonarpad_ai_device_id.trim().is_empty())
    {
        return Err(
            "Audio description: Gemini API key or Sonarpad AI access is not configured".to_string(),
        );
    }
    if job.tts_voice.trim().is_empty() {
        return Err("Audio description: no synthesis voice is selected".to_string());
    }
    Ok(())
}

fn verbosity_from_project(value: &str) -> AudioDescriptionVerbosity {
    match value {
        "short" => AudioDescriptionVerbosity::Brief,
        "standard" => AudioDescriptionVerbosity::Standard,
        _ => AudioDescriptionVerbosity::Detailed,
    }
}

fn insert_additional_reanalyzed_descriptions(
    project: &mut AudioDescriptionProject,
    fresh: &[AudioDescriptionProjectDescription],
    used_fresh: &std::collections::HashSet<usize>,
    segment_start: f64,
    segment_end: f64,
    scale: f64,
) -> Result<Vec<usize>, String> {
    let protected = project
        .protected_intervals
        .iter()
        .filter(|_| !project.allow_dialogue_overlap)
        .map(|interval| BridgeInterval {
            start_sec: interval.start_sec,
            end_sec: interval.end_sec,
        })
        .collect::<Vec<_>>();
    let free = speech_free_intervals(
        &normalize_intervals(&protected, project.source_duration_sec),
        project.source_duration_sec,
    )
    .into_iter()
    .filter_map(|(start, end)| {
        let start = start.max(segment_start);
        let end = end.min(segment_end);
        (end > start).then_some((start, end))
    })
    .collect::<Vec<_>>();
    let mut reserved = project
        .descriptions
        .iter()
        .map(|description| {
            (
                description.source_start_sec,
                description.source_start_sec
                    + if description.extended_pause {
                        MIN_EXTENDED_ANCHOR_SEC
                    } else {
                        description.tts_duration_sec
                    },
            )
        })
        .collect::<Vec<_>>();
    let mut next_id = project
        .descriptions
        .iter()
        .map(|d| d.id)
        .chain(project.excluded_descriptions.iter().map(|d| d.id))
        .max()
        .unwrap_or(0);
    let mut inserted = Vec::new();
    for (index, description) in fresh.iter().enumerate() {
        let duration = description.tts_duration_sec;
        let desired = segment_start + description.source_start_sec * scale;
        let visual = segment_start + description.gemini_start_sec * scale;
        if used_fresh.contains(&index)
            || description.extended_pause
            || description.text.trim().is_empty()
            || !duration.is_finite()
            || duration <= 0.0
            || !desired.is_finite()
            || !visual.is_finite()
            || desired < segment_start
            || desired >= segment_end
        {
            continue;
        }
        let available = subtract_reserved_intervals(&free, &reserved);
        let Some(start) = choose_slot(&available, desired, visual, duration, 0.0) else {
            continue;
        };
        next_id = next_id
            .checked_add(1)
            .ok_or("Audio description: description ID overflow")?;
        let mut added = description.clone();
        added.id = next_id;
        added.gemini_start_sec = visual;
        added.visual_evidence_time_sec = description
            .visual_evidence_time_sec
            .map(|time| segment_start + time * scale);
        added.source_start_sec = start;
        added.output_start_sec = start;
        added.output_end_sec = start + duration;
        added.extended_pause_duration_sec = 0.0;
        added.duck_start_sec = Some(
            (start - (AUDIO_DESCRIPTION_FADE_MS + AUDIO_DESCRIPTION_PRE_DUCK_MS) as f64 / 1000.0)
                .max(0.0),
        );
        added.duck_end_sec = Some(start + duration + AUDIO_DESCRIPTION_RELEASE_MS as f64 / 1000.0);
        project.descriptions.push(added);
        reserved.push((start, start + duration));
        inserted.push(next_id);
    }
    Ok(inserted)
}

#[allow(clippy::too_many_arguments)]
pub fn reanalyze_audio_description_project_segment(
    project: &AudioDescriptionProject,
    index: usize,
    gemini_api_key: String,
    sonarpad_ai_service_url: String,
    sonarpad_ai_access_code: String,
    sonarpad_ai_device_id: String,
    gemini_model: String,
    cancel: Arc<AtomicBool>,
    callbacks: AudioDescriptionCallbacks,
) -> Result<AudioDescriptionProjectSegmentReanalysis, String> {
    let selected = project.descriptions.get(index).ok_or_else(|| {
        "Audio description: selected project description does not exist".to_string()
    })?;
    if !project.source_path.exists() {
        return Err(format!(
            "Audio description: source media file does not exist: {}",
            project.source_path.display()
        ));
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }

    let cache_dir = temporary_job_dir()?;
    let result = (|| -> Result<AudioDescriptionProjectSegmentReanalysis, String> {
        let source_duration_sec = if project.source_duration_sec > 0.0 {
            project.source_duration_sec
        } else {
            crate::ffmpeg_export::media_duration_and_start_seconds(&project.source_path)
                .map(|(duration, _)| duration)
                .ok_or_else(|| "Audio description: source duration probe failed".to_string())?
        };

        let callback_state = Arc::new(std::sync::Mutex::new(callbacks));
        if let Ok(mut callbacks) = callback_state.lock() {
            notify_status(
                &mut callbacks,
                "reanalyze_segment",
                "Preparing the selected part as an independent mini-film...",
            );
            notify_progress(&mut callbacks, 0);
        }

        // Recreate the same physical chunk layout used by normal creation and select
        // the chunk containing the chosen description. The selected chunk itself is
        // then treated as a completely independent movie starting at 00:00.
        let segment_cache_dir = cache_dir.join("mini_film_source");
        fs::create_dir_all(&segment_cache_dir)
            .map_err(|error| format!("Audio description: create cache failed: {error}"))?;
        let chunks = prepare_gemini_chunks(
            &project.source_path,
            source_duration_sec,
            &segment_cache_dir,
            project.audio_stream_index,
            &cancel,
        )?;
        let target_sec = if selected.gemini_start_sec.is_finite() {
            selected.gemini_start_sec.max(0.0)
        } else {
            selected.source_start_sec.max(0.0)
        };
        let chosen = chunks
            .iter()
            .find(|chunk| target_sec >= chunk.start_sec && target_sec < chunk.end_sec)
            .or_else(|| {
                chunks.iter().min_by(|left, right| {
                    let left_distance = if target_sec < left.start_sec {
                        left.start_sec - target_sec
                    } else if target_sec > left.end_sec {
                        target_sec - left.end_sec
                    } else {
                        0.0
                    };
                    let right_distance = if target_sec < right.start_sec {
                        right.start_sec - target_sec
                    } else if target_sec > right.end_sec {
                        target_sec - right.end_sec
                    } else {
                        0.0
                    };
                    left_distance
                        .partial_cmp(&right_distance)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            })
            .cloned()
            .ok_or_else(|| "Audio description: no analysis segment is available".to_string())?;
        let segment_start_sec = chosen.start_sec;
        let segment_end_sec = chosen.end_sec;
        let mini_film_path = PathBuf::from(&chosen.path);

        // A normal film with audio is analysed from one self-contained media file.
        // Do the same here. Never combine a separately-seeked WAV with a video chunk:
        // packet/keyframe boundaries can make the two local timelines drift.
        let source_has_audio = !crate::ffmpeg_source::list_audio_streams(&project.source_path)
            .map_err(|error| {
                format!("Audio description: FFmpeg stream inspection failed: {error}")
            })?
            .is_empty();
        let mini_has_audio = !crate::ffmpeg_source::list_audio_streams(&mini_film_path)
            .map_err(|error| {
                format!("Audio description: FFmpeg mini-film inspection failed: {error}")
            })?
            .is_empty();
        if source_has_audio && !mini_has_audio {
            return Err(
                "Audio description: Sonarpad could not create a self-contained reanalysis segment with its soundtrack. The segment was not changed."
                    .to_string(),
            );
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }

        let use_sonarpad_ai = !sonarpad_ai_service_url.trim().is_empty();
        if use_sonarpad_ai {
            if sonarpad_ai_access_code.trim().is_empty() {
                return Err("Audio description: Sonarpad AI access code is empty".to_string());
            }
            if sonarpad_ai_device_id.trim().is_empty() {
                return Err("Audio description: Sonarpad AI device id is empty".to_string());
            }
            if !gemini_api_key.trim().is_empty() {
                return Err(
                    "Audio description: invalid AI configuration: Sonarpad AI mode must not include a personal Gemini API key"
                        .to_string(),
                );
            }
        } else if gemini_api_key.trim().is_empty() {
            return Err("Audio description: Gemini API key is empty".to_string());
        }

        // This is the key point: do NOT reproduce the creation pipeline here.
        // Build a normal job whose input is the mini-film and call the exact same
        // create_audio_description() function used by "Create audio description".
        let mut mini_job = audio_description_job_from_project(project);
        mini_job.input_path = mini_film_path.clone();
        mini_job.output_path = cache_dir.join("reanalyzed_mini_film_audiodescritto.mp3");
        // The mini-film already contains only the soundtrack selected when the
        // original chunk was prepared; let normal creation pick that local stream.
        mini_job.audio_stream_index = None;
        mini_job.save_project = true;
        mini_job.create_video_output = false;
        mini_job.gemini_api_key = gemini_api_key;
        mini_job.sonarpad_ai_service_url = sonarpad_ai_service_url;
        mini_job.sonarpad_ai_access_code = sonarpad_ai_access_code;
        mini_job.sonarpad_ai_device_id = sonarpad_ai_device_id;
        if !gemini_model.trim().is_empty() {
            mini_job.gemini_model = gemini_model;
        }
        mini_job.resume_checkpoint_path = None;

        if let Ok(mut callbacks) = callback_state.lock() {
            notify_status(
                &mut callbacks,
                "reanalyze_segment",
                "Analyzing the mini-film with the exact normal audio-description pipeline...",
            );
        }

        let progress_state = callback_state.clone();
        let status_state = callback_state.clone();
        let quota_state = callback_state.clone();
        let overload_state = callback_state.clone();
        let mini_outcome = create_audio_description(
            &mini_job,
            cancel.clone(),
            AudioDescriptionCallbacks {
                status: Some(Box::new(move |stage, message| {
                    if let Ok(mut callbacks) = status_state.lock()
                        && let Some(callback) = callbacks.status.as_mut()
                    {
                        if stage == "complete" {
                            callback(
                                "reanalyze_segment",
                                "Mini-film analysis complete. Preparing the reanalyzed segment...",
                            );
                        } else {
                            callback(stage, message);
                        }
                    }
                })),
                progress: Some(Box::new(move |pct| {
                    if let Ok(mut callbacks) = progress_state.lock()
                        && let Some(callback) = callbacks.progress.as_mut()
                    {
                        callback(pct.min(100).saturating_mul(95) / 100);
                    }
                })),
                quota: Some(Box::new(move |model, error| {
                    let Ok(mut callbacks) = quota_state.lock() else {
                        return AudioDescriptionQuotaDecision::Stop;
                    };
                    callbacks
                        .quota
                        .as_mut()
                        .map(|callback| callback(model, error))
                        .unwrap_or(AudioDescriptionQuotaDecision::Stop)
                })),
                overload: Some(Box::new(move |model, error| {
                    let Ok(mut callbacks) = overload_state.lock() else {
                        return AudioDescriptionOverloadDecision::Stop;
                    };
                    callbacks
                        .overload
                        .as_mut()
                        .map(|callback| callback(model, error))
                        .unwrap_or(AudioDescriptionOverloadDecision::Stop)
                })),
            },
        )?;
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }

        let mini_project_path = mini_outcome.project_path.ok_or_else(|| {
            "Audio description: the mini-film analysis did not produce a project".to_string()
        })?;
        let mini_project = load_audio_description_project(&mini_project_path)?;
        if mini_project.descriptions.is_empty() {
            return Err(
                "Audio description: the mini-film analysis produced no safe descriptions"
                    .to_string(),
            );
        }

        let segment_span_sec = (segment_end_sec - segment_start_sec).max(0.0);
        let mini_duration_sec = mini_project.source_duration_sec;
        if !segment_span_sec.is_finite()
            || segment_span_sec <= 0.0
            || !mini_duration_sec.is_finite()
            || mini_duration_sec <= 0.0
        {
            return Err(
                "Audio description: invalid mini-film timing; the segment was not changed"
                    .to_string(),
            );
        }

        // Existing cues keep their saved times. New cues use the mini-film's
        // mapped timing only when they fit the original saved dialogue-free gaps.
        let mini_to_source_scale = segment_span_sec / mini_duration_sec;
        if !mini_to_source_scale.is_finite() || !(0.98..=1.02).contains(&mini_to_source_scale) {
            return Err(format!(
                "Audio description: mini-film timing drift is too large ({:.6}); the segment was not changed",
                mini_to_source_scale
            ));
        }
        let map_mini_time_for_matching = |time_sec: f64| {
            let local = time_sec.max(0.0).min(mini_duration_sec);
            (segment_start_sec + local * mini_to_source_scale).min(segment_end_sec)
        };

        let mut segment_indices = project
            .descriptions
            .iter()
            .enumerate()
            .filter(|(_, description)| {
                let time = description.source_start_sec.max(0.0);
                time + 0.001 >= segment_start_sec && time < segment_end_sec + 0.001
            })
            .map(|(project_index, _)| project_index)
            .collect::<Vec<_>>();
        segment_indices.sort_by(|left, right| {
            project.descriptions[*left]
                .source_start_sec
                .total_cmp(&project.descriptions[*right].source_start_sec)
        });
        if segment_indices.is_empty() {
            return Err(
                "Audio description: the selected analysis segment contains no saved descriptions"
                    .to_string(),
            );
        }

        let mut mini_indices = (0..mini_project.descriptions.len()).collect::<Vec<_>>();
        mini_indices.sort_by(|left, right| {
            mini_project.descriptions[*left]
                .source_start_sec
                .total_cmp(&mini_project.descriptions[*right].source_start_sec)
        });

        // Sequence alignment is used only to associate fresh text with the nearest
        // existing saved slot. Missing fresh entries leave the old text untouched;
        // Extra fresh entries are considered separately for still-empty gaps;
        // they must never move an existing saved cue.
        let old_count = segment_indices.len();
        let new_count = mini_indices.len();
        let skip_penalty = 4.0_f64;
        let mut cost = vec![vec![f64::INFINITY; new_count + 1]; old_count + 1];
        let mut step = vec![vec![0_u8; new_count + 1]; old_count + 1];
        cost[0][0] = 0.0;
        for old_pos in 0..=old_count {
            for new_pos in 0..=new_count {
                let current_cost = cost[old_pos][new_pos];
                if !current_cost.is_finite() {
                    continue;
                }
                if old_pos < old_count {
                    let candidate_cost = current_cost + skip_penalty;
                    if candidate_cost < cost[old_pos + 1][new_pos] {
                        cost[old_pos + 1][new_pos] = candidate_cost;
                        step[old_pos + 1][new_pos] = 1;
                    }
                }
                if new_pos < new_count {
                    let candidate_cost = current_cost + skip_penalty;
                    if candidate_cost < cost[old_pos][new_pos + 1] {
                        cost[old_pos][new_pos + 1] = candidate_cost;
                        step[old_pos][new_pos + 1] = 2;
                    }
                }
                if old_pos < old_count && new_pos < new_count {
                    let old_time = project.descriptions[segment_indices[old_pos]].source_start_sec;
                    let new_time = map_mini_time_for_matching(
                        mini_project.descriptions[mini_indices[new_pos]].source_start_sec,
                    );
                    let distance = (old_time - new_time).abs();
                    if distance <= 12.0 {
                        let candidate_cost = current_cost + distance;
                        if candidate_cost < cost[old_pos + 1][new_pos + 1] {
                            cost[old_pos + 1][new_pos + 1] = candidate_cost;
                            step[old_pos + 1][new_pos + 1] = 3;
                        }
                    }
                }
            }
        }

        let mut associations = Vec::new();
        let (mut old_pos, mut new_pos) = (old_count, new_count);
        while old_pos > 0 || new_pos > 0 {
            match step[old_pos][new_pos] {
                3 => {
                    associations.push((old_pos - 1, new_pos - 1));
                    old_pos -= 1;
                    new_pos -= 1;
                }
                1 => old_pos -= 1,
                2 => new_pos -= 1,
                _ if old_pos > 0 => old_pos -= 1,
                _ if new_pos > 0 => new_pos -= 1,
                _ => break,
            }
        }
        associations.reverse();

        let mut candidate = project.clone();
        let mut accepted = 0_usize;
        let mut changed = 0_usize;
        let mut rejected_too_long = 0_usize;
        let mut used_fresh = std::collections::HashSet::new();
        for (saved_pos, fresh_pos) in associations {
            used_fresh.insert(mini_indices[fresh_pos]);
            let project_index = segment_indices[saved_pos];
            let fresh = &mini_project.descriptions[mini_indices[fresh_pos]];
            let available =
                audio_description_project_edit_available_duration(project, project_index)?;
            if let Some(available_sec) = available
                && fresh.tts_duration_sec > available_sec + 0.010
            {
                rejected_too_long += 1;
                crate::log_debug(&format!(
                    "Audio description segment reanalysis: keeping saved slot id={} at {:.3}s because fresh TTS is too long ({:.3}s > {:.3}s)",
                    project.descriptions[project_index].id,
                    project.descriptions[project_index].source_start_sec,
                    fresh.tts_duration_sec,
                    available_sec
                ));
                continue;
            }

            accepted += 1;
            let saved = &mut candidate.descriptions[project_index];
            let fresh_text = fresh.text.trim();
            if fresh_text.is_empty() {
                continue;
            }
            if saved.text != fresh_text {
                changed += 1;
            }
            saved.text = fresh_text.to_string();
            saved.rendered_text = if fresh.rendered_text.trim().is_empty() {
                fresh_text.to_string()
            } else {
                fresh.rendered_text.clone()
            };
            saved.tts_duration_sec = fresh.tts_duration_sec;
            saved.tts_rate_override = fresh.tts_rate_override;
            saved.modified = saved.text != saved.original_text;
            // Deliberately preserve: id, gemini_start_sec, visual evidence,
            // source_start_sec, extended_pause and all saved timing metadata.
        }

        let inserted_ids = insert_additional_reanalyzed_descriptions(
            &mut candidate,
            &mini_project.descriptions,
            &used_fresh,
            segment_start_sec,
            segment_end_sec,
            mini_to_source_scale,
        )?;
        let mut segment_description_ids = segment_indices
            .iter()
            .map(|project_index| project.descriptions[*project_index].id)
            .collect::<Vec<_>>();
        segment_description_ids.extend(inserted_ids.iter().copied());
        candidate
            .descriptions
            .sort_by(|left, right| left.source_start_sec.total_cmp(&right.source_start_sec));
        segment_indices = candidate
            .descriptions
            .iter()
            .enumerate()
            .filter(|(_, description)| segment_description_ids.contains(&description.id))
            .map(|(index, _)| index)
            .collect();

        if accepted == 0 && inserted_ids.is_empty() {
            return Err(
                "Audio description: no fresh description could be matched safely to the saved segment slots; the segment was not changed"
                    .to_string(),
            );
        }

        // Pre-synthesize every description in this reanalyzed segment now, while
        // the reanalysis operation is still running. Space must never start Edge
        // synthesis for an unchanged reanalysis proposal: it should only play a
        // WAV that is already ready in this temporary segment cache.
        if let Ok(mut callbacks) = callback_state.lock() {
            notify_status(
                &mut callbacks,
                "reanalyze_segment",
                "Preparing instant previews for the reanalyzed segment...",
            );
            notify_progress(&mut callbacks, 95);
        }
        let preview_cache_dir = temporary_job_dir()?;
        let preview_job = audio_description_job_from_project(&candidate);
        let preview_tasks = segment_indices
            .iter()
            .map(|project_index| {
                let description = &candidate.descriptions[*project_index];
                AudioDescriptionSynthesisTask {
                    tts_rate_override: description.tts_rate_override,
                    synthesis_index: description.id,
                    original_index: description.id,
                    text: description.text.clone(),
                    desired_start_sec: description.gemini_start_sec,
                    visual_start_sec: description.gemini_start_sec,
                    visual_evidence_time_sec: description.visual_evidence_time_sec,
                    mandatory: false,
                    slot_start_sec: None,
                    slot_end_sec: None,
                }
            })
            .collect::<Vec<_>>();
        let preview_progress_state = callback_state.clone();
        let preview_synthesized = match synthesize_description_tasks_parallel(
            &preview_tasks,
            &preview_job,
            &preview_cache_dir,
            cancel.clone(),
            move |completed, total| {
                if let Ok(mut callbacks) = preview_progress_state.lock() {
                    let pct = 95 + (completed as u32).saturating_mul(5) / total.max(1) as u32;
                    notify_progress(&mut callbacks, pct.min(100));
                }
            },
        ) {
            Ok(value) => value,
            Err(error) => {
                crate::log_if_err!(
                    fs::remove_dir_all(&preview_cache_dir),
                    "Audio description reanalysis preview cache cleanup failed"
                );
                return Err(error);
            }
        };
        if cancel.load(Ordering::Relaxed) {
            crate::log_if_err!(
                fs::remove_dir_all(&preview_cache_dir),
                "Audio description reanalysis preview cache cleanup failed"
            );
            return Err("cancelled".to_string());
        }

        let mut preview_audio = HashMap::with_capacity(preview_synthesized.len());
        for rendered in preview_synthesized {
            let Some(project_index) = candidate
                .descriptions
                .iter()
                .position(|description| description.id == rendered.original_index)
            else {
                crate::log_if_err!(
                    fs::remove_dir_all(&preview_cache_dir),
                    "Audio description reanalysis preview cache cleanup failed"
                );
                return Err(
                    "Audio description: cached reanalysis preview no longer matches the project"
                        .to_string(),
                );
            };
            let frames = rendered.samples.len() / rendered.channels.max(1) as usize;
            let duration_sec = frames as f64 / rendered.sample_rate.max(1) as f64;
            let available =
                audio_description_project_edit_available_duration(&candidate, project_index)?;
            if let Err(error) =
                validate_audio_description_project_edit_duration(available, duration_sec)
            {
                crate::log_if_err!(
                    fs::remove_dir_all(&preview_cache_dir),
                    "Audio description reanalysis preview cache cleanup failed"
                );
                return Err(format!(
                    "Audio description: cached preview for saved slot {} failed the final duration check: {}",
                    rendered.original_index, error
                ));
            }
            candidate.descriptions[project_index].tts_duration_sec = duration_sec;
            let path = preview_cache_dir.join(format!(
                "reanalyzed_preview_{:05}.wav",
                rendered.original_index
            ));
            if let Err(error) = write_audio_description_preview_wav(
                &path,
                rendered.samples.as_ref(),
                rendered.sample_rate,
                rendered.channels,
            ) {
                crate::log_if_err!(
                    fs::remove_dir_all(&preview_cache_dir),
                    "Audio description reanalysis preview cache cleanup failed"
                );
                return Err(error);
            }
            preview_audio.insert(rendered.original_index, (path, duration_sec));
        }
        let preview_cache_owner = Arc::new(AudioDescriptionProjectPreviewCacheDir {
            path: preview_cache_dir,
        });
        let preview_audio = preview_audio
            .into_iter()
            .map(|(description_id, (path, duration_sec))| {
                (
                    description_id,
                    AudioDescriptionProjectPreviewAudio {
                        path,
                        _cache_dir: preview_cache_owner.clone(),
                        duration_sec,
                    },
                )
            })
            .collect::<HashMap<_, _>>();
        crate::log_debug(&format!(
            "Audio description segment reanalysis: cached {} instant preview WAV(s); Space will not invoke TTS for unchanged reanalyzed descriptions",
            preview_audio.len()
        ));

        // Recompute only derived output positions. Source positions and saved
        // Pyannote intervals remain bit-for-bit unchanged from the loaded project.
        let mut output_offset_sec = 0.0_f64;
        for description in &mut candidate.descriptions {
            let duration = description.tts_duration_sec.max(0.0);
            description.output_start_sec = description.source_start_sec + output_offset_sec;
            description.output_end_sec = description.output_start_sec + duration;
            if description.extended_pause {
                description.extended_pause_duration_sec = duration;
                description.duck_start_sec = None;
                description.duck_end_sec = None;
                output_offset_sec += duration;
            } else {
                description.extended_pause_duration_sec = 0.0;
                description.duck_start_sec = Some(
                    (description.output_start_sec
                        - (AUDIO_DESCRIPTION_FADE_MS + AUDIO_DESCRIPTION_PRE_DUCK_MS) as f64
                            / 1000.0)
                        .max(0.0),
                );
                description.duck_end_sec =
                    Some(description.output_end_sec + AUDIO_DESCRIPTION_RELEASE_MS as f64 / 1000.0);
            }
        }
        candidate.output_duration_sec = candidate.source_duration_sec + output_offset_sec;
        candidate.gemini_model = mini_project.gemini_model.clone();
        candidate.updated_at_utc = chrono::Utc::now().to_rfc3339();

        let selected_id = selected.id;
        let focus_index = candidate
            .descriptions
            .iter()
            .position(|description| description.id == selected_id)
            .unwrap_or_else(|| index.min(candidate.descriptions.len().saturating_sub(1)));

        crate::log_debug(&format!(
            "Audio description segment reanalysis: FIXED SAVED TIMELINE; saved_slots={} fresh_descriptions={} matched={} changed={} kept_old_unmatched={} kept_old_too_long={} source_range={:.3}-{:.3}s; protected_intervals_unchanged={} added={}",
            old_count,
            new_count,
            accepted,
            changed,
            old_count.saturating_sub(accepted + rejected_too_long),
            rejected_too_long,
            segment_start_sec,
            segment_end_sec,
            true,
            inserted_ids.len()
        ));
        if let Ok(mut callbacks) = callback_state.lock() {
            notify_progress(&mut callbacks, 100);
            notify_status(
                &mut callbacks,
                "reanalyze_segment",
                "Segment reanalysis complete. Original saved timings and silences were preserved.",
            );
        }

        Ok(AudioDescriptionProjectSegmentReanalysis {
            focus_index,
            project: candidate,
            segment_description_ids,
            preview_audio,
        })
    })();
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    result
}

pub fn reexport_audio_description_project(
    project_path: &Path,
    project: &AudioDescriptionProject,
    cancel: Arc<AtomicBool>,
    mut callbacks: AudioDescriptionCallbacks,
) -> Result<AudioDescriptionOutcome, String> {
    if !project.source_path.is_file() {
        return Err(format!(
            "Audio description: source file not found: {}",
            project.source_path.display()
        ));
    }
    if project.descriptions.is_empty() {
        return Err("Audio description: project contains no descriptions to export".to_string());
    }
    if project.tts_voice.trim().is_empty() {
        return Err("Audio description: project has no synthesis voice".to_string());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }

    let job = audio_description_job_from_project(project);
    if let Some(parent) = job.output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Audio description: create output folder failed: {error}"))?;
    }

    notify_status(
        &mut callbacks,
        "tts_edit",
        "Synthesizing the edited project descriptions with Sonarpad...",
    );
    notify_progress(&mut callbacks, 0);
    let cache_dir = temporary_job_dir()?;
    let tasks = project
        .descriptions
        .iter()
        .enumerate()
        .map(|(index, description)| AudioDescriptionSynthesisTask {
            tts_rate_override: description.tts_rate_override,
            synthesis_index: index,
            original_index: description.id,
            text: description.text.clone(),
            desired_start_sec: description.source_start_sec,
            visual_start_sec: description.gemini_start_sec,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
        })
        .collect::<Vec<_>>();
    let synthesis_result = synthesize_description_tasks_parallel(
        &tasks,
        &job,
        &cache_dir,
        cancel.clone(),
        |completed, total| {
            notify_progress(
                &mut callbacks,
                (completed as u32).saturating_mul(60) / total.max(1) as u32,
            );
        },
    );
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    let synthesized = synthesis_result?;
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }

    let protected_intervals: Vec<BridgeInterval> = project
        .protected_intervals
        .iter()
        .filter(|_| !project.allow_dialogue_overlap)
        .map(|interval| BridgeInterval {
            start_sec: interval.start_sec,
            end_sec: interval.end_sec,
        })
        .collect();
    notify_status(
        &mut callbacks,
        "schedule_edit",
        "Checking edited descriptions against the saved Pyannote intervals...",
    );
    let (mut scheduled, mut dropped_descriptions) = schedule_synthesized_descriptions(
        &synthesized,
        &protected_intervals,
        project.source_duration_sec,
        project.allow_extended_pauses,
    );

    retry_dropped_descriptions_at_native_rate(
        &synthesized,
        &protected_intervals,
        project.source_duration_sec,
        &job,
        &cancel,
        &mut scheduled,
        &mut dropped_descriptions,
    )?;
    if scheduled.is_empty() {
        return Err("Audio description: no edited description can be placed safely".to_string());
    }

    let mix_cues: Vec<AudioDescriptionMixCue> = scheduled
        .iter()
        .map(|description| AudioDescriptionMixCue {
            start_sec: description.start_sec,
            samples: description.samples.clone(),
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: description.extended_pause,
        })
        .collect();
    let export_target = temporary_sibling_path(&project.output_mp3_path, "edited");
    let export_options = AudioDescriptionExportOptions {
        ducking_db: project.ducking_db,
        fade_ms: project.fade_ms,
        bitrate_kbps: project.bitrate_kbps,
        cancel: cancel.clone(),
        source_volume: project.source_volume,
    };
    notify_status(
        &mut callbacks,
        "export_edit",
        if project.output_is_video {
            "Creating the edited audio-described video without re-encoding the video stream..."
        } else {
            "Exporting the edited MP3 with Sonarpad's Rust FFmpeg libraries..."
        },
    );
    let mut export_progress = |pct: u32| {
        notify_progress(&mut callbacks, 65 + pct.saturating_mul(35) / 100);
    };
    if let Err(error) = export_audio_description_output(
        &project.source_path,
        &export_target,
        project.audio_stream_index,
        &mix_cues,
        &export_options,
        project.output_is_video,
        Some(&mut export_progress),
    ) {
        if export_target.exists() {
            crate::log_if_err!(
                fs::remove_file(&export_target),
                "Audio description cleanup operation failed"
            );
        }
        return Err(error);
    }
    let output_metadata = fs::metadata(&export_target)
        .map_err(|error| format!("Audio description: edited output validation failed: {error}"))?;
    if output_metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err("Audio description: edited output is empty".to_string());
    }
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err("cancelled".to_string());
    }

    let calculated_output_duration = project.source_duration_sec
        + scheduled
            .iter()
            .filter(|description| description.extended_pause)
            .map(scheduled_duration_sec)
            .sum::<f64>();
    let output_duration_sec = crate::ffmpeg_export::media_duration_seconds(&export_target)
        .unwrap_or(calculated_output_duration);
    let mut updated = build_audio_description_project(
        &job,
        project.source_duration_sec,
        output_duration_sec,
        &protected_intervals,
        &scheduled,
        &dropped_descriptions,
    );
    updated.created_at_utc = project.created_at_utc.clone();
    updated.updated_at_utc = chrono::Utc::now().to_rfc3339();
    for description in &mut updated.descriptions {
        if let Some(previous) = project
            .descriptions
            .iter()
            .find(|candidate| candidate.id == description.id)
        {
            description.original_text = previous.original_text.clone();
            description.modified = description.text != description.original_text;
            description.gemini_start_sec = previous.gemini_start_sec;
        }
    }
    let scheduled_ids = scheduled
        .iter()
        .map(|description| description.original_index)
        .collect::<std::collections::HashSet<_>>();
    let mut excluded = project.excluded_descriptions.clone();
    excluded.retain(|description| !scheduled_ids.contains(&description.id));
    for description in &dropped_descriptions {
        excluded.retain(|candidate| candidate.id != description.original_index);
        excluded.push(AudioDescriptionProjectExcluded {
            id: description.original_index,
            text: description.text.clone(),
            gemini_start_sec: description.desired_start_sec,
            tts_duration_sec: description.tts_duration_sec,
            reason: "dropped_after_project_edit_real_tts_duration".to_string(),
        });
    }
    excluded.sort_by_key(|description| description.id);
    updated.excluded_descriptions = excluded;

    let temporary_project = temporary_sibling_path(project_path, "edited");
    if let Err(error) = save_audio_description_project(&temporary_project, &updated) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        return Err(error);
    }
    if cancel.load(Ordering::Relaxed) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        crate::log_if_err!(
            fs::remove_file(&temporary_project),
            "Audio description cleanup operation failed"
        );
        return Err("cancelled".to_string());
    }
    if let Err(error) = commit_audio_description_pair(
        &export_target,
        &project.output_mp3_path,
        &temporary_project,
        project_path,
    ) {
        crate::log_if_err!(
            fs::remove_file(&export_target),
            "Audio description cleanup operation failed"
        );
        crate::log_if_err!(
            fs::remove_file(&temporary_project),
            "Audio description cleanup operation failed"
        );
        return Err(error);
    }

    let normal_descriptions = scheduled
        .iter()
        .filter(|description| !description.extended_pause)
        .count();
    let extended_pauses = scheduled
        .iter()
        .filter(|description| description.extended_pause)
        .count();
    notify_progress(&mut callbacks, 100);
    notify_status(
        &mut callbacks,
        "complete_edit",
        if project.output_is_video {
            "Edited audio-described video export complete."
        } else {
            "Edited audio-description MP3 export complete."
        },
    );
    Ok(AudioDescriptionOutcome {
        output_path: project.output_mp3_path.clone(),
        project_path: Some(project_path.to_path_buf()),
        project_warning: None,
        character_catalog_path: None,
        character_catalog_warning: None,
        generated_descriptions: project.descriptions.len(),
        normal_descriptions,
        extended_pauses,
        dropped_after_tts: dropped_descriptions.len(),
    })
}

pub fn create_audio_description(
    job: &AudioDescriptionJob,
    cancel: Arc<AtomicBool>,
    mut callbacks: AudioDescriptionCallbacks,
) -> Result<AudioDescriptionOutcome, String> {
    let _power_awake = crate::power_awake::acquire("audio-description-ai");
    validate_job(job)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }
    if let Some(parent) = job.output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Audio description: create output folder failed: {error}"))?;
    }

    let checkpoint_path = job
        .resume_checkpoint_path
        .clone()
        .unwrap_or_else(|| audio_description_partial_checkpoint_path(&job.output_path));

    // Read before preparing media, so a resumed compatibility job does not
    // retry the rejected normal layout or overwrite its saved progress.
    let saved_checkpoint = if job.resume_checkpoint_path.is_some() {
        Some(load_audio_description_partial_checkpoint(&checkpoint_path)?)
    } else {
        None
    };
    let mut chunk_mode = saved_checkpoint
        .as_ref()
        .and_then(|checkpoint| checkpoint.chunk_layout.as_ref())
        .map(|layout| layout.mode)
        .unwrap_or_default();

    notify_status(
        &mut callbacks,
        "analysis_prepare",
        "Preparing media with Sonarpad FFmpeg libraries...",
    );
    notify_progress(&mut callbacks, 0);

    let analysis_cache_dir = temporary_job_dir()?;
    let prepare_source = |callbacks: &mut AudioDescriptionCallbacks,
                          source_path: &Path,
                          cache_dir: &Path,
                          audio_stream_index: Option<i32>|
     -> Result<
        (f64, Option<PathBuf>, Vec<AudioDescriptionPreparedChunk>),
        String,
    > {
        fs::create_dir_all(cache_dir)
            .map_err(|error| format!("Audio description: create analysis cache failed: {error}"))?;
        let (raw_duration_sec, format_start_sec) =
            crate::ffmpeg_export::media_duration_and_start_seconds(source_path).ok_or_else(
                || "Audio description: FFmpeg could not read media duration".to_string(),
            )?;
        let duration_sec = normalize_audio_description_source_duration(
            source_path,
            raw_duration_sec,
            format_start_sec,
        );
        if (duration_sec - raw_duration_sec).abs() > 0.001 {
            crate::log_debug(&format!(
                "Audio description: normalized source duration raw={:.3}s start_time={:.3}s local={:.3}s path={}",
                raw_duration_sec,
                format_start_sec,
                duration_sec,
                source_path.display()
            ));
        }
        if duration_sec <= 0.0 {
            return Err("Audio description: selected media is empty".to_string());
        }
        let has_video =
            crate::ffmpeg_source::has_real_video_stream(source_path).map_err(|error| {
                format!("Audio description: FFmpeg video inspection failed: {error}")
            })?;
        if !has_video {
            return Err("Audio description: selected file has no usable video stream".to_string());
        }
        let audio_streams =
            crate::ffmpeg_source::list_audio_streams(source_path).map_err(|error| {
                format!("Audio description: FFmpeg stream inspection failed: {error}")
            })?;
        let audio_wav_path = if audio_streams.is_empty() {
            None
        } else {
            notify_status(
                callbacks,
                "pyannote_prepare",
                "Decoding mono 16 kHz audio with Sonarpad FFmpeg libraries...",
            );
            let path = cache_dir.join("pyannote_input.wav");
            match write_pyannote_wav(source_path, &path, audio_stream_index, &cancel) {
                Ok(()) => {}
                Err(error)
                    if error
                        .starts_with("Audio description: FFmpeg DLL Pyannote recovery needed:") =>
                {
                    notify_status(
                        callbacks,
                        "pyannote_audio_recovery",
                        "Damaged audio detected. Recovering the soundtrack with bundled FFmpeg libraries...",
                    );
                    crate::log_debug(&format!(
                        "Audio description: normal Pyannote audio decoder reached corruption safety limit; starting FFmpeg DLL fallback: {error}"
                    ));
                    recover_pyannote_wav_with_ffmpeg_libraries(
                        source_path,
                        &path,
                        audio_stream_index,
                        duration_sec,
                        &cancel,
                    )?;
                }
                Err(error) => return Err(error),
            }
            Some(path)
        };
        notify_progress(callbacks, 5);
        notify_status(
            callbacks,
            "chunk_prepare",
            "Preparing Gemini video chunks with Sonarpad FFmpeg libraries...",
        );
        let chunks = match chunk_mode {
            AudioDescriptionChunkMode::Normal => prepare_gemini_chunks_with_header_recovery(
                source_path,
                duration_sec,
                cache_dir,
                audio_stream_index,
                &cancel,
            )?,
            mode => prepare_gemini_compatibility_chunks(
                source_path,
                duration_sec,
                &cache_dir.join("gemini_resume"),
                audio_stream_index,
                &cancel,
                if mode == AudioDescriptionChunkMode::Mp4 {
                    "mp4"
                } else {
                    "mkv"
                },
                mode == AudioDescriptionChunkMode::Mp4,
            )?,
        };
        notify_progress(callbacks, 10);
        Ok((duration_sec, audio_wav_path, chunks))
    };

    let original_cache_dir = analysis_cache_dir.join("source");
    let preparation_result = prepare_source(
        &mut callbacks,
        &job.input_path,
        &original_cache_dir,
        job.audio_stream_index,
    );

    let needs_timestamp_recode = matches!(
        preparation_result.as_ref(),
        Err(error) if error == "Audio description: invalid Gemini chunk timeline"
    ) && !audio_description_source_is_recoded(&job.input_path);
    if needs_timestamp_recode {
        notify_status(
            &mut callbacks,
            "timestamp_recode_start",
            "The source video has invalid timestamps. Sonarpad is creating a permanent normalized copy before continuing...",
        );
        crate::log_debug(&format!(
            "Audio description: invalid Gemini chunk timeline detected; performing isolated permanent recode before restarting the original pipeline source={}",
            job.input_path.display()
        ));

        let recoded_path = audio_description_recoded_source_path(&job.input_path);
        let recoded_is_current = if recoded_path.is_file() {
            match (
                fs::metadata(&job.input_path).and_then(|metadata| metadata.modified()),
                fs::metadata(&recoded_path).and_then(|metadata| metadata.modified()),
            ) {
                (Ok(source_modified), Ok(recoded_modified)) => recoded_modified >= source_modified,
                _ => false,
            }
        } else {
            false
        };

        let recoded_path = if recoded_is_current {
            crate::log_debug(&format!(
                "Audio description: reusing current persistent recoded source before clean pipeline restart path={}",
                recoded_path.display()
            ));
            recoded_path
        } else {
            recode_audio_description_source_for_invalid_timeline(
                &job.input_path,
                job.audio_stream_index,
                &cancel,
            )?
        };

        notify_status(
            &mut callbacks,
            "timestamp_recode_done",
            "Timestamp normalization completed. Sonarpad is restarting the normal audio-description pipeline on the recoded file...",
        );
        crate::log_if_err!(
            fs::remove_dir_all(&analysis_cache_dir),
            "Audio description cleanup operation failed"
        );

        let mut restarted_job = job.clone();
        restarted_job.input_path = recoded_path;
        restarted_job.audio_stream_index = None;
        crate::log_debug(&format!(
            "Audio description: restarting create_audio_description from the beginning with recoded source={} and otherwise unchanged job",
            restarted_job.input_path.display()
        ));
        return create_audio_description(&restarted_job, cancel.clone(), callbacks);
    }

    let (duration_sec, audio_wav_path, mut chunks) = match preparation_result {
        Ok(value) => value,
        Err(error) => {
            crate::log_if_err!(
                fs::remove_dir_all(&analysis_cache_dir),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
    };
    let resume = if let Some(checkpoint) = saved_checkpoint.as_ref() {
        let restore = (|| -> Result<AudioDescriptionBridgeResume, String> {
            if checkpoint.source_path != job.input_path
                || checkpoint.audio_stream_index != job.audio_stream_index
                || (checkpoint.source_duration_sec - duration_sec).abs() > 0.5
            {
                return Err("Audio description: resume source does not match the checkpoint; saved progress was preserved".to_string());
            }
            if checkpoint.chunk_layout.is_none() && checkpoint.total_chunks != chunks.len() {
                // Older checkpoints did not record the preparation mode. Recover
                // the small compatibility layout using the MP4 container that
                // also works when Gemini rejects MKV. Never reuse the old index
                // against the normal (usually much smaller) chunk count.
                crate::log_debug(
                    "Audio description: recovering legacy compatibility checkpoint with MP4 segments",
                );
                chunks = prepare_gemini_compatibility_chunks(
                    &job.input_path,
                    duration_sec,
                    &analysis_cache_dir.join("gemini_resume_mp4"),
                    job.audio_stream_index,
                    &cancel,
                    "mp4",
                    true,
                )?;
                chunk_mode = AudioDescriptionChunkMode::Mp4;
            }
            let resume = checkpoint.resume_for_chunks(&chunks)?;
            crate::log_debug(&format!(
                "Audio description: resuming chunk {}/{} with preparation {:?}",
                resume.completed_chunks.saturating_add(1).min(chunks.len()),
                chunks.len(),
                chunk_mode
            ));
            Ok(resume)
        })();
        match restore {
            Ok(resume) => Some(resume),
            Err(error) => {
                crate::log_if_err!(
                    fs::remove_dir_all(&analysis_cache_dir),
                    "Audio description cleanup operation failed"
                );
                return Err(error);
            }
        }
    } else {
        None
    };
    let use_sonarpad_ai = !job.sonarpad_ai_service_url.trim().is_empty();
    if use_sonarpad_ai && !job.gemini_api_key.trim().is_empty() {
        return Err(
            "Audio description: invalid AI configuration: Sonarpad AI mode must not include a personal Gemini API key".to_string(),
        );
    }
    if !use_sonarpad_ai && job.gemini_api_key.trim().is_empty() {
        return Err(
            "Audio description: invalid AI configuration: personal Gemini mode requires an API key"
                .to_string(),
        );
    }
    crate::log_debug(if use_sonarpad_ai {
        "Audio description: AI access mode = Sonarpad AI (personal Gemini API key disabled)"
    } else {
        "Audio description: AI access mode = personal Gemini API key"
    });

    let bridge_request = AudioDescriptionBridgeRequest {
        input_path: job.input_path.to_string_lossy().to_string(),
        audio_wav_path: audio_wav_path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        duration_sec,
        chunks,
        language: job.language_code.clone(),
        verbosity: job.verbosity.as_bridge_value().to_string(),
        allow_extended_pauses: job.allow_extended_pauses,
        allow_nonverbal_vocals: job.allow_nonverbal_vocals,
        allow_dialogue_overlap: job.allow_dialogue_overlap,
        recognize_characters: job.recognize_characters,
        recognize_screen_text: job.recognize_screen_text,
        user_prompt: job.user_prompt.clone(),
        initial_character_glossary: job
            .character_catalog
            .as_ref()
            .map(|catalog| catalog.characters.clone())
            .unwrap_or_default(),
        ai_access_mode: if job.sonarpad_ai_service_url.trim().is_empty() {
            "personal".to_string()
        } else {
            "sonarpad".to_string()
        },
        gemini_api_key: job.gemini_api_key.clone(),
        sonarpad_ai_service_url: job.sonarpad_ai_service_url.clone(),
        sonarpad_ai_access_code: job.sonarpad_ai_access_code.clone(),
        sonarpad_ai_device_id: job.sonarpad_ai_device_id.clone(),
        gemini_model: job.gemini_model.clone(),
        resume,
    };
    let callback_state = Arc::new(std::sync::Mutex::new(callbacks));
    let latest_progress = Arc::new(std::sync::Mutex::new(bridge_request.resume.clone().map(
        |resume| AudioDescriptionAnalysisProgress {
            layout: AudioDescriptionChunkLayout::from_chunks(chunk_mode, &bridge_request.chunks),
            resume,
        },
    )));
    let analysis_result = {
        let run_bridge_once = |request: &AudioDescriptionBridgeRequest,
                               mode: AudioDescriptionChunkMode| {
            let mut request = request.clone();
            request.resume = latest_progress
                .lock()
                .map_err(|_| "Audio description: progress state poisoned".to_string())?
                .as_ref()
                .map(|progress| progress.resume_on(&request.chunks))
                .transpose()?;
            let checkpoint_layout = AudioDescriptionChunkLayout::from_chunks(mode, &request.chunks);
            let checkpoint_progress = latest_progress.clone();
            let download_state = callback_state.clone();
            let progress_state = callback_state.clone();
            let status_state = callback_state.clone();
            let quota_state = callback_state.clone();
            let overload_state = callback_state.clone();
            let checkpoint_job = job.clone();
            let checkpoint_target = checkpoint_path.clone();
            run_audio_description_bridge(
                &request,
                cancel.clone(),
                AudioDescriptionBridgeCallbacks {
                    download: Some(Box::new(move |pct| {
                        if let Ok(mut callbacks) = download_state.lock() {
                            notify_status(
                                &mut callbacks,
                                "download",
                                "Downloading the audio-description analysis module...",
                            );
                            notify_progress(
                                &mut callbacks,
                                (pct.max(0) as u32).saturating_mul(10) / 100,
                            );
                        }
                    })),
                    progress: Some(Box::new(move |pct| {
                        if let Ok(mut callbacks) = progress_state.lock() {
                            notify_progress(
                                &mut callbacks,
                                10 + (pct.max(0) as u32).saturating_mul(45) / 100,
                            );
                        }
                    })),
                    status: Some(Box::new(move |stage, message| {
                        if let Ok(mut callbacks) = status_state.lock() {
                            notify_status(&mut callbacks, stage, message);
                        }
                    })),
                    quota: Some(Box::new(move |model, error| {
                        let Ok(mut callbacks) = quota_state.lock() else {
                            return AudioDescriptionQuotaDecision::Stop;
                        };
                        callbacks
                            .quota
                            .as_mut()
                            .map(|callback| callback(model, error))
                            .unwrap_or(AudioDescriptionQuotaDecision::Wait)
                    })),
                    overload: Some(Box::new(move |model, error| {
                        let Ok(mut callbacks) = overload_state.lock() else {
                            return AudioDescriptionOverloadDecision::Stop;
                        };
                        callbacks
                            .overload
                            .as_mut()
                            .map(|callback| callback(model, error))
                            .unwrap_or(AudioDescriptionOverloadDecision::Wait)
                    })),
                    checkpoint: Some(Box::new(move |checkpoint| {
                        if checkpoint.total_chunks != checkpoint_layout.timeline.len()
                            || checkpoint.completed_chunks > checkpoint.total_chunks
                        {
                            crate::log_debug(
                                "Audio description: rejected inconsistent worker checkpoint",
                            );
                            return;
                        }
                        if let Ok(mut progress) = checkpoint_progress.lock() {
                            *progress = Some(AudioDescriptionAnalysisProgress {
                                layout: checkpoint_layout.clone(),
                                resume: AudioDescriptionBridgeResume {
                                    completed_chunks: checkpoint.completed_chunks,
                                    descriptions: checkpoint.descriptions.clone(),
                                    character_glossary: checkpoint.character_glossary.clone(),
                                    verified_nonverbal_ids: checkpoint
                                        .verified_nonverbal_ids
                                        .clone(),
                                },
                            });
                        }
                        if let Err(error) = save_audio_description_partial_checkpoint(
                            &checkpoint_target,
                            &checkpoint_job,
                            duration_sec,
                            checkpoint,
                            &checkpoint_layout,
                        ) {
                            crate::log_debug(&format!(
                                "Audio description: partial checkpoint save failed: {error}"
                            ));
                        } else {
                            crate::log_debug(&format!(
                                "Audio description: saved partial checkpoint after chunk {}/{} to {}",
                                checkpoint.completed_chunks,
                                checkpoint.total_chunks,
                                checkpoint_target.display()
                            ));
                        }
                    })),
                },
            )
        };

        // Compatibility attempts receive the latest completed prefix, including
        // progress made during this run. Never blindly reuse or reset an index
        // when a fallback changes chunk boundaries.
        let mut analysis_result = run_bridge_once(&bridge_request, chunk_mode);
        let mut try_mp4_fallback = false;

        if let Err(primary_error) = &analysis_result
            && chunk_mode != AudioDescriptionChunkMode::Mp4
            && (gemini_media_processing_failed(primary_error)
                || (chunk_mode == AudioDescriptionChunkMode::SmallMkv
                    && gemini_media_invalid_argument(primary_error)))
            && !cancel.load(Ordering::Relaxed)
        {
            crate::log_debug(&format!(
                "Audio description: video segment could not be processed; trying MP4 compatibility segments. error={primary_error}"
            ));
            if let Ok(mut callbacks) = callback_state.lock() {
                notify_status(
                    &mut callbacks,
                    "analysis_prepare",
                    "Gemini could not process the video segment. Retrying with MP4 compatibility segments...",
                );
            }
            try_mp4_fallback = true;
        }

        if let Err(primary_error) = &analysis_result
            && chunk_mode == AudioDescriptionChunkMode::Normal
            && !try_mp4_fallback
            && gemini_media_invalid_argument(primary_error)
            && !cancel.load(Ordering::Relaxed)
        {
            crate::log_debug(&format!(
                "Audio description: Gemini rejected the normal media request; activating smaller-MKV fallback only after failure. error={primary_error}"
            ));
            if let Ok(mut callbacks) = callback_state.lock() {
                notify_status(
                    &mut callbacks,
                    "analysis_prepare",
                    "Gemini rejected the current video segment. Retrying with smaller compatibility segments...",
                );
            }

            let fallback_dir = analysis_cache_dir.join("gemini_fallback_small_mkv");
            match prepare_gemini_compatibility_chunks(
                &job.input_path,
                duration_sec,
                &fallback_dir,
                job.audio_stream_index,
                &cancel,
                "mkv",
                false,
            ) {
                Ok(fallback_chunks) => {
                    let mut fallback_request = bridge_request.clone();
                    fallback_request.chunks = fallback_chunks;
                    analysis_result =
                        run_bridge_once(&fallback_request, AudioDescriptionChunkMode::SmallMkv);
                    if let Err(fallback_error) = &analysis_result
                        && (gemini_media_invalid_argument(fallback_error)
                            || gemini_media_processing_failed(fallback_error))
                        && !cancel.load(Ordering::Relaxed)
                    {
                        crate::log_debug(&format!(
                            "Audio description: smaller-MKV Gemini fallback was also rejected; MP4 fallback is now eligible. error={fallback_error}"
                        ));
                        try_mp4_fallback = true;
                    }
                }
                Err(error) => {
                    crate::log_debug(&format!(
                        "Audio description: smaller-MKV fallback preparation failed; MP4 fallback is now eligible. error={error}"
                    ));
                    try_mp4_fallback = true;
                }
            }
        }

        if try_mp4_fallback && !cancel.load(Ordering::Relaxed) {
            if let Ok(mut callbacks) = callback_state.lock() {
                notify_status(
                    &mut callbacks,
                    "analysis_prepare",
                    "Gemini could not use the current video segment. Retrying with MP4 compatibility segments...",
                );
            }
            let fallback_dir = analysis_cache_dir.join("gemini_fallback_mp4");
            match prepare_gemini_compatibility_chunks(
                &job.input_path,
                duration_sec,
                &fallback_dir,
                job.audio_stream_index,
                &cancel,
                "mp4",
                true,
            )
            .or_else(|mp4_error| {
                // Recode only after Gemini rejection and both MP4 remux attempts
                // (with audio and video-only) have failed at the container header.
                if cancel.load(Ordering::Relaxed)
                    || audio_description_source_is_recoded(&job.input_path)
                    || !mp4_error.contains("FFmpeg: failed to write segment header:")
                {
                    return Err(mp4_error);
                }
                crate::log_debug(&format!(
                    "Audio description: MP4 remux is incompatible with the source codec; trying the internal MPEG-4/AAC recode as a final fallback. error={mp4_error}"
                ));
                if let Ok(mut callbacks) = callback_state.lock() {
                    notify_status(
                        &mut callbacks,
                        "analysis_prepare",
                        "The video codec is incompatible with MP4. Creating a normalized copy before retrying analysis...",
                    );
                }
                let recovery = (|| {
                    let recoded_path = recode_audio_description_source_for_invalid_timeline(
                        &job.input_path,
                        job.audio_stream_index,
                        &cancel,
                    )?;
                    prepare_gemini_compatibility_chunks(
                        &recoded_path,
                        duration_sec,
                        &fallback_dir,
                        None,
                        &cancel,
                        "mp4",
                        true,
                    )
                })();
                recovery.map_err(|error| {
                    if error == "cancelled" {
                        error
                    } else {
                        format!("{mp4_error}\nInternal MPEG-4/AAC recode fallback failed: {error}")
                    }
                })
            }) {
                Ok(fallback_chunks) => {
                    crate::log_debug(
                        "Audio description: retrying analysis with prepared MP4 compatibility segments.",
                    );
                    let mut fallback_request = bridge_request.clone();
                    fallback_request.chunks = fallback_chunks;
                    analysis_result =
                        run_bridge_once(&fallback_request, AudioDescriptionChunkMode::Mp4);
                }
                Err(mp4_error) => {
                    crate::log_debug(&format!(
                        "Audio description: MP4 compatibility fallback preparation failed: {mp4_error}"
                    ));
                    let combined_error = match &analysis_result {
                        Err(previous_error) => Some(format!(
                            "{previous_error}\nGemini MP4 compatibility fallback could not be prepared: {mp4_error}"
                        )),
                        Ok(_) => None,
                    };
                    if let Some(combined_error) = combined_error {
                        analysis_result = Err(combined_error);
                    }
                }
            }
        }

        analysis_result
    };
    crate::log_if_err!(
        fs::remove_dir_all(&analysis_cache_dir),
        "Audio description cleanup operation failed"
    );
    let analysis = analysis_result?;
    if job.allow_dialogue_overlap && !analysis.allow_dialogue_overlap {
        return Err("The audio-description bridge must be updated to support descriptions during dialogue and commentary.".to_string());
    }
    let mut callbacks = Arc::try_unwrap(callback_state)
        .map_err(|_| "Audio description: callback state still in use".to_string())?
        .into_inner()
        .map_err(|_| "Audio description: callback state poisoned".to_string())?;
    let mut effective_job = job.clone();
    if !analysis.gemini_model.trim().is_empty() {
        effective_job.gemini_model = analysis.gemini_model.trim().to_string();
    }

    if analysis.descriptions.is_empty() && analysis.deferred_descriptions.is_empty() {
        return Err("Audio description: Gemini returned no descriptions".to_string());
    }
    notify_status(
        &mut callbacks,
        "tts",
        "Synthesizing descriptions with the selected Sonarpad voice...",
    );
    let cache_dir = temporary_job_dir()?;
    let tasks = analysis
        .descriptions
        .iter()
        .enumerate()
        .map(|(index, description)| AudioDescriptionSynthesisTask {
            tts_rate_override: None,
            synthesis_index: index,
            original_index: index,
            text: description.text.clone(),
            desired_start_sec: description.start_sec,
            visual_start_sec: description
                .visual_start_sec
                .unwrap_or(description.start_sec),
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            mandatory: description.mandatory,
            slot_start_sec: description.slot_start_sec,
            slot_end_sec: description.slot_end_sec,
        })
        .collect::<Vec<_>>();
    let synthesis_result = synthesize_description_tasks_parallel(
        &tasks,
        job,
        &cache_dir,
        cancel.clone(),
        |completed, total| {
            let pct = 55 + (completed as u32).saturating_mul(25) / total.max(1) as u32;
            notify_progress(&mut callbacks, pct);
        },
    );
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    let synthesized = synthesis_result?;

    notify_status(
        &mut callbacks,
        "schedule",
        "Checking the real TTS duration against Pyannote silences...",
    );
    let (mut scheduled, mut dropped_descriptions) = schedule_synthesized_descriptions(
        &synthesized,
        &analysis.protected_intervals,
        analysis.duration_sec,
        job.allow_extended_pauses,
    );

    retry_dropped_descriptions_at_native_rate(
        &synthesized,
        &analysis.protected_intervals,
        analysis.duration_sec,
        job,
        &cancel,
        &mut scheduled,
        &mut dropped_descriptions,
    )?;
    dropped_descriptions.extend(retry_deferred_descriptions_with_exact_tts(
        &analysis.deferred_descriptions,
        analysis.descriptions.len(),
        &analysis.protected_intervals,
        analysis.duration_sec,
        job,
        &cancel,
        &mut scheduled,
    )?);
    let dropped_after_tts = dropped_descriptions.len();
    if scheduled.is_empty() {
        return Err(
            "Audio description: no synthesized description can be placed safely between dialogue"
                .to_string(),
        );
    }
    let normal_descriptions = scheduled
        .iter()
        .filter(|description| !description.extended_pause)
        .count();
    let extended_pauses = scheduled
        .iter()
        .filter(|description| description.extended_pause)
        .count();
    let mix_cues: Vec<AudioDescriptionMixCue> = scheduled
        .iter()
        .map(|description| AudioDescriptionMixCue {
            start_sec: description.start_sec,
            samples: description.samples.clone(),
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: description.extended_pause,
        })
        .collect();

    notify_status(
        &mut callbacks,
        "export",
        if job.create_video_output {
            "Applying ducking and creating the audio-described video without re-encoding the video stream..."
        } else {
            "Applying ducking and exporting MP3 with Sonarpad's Rust FFmpeg libraries..."
        },
    );
    let export_options = AudioDescriptionExportOptions {
        // Ducking is a Sonarpad export policy, not a worker setting.
        ducking_db: AUDIO_DESCRIPTION_DUCKING_DB,
        fade_ms: AUDIO_DESCRIPTION_FADE_MS,
        bitrate_kbps: normalize_audio_description_bitrate(job.output_bitrate_kbps),
        cancel: cancel.clone(),
        source_volume: job.source_volume,
    };
    let export_target = if job.save_project {
        temporary_sibling_path(&job.output_path, "new")
    } else {
        job.output_path.clone()
    };
    let mut export_progress = |pct: u32| {
        notify_progress(&mut callbacks, 80 + pct.saturating_mul(20) / 100);
    };
    let export_result = match export_audio_description_output_with_video_fallback(
        &job.input_path,
        &export_target,
        job.audio_stream_index,
        &mix_cues,
        &export_options,
        job.create_video_output,
        Some(&mut export_progress),
    ) {
        Ok(result) => result,
        Err(error) => {
            if export_target.exists() {
                crate::log_if_err!(
                    fs::remove_file(&export_target),
                    "Audio description cleanup operation failed"
                );
            }
            return Err(error);
        }
    };
    let exported_target = export_result.output_path;
    let final_output_path = if job.save_project {
        if export_result.used_mkv_fallback {
            audio_description_mkv_fallback_path(&job.output_path)
        } else {
            job.output_path.clone()
        }
    } else {
        exported_target.clone()
    };
    let output_metadata = fs::metadata(&exported_target).map_err(|error| {
        format!("Audio description: exported output validation failed: {error}")
    })?;
    if output_metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(&exported_target),
            "Audio description cleanup operation failed"
        );
        return Err("Audio description: exported output is empty".to_string());
    }

    let mut project_path = None;
    let project_warning = None;
    if job.save_project {
        notify_status(
            &mut callbacks,
            "project",
            "Saving the descriptions actually inserted in the exported output...",
        );
        let path = audio_description_project_path(&final_output_path);
        let temporary_project = temporary_sibling_path(&path, "new");
        let calculated_output_duration = analysis.duration_sec
            + scheduled
                .iter()
                .filter(|description| description.extended_pause)
                .map(scheduled_duration_sec)
                .sum::<f64>();
        let output_duration_sec = crate::ffmpeg_export::media_duration_seconds(&exported_target)
            .unwrap_or(calculated_output_duration);
        let mut project_job = effective_job.clone();
        project_job.output_path = final_output_path.clone();
        let project = build_audio_description_project(
            &project_job,
            analysis.duration_sec,
            output_duration_sec,
            &analysis.protected_intervals,
            &scheduled,
            &dropped_descriptions,
        );
        if let Err(error) = save_audio_description_project(&temporary_project, &project) {
            crate::log_if_err!(
                fs::remove_file(&exported_target),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
        if let Err(error) = commit_audio_description_pair(
            &exported_target,
            &final_output_path,
            &temporary_project,
            &path,
        ) {
            crate::log_if_err!(
                fs::remove_file(&exported_target),
                "Audio description cleanup operation failed"
            );
            crate::log_if_err!(
                fs::remove_file(&temporary_project),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
        project_path = Some(path);
    }

    let (character_catalog_path, character_catalog_warning) =
        if let Some(catalog) = job.character_catalog.as_ref() {
            match save_audio_description_character_catalog(catalog, &analysis.character_glossary) {
                Ok(()) => (
                    (!catalog.path.as_os_str().is_empty()).then(|| catalog.path.clone()),
                    None,
                ),
                Err(error) => (None, Some(error)),
            }
        } else {
            (None, None)
        };

    notify_progress(&mut callbacks, 100);
    notify_status(
        &mut callbacks,
        "complete",
        if job.create_video_output {
            "Audio-described video export complete."
        } else {
            "Audio-description MP3 export complete."
        },
    );
    if checkpoint_path.exists() {
        crate::log_if_err!(
            fs::remove_file(&checkpoint_path),
            "Audio description: remove completed partial checkpoint failed"
        );
    }
    Ok(AudioDescriptionOutcome {
        output_path: final_output_path,
        project_path,
        project_warning,
        character_catalog_path,
        character_catalog_warning,
        generated_descriptions: analysis.descriptions.len() + analysis.deferred_descriptions.len(),
        normal_descriptions,
        extended_pauses,
        dropped_after_tts,
    })
}

fn schedule_synthesized_descriptions_allow_dialogue_overlap(
    descriptions: &[SynthesizedDescription],
    duration_sec: f64,
) -> (Vec<ScheduledDescription>, Vec<DroppedDescription>) {
    let mut ordered = descriptions.to_vec();
    ordered.sort_by(|left, right| left.visual_start_sec.total_cmp(&right.visual_start_sec));
    let mut scheduled = Vec::new();
    let mut dropped = Vec::new();
    let mut cursor = 0.0_f64;

    for description in ordered {
        let frames = description.samples.len() / description.channels.max(1) as usize;
        let required = frames as f64 / description.sample_rate.max(1) as f64;
        let visual_start = description.visual_start_sec.max(0.0).min(duration_sec);
        if required <= 0.0 || required > duration_sec.max(0.001) {
            dropped.push(DroppedDescription {
                original_index: description.original_index,
                text: description.text,
                desired_start_sec: visual_start,
                tts_duration_sec: required,
            });
            continue;
        }

        let latest_start = (duration_sec - required).max(0.0);
        let start = visual_start.min(latest_start).max(cursor);
        if start > latest_start + f64::EPSILON
            || (start - visual_start).abs() > MAX_SHIFT_SEC + f64::EPSILON
        {
            dropped.push(DroppedDescription {
                original_index: description.original_index,
                text: description.text,
                desired_start_sec: visual_start,
                tts_duration_sec: required,
            });
            continue;
        }

        cursor = start + required.max(0.001);
        scheduled.push(ScheduledDescription {
            tts_rate_override: description.tts_rate_override,
            original_index: description.original_index,
            text: description.text,
            desired_start_sec: visual_start,
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            start_sec: start,
            samples: description.samples,
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: false,
        });
    }

    (scheduled, dropped)
}

/// Final, explicit fallback used only after the normal analysis and the isolated
/// brief-description retry have both produced no safely placeable descriptions.
/// It deliberately does not alter `create_audio_description`: it reuses the raw
/// Gemini descriptions already saved in the last partial checkpoint, synthesizes
/// them, and mixes them at their visual timestamps while allowing dialogue overlap.
pub fn create_audio_description_dialogue_overlap_fallback(
    job: &AudioDescriptionJob,
    cancel: Arc<AtomicBool>,
    mut callbacks: AudioDescriptionCallbacks,
) -> Result<AudioDescriptionOutcome, String> {
    let _power_awake = crate::power_awake::acquire("audio-description-ai");
    validate_job(job)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }

    let checkpoint_path = audio_description_partial_checkpoint_path(&job.output_path);
    let checkpoint =
        load_audio_description_partial_checkpoint(&checkpoint_path).map_err(|error| {
            crate::log_debug(&format!(
                "Audio description: final dialogue-overlap fallback checkpoint unavailable: {error}"
            ));
            "Audio description: final overlap fallback has no generated descriptions to reuse"
                .to_string()
        })?;
    if checkpoint.descriptions.is_empty() {
        return Err(
            "Audio description: final overlap fallback has no generated descriptions to reuse"
                .to_string(),
        );
    }

    crate::log_debug(&format!(
        "Audio description: isolated final dialogue-overlap fallback starting from checkpoint={} raw_descriptions={}",
        checkpoint_path.display(),
        checkpoint.descriptions.len()
    ));
    notify_status(
        &mut callbacks,
        "tts",
        "Synthesizing the brief descriptions for the final dialogue-overlap fallback...",
    );
    notify_progress(&mut callbacks, 55);

    let tasks = checkpoint
        .descriptions
        .iter()
        .enumerate()
        .map(|(index, description)| AudioDescriptionSynthesisTask {
            tts_rate_override: None,
            synthesis_index: index,
            original_index: index,
            text: description.text.clone(),
            desired_start_sec: description.start_sec,
            visual_start_sec: description
                .visual_start_sec
                .unwrap_or(description.start_sec),
            visual_evidence_time_sec: description.visual_evidence_time_sec,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
        })
        .collect::<Vec<_>>();

    let cache_dir = temporary_job_dir()?;
    let synthesis_result = synthesize_description_tasks_parallel(
        &tasks,
        job,
        &cache_dir,
        cancel.clone(),
        |completed, total| {
            let pct = 55 + (completed as u32).saturating_mul(25) / total.max(1) as u32;
            notify_progress(&mut callbacks, pct);
        },
    );
    crate::log_if_err!(
        fs::remove_dir_all(&cache_dir),
        "Audio description cleanup operation failed"
    );
    let synthesized = synthesis_result?;

    let (scheduled, dropped_descriptions) =
        schedule_synthesized_descriptions_allow_dialogue_overlap(
            &synthesized,
            checkpoint.source_duration_sec,
        );
    if scheduled.is_empty() {
        return Err(
            "Audio description: final overlap fallback has no generated descriptions to reuse"
                .to_string(),
        );
    }

    crate::log_debug(&format!(
        "Audio description: isolated final dialogue-overlap fallback scheduled={} dropped={} (silence constraints intentionally bypassed after explicit user consent)",
        scheduled.len(),
        dropped_descriptions.len()
    ));

    let mix_cues = scheduled
        .iter()
        .map(|description| AudioDescriptionMixCue {
            start_sec: description.start_sec,
            samples: description.samples.clone(),
            sample_rate: description.sample_rate,
            channels: description.channels,
            extended_pause: false,
        })
        .collect::<Vec<_>>();

    notify_status(
        &mut callbacks,
        "export",
        if job.create_video_output {
            "Applying ducking and creating the final audio-described video fallback..."
        } else {
            "Applying ducking and exporting the final audio-description fallback..."
        },
    );
    let export_options = AudioDescriptionExportOptions {
        ducking_db: AUDIO_DESCRIPTION_DUCKING_DB,
        fade_ms: AUDIO_DESCRIPTION_FADE_MS,
        bitrate_kbps: normalize_audio_description_bitrate(job.output_bitrate_kbps),
        cancel: cancel.clone(),
        source_volume: job.source_volume,
    };
    let export_target = if job.save_project {
        temporary_sibling_path(&job.output_path, "new")
    } else {
        job.output_path.clone()
    };
    let mut export_progress = |pct: u32| {
        notify_progress(&mut callbacks, 80 + pct.saturating_mul(20) / 100);
    };
    let export_result = match export_audio_description_output_with_video_fallback(
        &job.input_path,
        &export_target,
        job.audio_stream_index,
        &mix_cues,
        &export_options,
        job.create_video_output,
        Some(&mut export_progress),
    ) {
        Ok(result) => result,
        Err(error) => {
            if export_target.exists() {
                crate::log_if_err!(
                    fs::remove_file(&export_target),
                    "Audio description cleanup operation failed"
                );
            }
            return Err(error);
        }
    };
    let exported_target = export_result.output_path;
    let final_output_path = if job.save_project {
        if export_result.used_mkv_fallback {
            audio_description_mkv_fallback_path(&job.output_path)
        } else {
            job.output_path.clone()
        }
    } else {
        exported_target.clone()
    };
    let output_metadata = fs::metadata(&exported_target).map_err(|error| {
        format!("Audio description: exported overlap fallback validation failed: {error}")
    })?;
    if output_metadata.len() == 0 {
        crate::log_if_err!(
            fs::remove_file(&exported_target),
            "Audio description cleanup operation failed"
        );
        return Err("Audio description: exported overlap fallback is empty".to_string());
    }

    let mut project_path = None;
    if job.save_project {
        notify_status(
            &mut callbacks,
            "project",
            "Saving the descriptions inserted by the final dialogue-overlap fallback...",
        );
        let path = audio_description_project_path(&final_output_path);
        let temporary_project = temporary_sibling_path(&path, "new");
        let output_duration_sec = crate::ffmpeg_export::media_duration_seconds(&exported_target)
            .unwrap_or(checkpoint.source_duration_sec);
        let mut project_job = job.clone();
        project_job.output_path = final_output_path.clone();
        let project = build_audio_description_project(
            &project_job,
            checkpoint.source_duration_sec,
            output_duration_sec,
            &[],
            &scheduled,
            &dropped_descriptions,
        );
        if let Err(error) = save_audio_description_project(&temporary_project, &project) {
            crate::log_if_err!(
                fs::remove_file(&exported_target),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
        if let Err(error) = commit_audio_description_pair(
            &exported_target,
            &final_output_path,
            &temporary_project,
            &path,
        ) {
            crate::log_if_err!(
                fs::remove_file(&exported_target),
                "Audio description cleanup operation failed"
            );
            crate::log_if_err!(
                fs::remove_file(&temporary_project),
                "Audio description cleanup operation failed"
            );
            return Err(error);
        }
        project_path = Some(path);
    }

    let (character_catalog_path, character_catalog_warning) = if let Some(catalog) =
        job.character_catalog.as_ref()
    {
        match save_audio_description_character_catalog(catalog, &checkpoint.character_glossary) {
            Ok(()) => (
                (!catalog.path.as_os_str().is_empty()).then(|| catalog.path.clone()),
                None,
            ),
            Err(error) => (None, Some(error)),
        }
    } else {
        (None, None)
    };

    notify_progress(&mut callbacks, 100);
    notify_status(
        &mut callbacks,
        "complete",
        if job.create_video_output {
            "Final dialogue-overlap audio-described video export complete."
        } else {
            "Final dialogue-overlap audio-description export complete."
        },
    );
    if checkpoint_path.exists() {
        crate::log_if_err!(
            fs::remove_file(&checkpoint_path),
            "Audio description: remove completed overlap-fallback checkpoint failed"
        );
    }

    Ok(AudioDescriptionOutcome {
        output_path: final_output_path,
        project_path,
        project_warning: None,
        character_catalog_path,
        character_catalog_warning,
        generated_descriptions: checkpoint.descriptions.len(),
        normal_descriptions: scheduled.len(),
        extended_pauses: 0,
        dropped_after_tts: dropped_descriptions.len(),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires Libra in the isolated test profile"]
    fn libra_description_synthesizes_non_silent_pcm() {
        let mut job = super::audio_description_preview_job(
            Default::default(),
            super::Language::Italian,
            &Default::default(),
        );
        job.tts_engine = super::TtsEngine::Libra;
        job.tts_voice = "Sam".into();
        let cache = tempfile::tempdir().unwrap();
        let (pcm, rate, channels) = super::synthesize_description(
            "Una donna guarda dalla finestra.",
            1,
            &job,
            cache.path(),
            Default::default(),
        )
        .unwrap();
        assert!(pcm.len() > rate as usize * channels as usize / 2);
        assert!(pcm.iter().any(|sample| sample.abs() > 0.02));
    }
    fn reanalysis_test_project() -> super::AudioDescriptionProject {
        let job = super::audio_description_preview_job(
            std::path::PathBuf::new(),
            super::Language::Italian,
            &crate::settings::AppSettings::default(),
        );
        super::build_audio_description_project(&job, 100.0, 100.0, &[], &[], &[])
    }

    fn reanalysis_test_description(
        id: usize,
        start: f64,
        duration: f64,
    ) -> super::AudioDescriptionProjectDescription {
        super::AudioDescriptionProjectDescription {
            id,
            text: format!("Description {id}"),
            original_text: format!("Description {id}"),
            rendered_text: format!("Description {id}"),
            modified: false,
            tts_rate_override: None,
            gemini_start_sec: start,
            visual_evidence_time_sec: Some(start),
            source_start_sec: start,
            output_start_sec: start,
            output_end_sec: start + duration,
            tts_duration_sec: duration,
            extended_pause: false,
            extended_pause_duration_sec: 0.0,
            duck_start_sec: None,
            duck_end_sec: None,
        }
    }

    #[test]
    #[ignore = "requires a sample that Matroska rejects via SONARPAD_HEADER_RECOVERY_INPUT"]
    fn real_chunk_header_recovery() {
        let input =
            std::path::PathBuf::from(std::env::var_os("SONARPAD_HEADER_RECOVERY_INPUT").unwrap());
        let cache = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&cache).unwrap();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let duration = crate::ffmpeg_export::media_duration_seconds(&input).unwrap();
        // Explicit stream selection exercises segmentation even with a short fixture.
        let error =
            super::prepare_gemini_chunks(&input, duration, &cache, Some(0), &cancel).unwrap_err();
        assert!(super::both_chunk_headers_invalid(&error), "{error}");
        let chunks = super::prepare_gemini_chunks_with_header_recovery(
            &input,
            duration,
            &cache,
            Some(0),
            &cancel,
        )
        .unwrap();
        assert!(!chunks.is_empty());
        assert!((chunks.last().unwrap().end_sec - duration).abs() < 0.1);
        for chunk in chunks {
            assert!(
                crate::ffmpeg_source::has_real_video_stream(std::path::Path::new(&chunk.path))
                    .unwrap()
            );
        }
        std::fs::remove_dir_all(cache).unwrap();
    }

    #[test]
    fn chunk_header_recovery_only_after_both_mux_attempts_fail() {
        let header = "FFmpeg: failed to write segment header: Invalid argument (-22)";
        let primary = format!("Audio description: FFmpeg chunk preparation failed: {header}");
        assert!(super::both_chunk_headers_invalid(&format!(
            "{primary}; video-only fallback failed: {header}"
        )));
        assert!(!super::both_chunk_headers_invalid(&primary));
        assert!(!super::both_chunk_headers_invalid(&format!(
            "{primary}; video-only fallback failed: cancelled"
        )));
        assert!(!super::both_chunk_headers_invalid(
            "Audio description: invalid Gemini chunk timeline"
        ));
    }

    #[test]
    fn reanalysis_adds_missing_cues_without_moving_existing_ones()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut project = reanalysis_test_project();
        // Reproduce a segment with five existing cues and twelve fresh cues.
        project.descriptions = (0..5)
            .map(|id| reanalysis_test_description(id, 40.0 + id as f64 * 3.0, 1.0))
            .collect();
        let before = serde_json::to_value(&project.descriptions)?;
        let mut fresh = (0..7)
            .map(|id| reanalysis_test_description(id, id as f64 * 3.0, 1.0))
            .collect::<Vec<_>>();
        fresh.extend(
            (0..5).map(|id| reanalysis_test_description(id + 7, 30.0 + id as f64 * 3.0, 1.0)),
        );
        fresh[0].tts_rate_override = Some(10);
        let used = (7..12).collect();
        let ids = super::insert_additional_reanalyzed_descriptions(
            &mut project,
            &fresh,
            &used,
            10.0,
            60.0,
            1.0,
        )?;
        assert_eq!(ids.len(), 7);
        assert_eq!(project.descriptions.len(), 12);
        assert_eq!(serde_json::to_value(&project.descriptions[..5])?, before);
        assert_eq!(project.descriptions[5].source_start_sec, 10.0);
        assert_eq!(project.descriptions[5].visual_evidence_time_sec, Some(10.0));
        assert_eq!(project.descriptions[5].tts_rate_override, Some(10));
        assert_eq!(
            project
                .descriptions
                .iter()
                .map(|d| d.id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            12
        );
        Ok(())
    }

    #[test]
    fn reanalysis_new_cues_respect_saved_dialogue_and_occupied_gaps()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut project = reanalysis_test_project();
        project.protected_intervals = vec![super::AudioDescriptionProjectInterval {
            start_sec: 10.0,
            end_sec: 30.0,
        }];
        project.descriptions = vec![reanalysis_test_description(12, 30.0, 10.0)];
        let before = serde_json::to_value(&project)?;
        let fresh = vec![
            reanalysis_test_description(0, 5.0, 1.0),
            reanalysis_test_description(1, 25.0, 6.0),
            reanalysis_test_description(2, 29.0, 12.0),
        ];
        let ids = super::insert_additional_reanalyzed_descriptions(
            &mut project,
            &fresh,
            &std::collections::HashSet::new(),
            10.0,
            40.0,
            1.0,
        )?;
        assert!(ids.is_empty());
        assert_eq!(serde_json::to_value(&project)?, before);
        Ok(())
    }

    #[test]
    fn reanalysis_new_cues_use_real_duration_and_reserve_each_insertion()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut project = reanalysis_test_project();
        let fresh = vec![
            reanalysis_test_description(0, 0.0, 2.0),
            reanalysis_test_description(1, 0.0, 2.0),
            reanalysis_test_description(2, 0.0, 2.0),
        ];
        let ids = super::insert_additional_reanalyzed_descriptions(
            &mut project,
            &fresh,
            &std::collections::HashSet::new(),
            10.0,
            15.0,
            1.0,
        )?;
        assert_eq!(ids.len(), 2);
        assert_eq!(project.descriptions[0].source_start_sec, 10.0);
        assert_eq!(project.descriptions[1].source_start_sec, 12.0);
        assert!(
            project
                .descriptions
                .iter()
                .all(|d| d.source_start_sec + d.tts_duration_sec <= 15.0)
        );
        Ok(())
    }

    fn native_rate_test_cue(duration_ms: usize) -> super::SynthesizedDescription {
        super::SynthesizedDescription {
            tts_rate_override: None,
            original_index: 10,
            text: "L'uomo calvo colpisce l'aggressore facendolo cadere.".into(),
            desired_start_sec: 1.0,
            visual_start_sec: 1.0,
            visual_evidence_time_sec: None,
            mandatory: true,
            slot_start_sec: Some(1.0),
            slot_end_sec: Some(4.0),
            samples: std::sync::Arc::from(vec![0.2; duration_ms]),
            sample_rate: 1000,
            channels: 1,
        }
    }

    fn deferred_test_candidate(start: f64) -> super::BridgeDescription {
        serde_json::from_value(serde_json::json!({
            "start_sec": start, "end_sec": start + 8.0, "text": "Goku saluta.",
            "visual_start_sec": start, "visual_evidence_time_sec": start + 1.0,
        }))
        .unwrap()
    }

    #[test]
    fn deferred_tts_fallback_preserves_normal_cues_and_reuses_native_rates() -> Result<(), String> {
        for (normal_ms, retry_ms, expected_rate) in [
            (1900, 0, Some(0)),
            (2200, 1990, Some(10)),
            (2300, 1990, Some(15)),
            (2400, 0, None),
            (2200, 2100, None),
        ] {
            let protected = [
                super::BridgeInterval {
                    start_sec: 0.0,
                    end_sec: 1.0,
                },
                super::BridgeInterval {
                    start_sec: 4.0,
                    end_sec: 20.0,
                },
            ];
            let normal = native_rate_test_cue(1000);
            let (mut scheduled, _) =
                super::schedule_synthesized_descriptions(&[normal], &protected, 20.0, false);
            let original = scheduled[0].clone();
            let mut calls = Vec::new();
            let rejected = super::recover_deferred_descriptions(
                None,
                &[deferred_test_candidate(2.0)],
                100,
                &protected,
                20.0,
                0,
                &mut scheduled,
                |_, index, rate| {
                    assert_eq!(index, 100);
                    calls.push(rate);
                    Ok((
                        std::sync::Arc::from(vec![
                            0.2;
                            if rate == 0 { normal_ms } else { retry_ms }
                        ]),
                        1000,
                        1,
                    ))
                },
            )?;
            let unchanged = scheduled
                .iter()
                .find(|cue| cue.original_index == original.original_index)
                .unwrap();
            assert_eq!(unchanged.start_sec, original.start_sec);
            assert_eq!(unchanged.samples, original.samples);
            assert_eq!(unchanged.tts_rate_override, original.tts_rate_override);
            if let Some(rate) = expected_rate {
                assert_eq!(scheduled.len(), 2);
                assert!(rejected.is_empty());
                let recovered = scheduled
                    .iter()
                    .find(|cue| cue.original_index == 100)
                    .unwrap();
                assert_eq!(recovered.tts_rate_override.unwrap_or(0), rate);
                assert!(recovered.start_sec >= 2.0);
                assert!(recovered.start_sec + super::scheduled_duration_sec(recovered) <= 4.0);
                assert_eq!(recovered.visual_evidence_time_sec, Some(3.0));
                let job = super::audio_description_preview_job(
                    std::path::PathBuf::new(),
                    super::Language::Italian,
                    &crate::settings::AppSettings::default(),
                );
                let project = super::build_audio_description_project(
                    &job, 20.0, 20.0, &protected, &scheduled, &rejected,
                );
                let restored: super::AudioDescriptionProject =
                    serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
                assert_eq!(
                    restored
                        .descriptions
                        .iter()
                        .find(|cue| cue.id == 100)
                        .unwrap()
                        .tts_rate_override,
                    recovered.tts_rate_override
                );
            } else {
                assert_eq!(scheduled.len(), 1);
                assert_eq!(rejected.len(), 1);
            }
            assert_eq!(calls[0], 0);
            assert!(calls.len() <= 4);
            assert!(calls.iter().all(|rate| [0, 10, 15, 20].contains(rate)));
        }
        Ok(())
    }

    #[test]
    fn deferred_tts_fallback_skips_missing_nearby_space_and_keeps_new_cues_separate()
    -> Result<(), String> {
        let protected = [super::BridgeInterval {
            start_sec: 3.0,
            end_sec: 30.0,
        }];
        let mut scheduled = Vec::new();
        let mut calls = 0;
        let rejected = super::recover_deferred_descriptions(
            None,
            &[
                deferred_test_candidate(1.0),
                deferred_test_candidate(1.5),
                deferred_test_candidate(20.0),
            ],
            100,
            &protected,
            30.0,
            0,
            &mut scheduled,
            |_, _, _| {
                calls += 1;
                Ok((std::sync::Arc::from(vec![0.2; 2000]), 1000, 1))
            },
        )?;
        assert_eq!(calls, 2); // Far-away cue is never synthesized.
        assert_eq!(scheduled.len(), 1);
        assert_eq!(rejected.len(), 1);
        Ok(())
    }

    #[test]
    fn deferred_tts_fallback_handles_errors_cancellation_and_empty_legacy_results() {
        let legacy: crate::tools::audio_description_bridge::AudioDescriptionBridgeResult =
            serde_json::from_str(r#"{"ok":true,"descriptions":[]}"#).unwrap();
        assert!(legacy.deferred_descriptions.is_empty());
        let mut scheduled = Vec::new();
        super::recover_deferred_descriptions(
            None,
            &[],
            0,
            &[],
            10.0,
            0,
            &mut scheduled,
            |_, _, _| panic!("empty fallback must not synthesize"),
        )
        .unwrap();
        let candidate = deferred_test_candidate(1.0);
        let result = super::recover_deferred_descriptions(
            None,
            std::slice::from_ref(&candidate),
            0,
            &[],
            10.0,
            0,
            &mut scheduled,
            |_, _, _| Err("temporary failure".into()),
        );
        assert!(result.is_ok());
        assert!(scheduled.is_empty());
        let result = super::recover_deferred_descriptions(
            None,
            &[candidate],
            0,
            &[],
            10.0,
            0,
            &mut scheduled,
            |_, _, _| Err("cancelled".into()),
        );
        assert_eq!(result.unwrap_err(), "cancelled");
    }

    #[test]
    #[ignore = "requires the Windows BASS runtime and an audio device"]
    fn gemini_audio_tempo_recovers_without_resynthesis_and_keeps_pitch() {
        crate::embedded_deps::extract_all().unwrap();
        let mut cue = native_rate_test_cue(3500);
        cue.sample_rate = 24000;
        cue.samples = (0..84000)
            .map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / 24000.0).sin()) * 0.3)
            .collect::<Vec<_>>()
            .into();
        let cues = [cue];
        let (mut scheduled, mut dropped) =
            super::schedule_synthesized_descriptions(&cues, &[], 5.0, false);
        assert_eq!(dropped.len(), 1);
        // An estimate that cannot fit even at +20% must not suppress actual rendering.
        dropped[0].tts_duration_sec = 3.7;
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let probe = crate::bass_output::accelerate_description_pcm(
            &cues[0].samples,
            24000,
            1,
            1.2,
            &cancel,
        )
        .unwrap();
        assert!(
            probe.len() < 72000,
            "tempo duration {}",
            probe.len() as f64 / 24000.0
        );
        super::recover_descriptions_with_native_rate(
            Some(&cancel),
            &cues,
            &[],
            5.0,
            0,
            &mut scheduled,
            &mut dropped,
            |_, _| panic!("Gemini must not regenerate faster"),
        )
        .unwrap();
        assert!(dropped.is_empty());
        assert_eq!(scheduled[0].tts_rate_override, Some(20));
        let samples = &scheduled[0].samples;
        let duration = samples.len() as f64 / 24000.0;
        assert!((duration - 3.5 / 1.2).abs() < 0.04, "{duration}");
        let middle = &samples[2400..samples.len() - 2400];
        let crossings = middle
            .windows(2)
            .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
            .count();
        let frequency = crossings as f64 * 24000.0 / middle.len() as f64;
        assert!(
            (frequency - 440.0).abs() < 3.0,
            "pitch changed: {frequency}"
        );
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(
            crate::bass_output::accelerate_description_pcm(
                &cues[0].samples,
                24000,
                1,
                1.2,
                &cancel
            )
            .unwrap_err(),
            "cancelled"
        );
        assert!(
            crate::bass_output::accelerate_description_pcm(
                &cues[0].samples,
                24000,
                1,
                1.3,
                &cancel
            )
            .is_err()
        );
    }

    #[test]
    fn native_rate_fallback_checks_actual_duration_up_to_twenty_percent()
    -> Result<(), Box<dyn std::error::Error>> {
        // Three seconds available: +10%, +15%, no possible recovery, and
        // a native voice whose real duration does not match the estimate.
        for (original_ms, actual_ms, expected_rate, accepted) in [
            (3200, 2900, Some(10), true),
            (3400, 2950, Some(15), true),
            (3500, 2900, Some(20), true),
            (3700, 2900, None, false),
            (3200, 3100, Some(10), false),
            (3200, 0, Some(10), false),
            (2900, 2900, None, true),
        ] {
            let cues = [native_rate_test_cue(original_ms)];
            let (mut scheduled, mut dropped) =
                super::schedule_synthesized_descriptions(&cues, &[], 5.0, false);
            let mut rates = Vec::new();
            super::recover_descriptions_with_native_rate(
                None,
                &cues,
                &[],
                5.0,
                0,
                &mut scheduled,
                &mut dropped,
                |_, rate| {
                    rates.push(rate);
                    Ok((std::sync::Arc::from(vec![0.2; actual_ms]), 1000, 1))
                },
            )?;
            assert_eq!(
                rates,
                if !accepted && expected_rate.is_some() {
                    vec![10, 15, 20]
                } else {
                    expected_rate.into_iter().collect::<Vec<_>>()
                }
            );
            assert_eq!(scheduled.len(), usize::from(accepted));
            assert_eq!(dropped.len(), usize::from(!accepted));
            if accepted {
                assert_eq!(scheduled[0].tts_rate_override, expected_rate);
                let job = super::audio_description_preview_job(
                    std::path::PathBuf::new(),
                    super::Language::Italian,
                    &crate::settings::AppSettings::default(),
                );
                let project = super::build_audio_description_project(
                    &job,
                    5.0,
                    5.0,
                    &[],
                    &scheduled,
                    &dropped,
                );
                let mut json = serde_json::to_value(&project)?;
                let restored: super::AudioDescriptionProject =
                    serde_json::from_value(json.clone())?;
                assert_eq!(restored.descriptions[0].tts_rate_override, expected_rate);
                json["descriptions"][0]
                    .as_object_mut()
                    .ok_or("description object missing")?
                    .remove("tts_rate_override");
                let legacy: super::AudioDescriptionProject = serde_json::from_value(json)?;
                assert_eq!(legacy.descriptions[0].tts_rate_override, None);
            }
        }
        Ok(())
    }

    #[test]
    fn native_rate_fallback_stops_at_twenty_percent_when_audio_is_still_too_long() {
        let cues = [native_rate_test_cue(3500)];
        let (mut scheduled, mut dropped) =
            super::schedule_synthesized_descriptions(&cues, &[], 5.0, false);
        let mut rates = Vec::new();
        super::recover_descriptions_with_native_rate(
            None,
            &cues,
            &[],
            5.0,
            0,
            &mut scheduled,
            &mut dropped,
            |_, rate| {
                rates.push(rate);
                let actual_ms = if rate <= 20 { 3060 } else { 2900 };
                Ok((std::sync::Arc::from(vec![0.2; actual_ms]), 1000, 1))
            },
        )
        .unwrap();
        assert_eq!(rates, vec![20]);
        assert_eq!(dropped.len(), 1);
        assert!(scheduled.is_empty());
    }

    #[test]
    fn native_rate_fallback_preserves_reserved_audio_and_never_stacks_rates()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut cues = vec![native_rate_test_cue(3200), native_rate_test_cue(1000)];
        cues[1].original_index = 11;
        let (mut scheduled, mut dropped) =
            super::schedule_synthesized_descriptions(&cues, &[], 5.0, false);
        assert_eq!(scheduled.len(), 1);
        let accepted_samples = scheduled[0].samples.clone();
        super::recover_descriptions_with_native_rate(
            None,
            &cues,
            &[],
            5.0,
            0,
            &mut scheduled,
            &mut dropped,
            |_, _| panic!("occupied slot must not trigger synthesis"),
        )?;
        assert!(std::sync::Arc::ptr_eq(
            &accepted_samples,
            &scheduled[0].samples
        ));
        cues[0].tts_rate_override = Some(10);
        scheduled.clear();
        super::recover_descriptions_with_native_rate(
            None,
            &cues,
            &[],
            5.0,
            0,
            &mut scheduled,
            &mut dropped,
            |_, _| panic!("saved acceleration must not be compounded"),
        )?;
        assert_eq!(dropped.len(), 1);
        Ok(())
    }

    #[test]
    fn native_rate_fallback_handles_failure_and_cancellation() {
        for error in ["voice unavailable", "cancelled"] {
            let cues = [native_rate_test_cue(3200)];
            let (mut scheduled, mut dropped) =
                super::schedule_synthesized_descriptions(&cues, &[], 5.0, false);
            let result = super::recover_descriptions_with_native_rate(
                None,
                &cues,
                &[],
                5.0,
                0,
                &mut scheduled,
                &mut dropped,
                |_, _| Err(error.into()),
            );
            assert_eq!(result.is_err(), error == "cancelled");
            assert!(scheduled.is_empty());
            assert_eq!(dropped.len(), 1);
        }
    }

    #[test]
    #[ignore = "live Edge synthesis; requires network and Sonarpad media libraries"]
    fn native_rate_live_isabella_rejected_phrase() -> Result<(), Box<dyn std::error::Error>> {
        let mut job = super::audio_description_preview_job(
            std::path::PathBuf::new(),
            super::Language::Italian,
            &crate::settings::AppSettings::default(),
        );
        job.tts_engine = super::TtsEngine::Edge;
        job.tts_voice = "it-IT-IsabellaNeural".into();
        job.tts_rate = 0;
        job.tts_pitch = 0;
        job.tts_volume = 100;
        let folder = super::temporary_job_dir()?;
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut cue = native_rate_test_cue(3143);
        cue.desired_start_sec = 314.1569375;
        cue.visual_start_sec = cue.desired_start_sec;
        cue.slot_start_sec = Some(313.9338125);
        cue.slot_end_sec = Some(316.96625);
        let result = (|| -> Result<(), String> {
            let (samples, sample_rate, channels) =
                super::synthesize_description(&cue.text, 0, &job, &folder, cancel.clone())?;
            cue.samples = samples;
            cue.sample_rate = sample_rate;
            cue.channels = channels;
            let duration = cue.samples.len() as f64 / sample_rate as f64 / channels as f64;
            eprintln!("Native Isabella baseline: {duration:.6}s; available: 3.0324375s");
            let cues = [cue];
            let (mut scheduled, mut dropped) =
                super::schedule_synthesized_descriptions(&cues, &[], 400.0, false);
            super::retry_dropped_descriptions_at_native_rate(
                &cues,
                &[],
                400.0,
                &job,
                &cancel,
                &mut scheduled,
                &mut dropped,
            )?;
            assert_eq!(
                scheduled.len(),
                1,
                "native fallback did not fit the actual gap"
            );
            eprintln!(
                "Native Isabella final: {:.6}s; rate: {:?}",
                super::scheduled_duration_sec(&scheduled[0]),
                scheduled[0].tts_rate_override
            );
            assert!(super::scheduled_duration_sec(&scheduled[0]) <= 3.0324375 + 0.001);
            Ok(())
        })();
        std::fs::remove_dir_all(folder)?;
        result?;
        Ok(())
    }

    #[test]
    fn resume_fallback_maps_completed_time_not_chunk_index() {
        let mut checkpoint = resume_checkpoint_fixture();
        checkpoint.total_chunks = 2;
        checkpoint.completed_chunks = 1;
        let original = resume_chunks_fixture(2);
        let progress = super::AudioDescriptionAnalysisProgress {
            layout: super::AudioDescriptionChunkLayout::from_chunks(
                super::AudioDescriptionChunkMode::Normal,
                &original,
            ),
            resume: checkpoint
                .resume_for_chunks(&original)
                .expect("original progress"),
        };
        let smaller: Vec<_> = (0..4)
            .map(|index| super::AudioDescriptionPreparedChunk {
                path: format!("compat-{index}.mp4"),
                start_sec: index as f64 * 10.0,
                end_sec: (index + 1) as f64 * 10.0,
            })
            .collect();
        let resumed = progress
            .resume_on(&smaller)
            .expect("same completed 20 seconds");
        assert_eq!(resumed.completed_chunks, 2);
        checkpoint.chunk_layout = Some(progress.layout.clone());
        assert_eq!(
            checkpoint
                .resume_for_chunks(&smaller)
                .expect("persisted layout can be remapped")
                .completed_chunks,
            2
        );
        assert_eq!(
            resumed.descriptions[0].text,
            progress.resume.descriptions[0].text
        );
        assert_eq!(resumed.character_glossary[0].name, "Anna");
        assert_eq!(
            progress
                .resume_on(&original)
                .expect("same layout")
                .completed_chunks,
            1
        );

        let mut finished = progress.clone();
        finished.resume.completed_chunks = 2;
        assert_eq!(
            finished
                .resume_on(&smaller)
                .expect("fully analysed")
                .completed_chunks,
            4
        );
        let mut empty = progress.clone();
        empty.resume.completed_chunks = 0;
        assert_eq!(
            empty
                .resume_on(&smaller)
                .expect("no completed prefix")
                .completed_chunks,
            0
        );
        let incompatible = vec![super::AudioDescriptionPreparedChunk {
            path: "different.mp4".into(),
            start_sec: 0.0,
            end_sec: 40.0,
        }];
        assert!(progress.resume_on(&incompatible).is_err());
        assert_eq!(progress.resume.completed_chunks, 1);
    }

    #[test]
    fn resume_checkpoint_replacement_preserves_old_file_on_failure() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = super::temporary_sibling_path(
            &std::env::temp_dir().join("sonarpad-resume-test.json"),
            "test",
        );
        super::write_audio_description_checkpoint(&path, b"first complete checkpoint")
            .expect("first save");
        super::write_audio_description_checkpoint(&path, b"second complete checkpoint")
            .expect("replace existing file");
        assert_eq!(
            std::fs::read(&path).expect("read"),
            b"second complete checkpoint"
        );
        {
            let _locked = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&path)
                .expect("exclusive lock");
            assert!(
                super::write_audio_description_checkpoint(&path, b"replacement cannot commit")
                    .is_err()
            );
        }
        assert_eq!(
            std::fs::read(&path).expect("old checkpoint remains"),
            b"second complete checkpoint"
        );
        std::fs::remove_file(path).expect("cleanup");
    }

    fn resume_checkpoint_fixture() -> super::AudioDescriptionPartialCheckpoint {
        let job = super::audio_description_preview_job(
            std::path::PathBuf::from("film.mp4"),
            crate::settings::Language::Italian,
            &crate::settings::AppSettings::default(),
        );
        let project = super::build_audio_description_project(&job, 7960.0, 7960.0, &[], &[], &[]);
        let mut json = serde_json::to_value(project).expect("project");
        json["format"] = serde_json::json!(super::AUDIO_DESCRIPTION_PARTIAL_FORMAT);
        json["source_file_size"] = serde_json::json!(123);
        json["save_project"] = serde_json::json!(true);
        json["completed_chunks"] = serde_json::json!(81);
        json["total_chunks"] = serde_json::json!(398);
        json["audiobook_bitrate_kbps"] = serde_json::json!(64);
        json["verified_nonverbal_ids"] = serde_json::json!(["already-verified"]);
        json["descriptions"] = serde_json::json!([{
            "start_sec": 12.0, "end_sec": 15.0, "text": "Una porta si apre."
        }]);
        json["character_glossary"] = serde_json::json!([{
            "id": "person-1", "name": "Anna", "description": "Cappotto rosso."
        }]);
        serde_json::from_value(json).expect("legacy checkpoint")
    }

    fn resume_chunks_fixture(count: usize) -> Vec<super::AudioDescriptionPreparedChunk> {
        (0..count)
            .map(|index| super::AudioDescriptionPreparedChunk {
                path: format!("new-cache/chunk-{index}.mp4"),
                start_sec: index as f64 * 20.0,
                end_sec: (index + 1) as f64 * 20.0,
            })
            .collect()
    }

    #[test]
    fn resume_legacy_398_chunks_preserves_81_completed_after_layout_recovery() {
        let checkpoint = resume_checkpoint_fixture();
        assert!(checkpoint.chunk_layout.is_none());
        assert!(
            checkpoint
                .resume_for_chunks(&resume_chunks_fixture(78))
                .is_err()
        );
        let resume = checkpoint
            .resume_for_chunks(&resume_chunks_fixture(398))
            .expect("recovered compatibility layout");
        assert_eq!(resume.completed_chunks, 81);
        assert_eq!(resume.verified_nonverbal_ids, ["already-verified"]);
        assert_eq!(resume.descriptions[0].text, "Una porta si apre.");
        assert_eq!(resume.character_glossary[0].name, "Anna");
        assert_eq!(checkpoint.completed_chunks, 81);
    }

    #[test]
    fn resume_layout_roundtrip_keeps_mode_and_rejects_shifted_boundaries() {
        for mode in [
            super::AudioDescriptionChunkMode::Normal,
            super::AudioDescriptionChunkMode::SmallMkv,
            super::AudioDescriptionChunkMode::Mp4,
        ] {
            let mut checkpoint = resume_checkpoint_fixture();
            let mut chunks = resume_chunks_fixture(398);
            checkpoint.chunk_layout = Some(super::AudioDescriptionChunkLayout::from_chunks(
                mode, &chunks,
            ));
            let restored: super::AudioDescriptionPartialCheckpoint =
                serde_json::from_slice(&serde_json::to_vec(&checkpoint).expect("serialize"))
                    .expect("deserialize");
            assert_eq!(restored.chunk_layout.as_ref().expect("layout").mode, mode);
            assert_eq!(
                restored
                    .resume_for_chunks(&chunks)
                    .expect("same timeline")
                    .completed_chunks,
                81
            );
            chunks[80].end_sec += 1.0;
            assert!(
                restored.resume_for_chunks(&chunks).is_err(),
                "same count is insufficient"
            );
        }
    }

    #[test]
    fn audio_description_bitrate_matches_mobile_and_preserves_legacy_default() {
        assert_eq!(super::AUDIO_DESCRIPTION_BITRATES, [64, 96, 128, 192, 256]);
        for value in super::AUDIO_DESCRIPTION_BITRATES {
            assert_eq!(super::normalize_audio_description_bitrate(value), value);
        }
        for value in [0, 1, 65, 320, u32::MAX] {
            assert_eq!(super::normalize_audio_description_bitrate(value), 192);
        }
    }

    #[test]
    fn audio_description_pitch_and_bitrate_survive_project_and_checkpoint_round_trips() {
        let settings = crate::settings::AppSettings {
            audio_description_tts_pitch: Some(7),
            audio_description_bitrate_kbps: 96,
            ..Default::default()
        };
        let job = super::audio_description_preview_job(
            std::path::PathBuf::from("film.mp4"),
            crate::settings::Language::Italian,
            &settings,
        );
        assert_eq!(job.tts_pitch, 7);
        assert_eq!(job.output_bitrate_kbps, 96);
        let project = super::build_audio_description_project(&job, 10.0, 10.0, &[], &[], &[]);
        let mut json = serde_json::to_value(&project).expect("serialize project");
        let restored: super::AudioDescriptionProject =
            serde_json::from_value(json.clone()).expect("restore project");
        let restored_job = super::audio_description_job_from_project(&restored);
        assert_eq!(restored_job.tts_pitch, 7);
        assert_eq!(restored_job.output_bitrate_kbps, 96);
        json["format"] = serde_json::json!(super::AUDIO_DESCRIPTION_PARTIAL_FORMAT);
        json["source_file_size"] = serde_json::json!(123);
        json["save_project"] = serde_json::json!(true);
        json["completed_chunks"] = serde_json::json!(0);
        json["total_chunks"] = serde_json::json!(1);
        json["audiobook_bitrate_kbps"] = serde_json::json!(64);
        let legacy: super::AudioDescriptionPartialCheckpoint =
            serde_json::from_value(json.clone()).expect("legacy checkpoint");
        assert_eq!(legacy.output_bitrate_kbps, 192);
        json["output_bitrate_kbps"] = serde_json::json!(96);
        let checkpoint: super::AudioDescriptionPartialCheckpoint =
            serde_json::from_value(json).expect("checkpoint");
        assert_eq!(checkpoint.tts_pitch, 7);
        assert_eq!(checkpoint.output_bitrate_kbps, 96);
        let roundtrip: super::AudioDescriptionPartialCheckpoint =
            serde_json::from_slice(&serde_json::to_vec(&checkpoint).expect("serialize checkpoint"))
                .expect("restore checkpoint");
        assert_eq!(roundtrip.tts_pitch, 7);
        assert_eq!(roundtrip.output_bitrate_kbps, 96);
    }

    #[test]
    fn source_volume_survives_project_round_trip_and_legacy_defaults_to_unity() {
        let settings = crate::settings::AppSettings::default();
        let mut job = super::audio_description_preview_job(
            std::path::PathBuf::from("film.mp4"),
            crate::settings::Language::Italian,
            &settings,
        );
        job.source_volume = 0.35;
        let project = super::build_audio_description_project(&job, 10.0, 10.0, &[], &[], &[]);
        let mut json = serde_json::to_value(&project).expect("serialize project");
        let restored: super::AudioDescriptionProject =
            serde_json::from_value(json.clone()).expect("restore project");
        assert_eq!(restored.source_volume, 0.35);
        assert_eq!(
            super::audio_description_job_from_project(&restored).source_volume,
            0.35
        );
        json.as_object_mut()
            .expect("object")
            .remove("source_volume");
        let legacy: super::AudioDescriptionProject =
            serde_json::from_value(json).expect("legacy project");
        assert_eq!(legacy.source_volume, 1.0);
    }

    #[test]
    fn source_volume_normalization_preserves_mute_and_handles_invalid_values() {
        for (value, expected) in [
            (0.0, 0.0),
            (0.35, 0.35),
            (2.0, 2.0),
            (-1.0, 0.0),
            (3.0, 2.0),
            (f32::NAN, 1.0),
            (f32::INFINITY, 1.0),
        ] {
            assert_eq!(super::normalize_source_volume(value), expected);
        }
    }

    use super::{
        AudioDescriptionCharacterCatalogContext, AudioDescriptionJob,
        AudioDescriptionProjectEditError, AudioDescriptionVerbosity, ScheduledDescription,
        SynthesizedDescription, audio_description_character_catalog_dir,
        audio_description_character_catalog_path,
        audio_description_project_edit_available_duration, audio_description_project_path,
        audio_description_samples_have_signal, audio_description_tts_chunks,
        audio_description_tts_error_is_empty_output, build_audio_description_project,
        build_gemini_chunk_timeline, build_gemini_chunk_timeline_with_repeated_small_start_offset,
        build_gemini_chunk_timeline_with_segment_schedule_fallback, choose_slot,
        delete_audio_description_project_description, gemini_media_invalid_argument,
        gemini_media_processing_failed, load_audio_description_character_catalog_context,
        load_audio_description_project, merge_catalog_characters, merge_catalog_description,
        normalize_audio_description_source_duration, normalize_catalog_characters,
        normalize_prepared_gemini_chunk_duration, save_audio_description_character_catalog,
        save_audio_description_project, schedule_synthesized_descriptions,
        schedule_synthesized_descriptions_allow_dialogue_overlap, scheduled_duration_sec,
        trim_edge_trailing_silence, validate_audio_description_project_edit_duration,
    };
    use crate::settings::{DictionaryEntry, Language, TtsEngine};
    use crate::tools::audio_description_bridge::{BridgeCharacter, BridgeInterval};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn gemini_media_processing_failure_matches_terminal_failed_state_only() {
        assert!(gemini_media_processing_failed(
            "Video processing failed on Gemini's servers. Final state: FAILED"
        ));
        assert!(gemini_media_processing_failed(
            "HTTP 502 Sonarpad AI request failed: file_verification_failed"
        ));
        assert!(!gemini_media_processing_failed(
            "HTTP 401 Sonarpad AI authentication failed: invalid_session"
        ));
        assert!(!gemini_media_processing_failed("network timeout"));
    }

    #[test]
    fn qwen_media_errors_select_only_the_matching_compatibility_path() {
        let invalid = "QWEN_INVALID_MKV: Invalid video file.";
        let large = "QWEN_MKV_TOO_LARGE: Segmento troppo grande per QwenCloud.";
        assert!(gemini_media_processing_failed(invalid));
        assert!(!gemini_media_invalid_argument(invalid));
        assert!(gemini_media_invalid_argument(large));
        assert!(!gemini_media_processing_failed(large));
        for error in [
            "QwenCloud HTTP 400.",
            "data_inspection_failed",
            "Invalid video file.",
        ] {
            assert!(!gemini_media_processing_failed(error));
            assert!(!gemini_media_invalid_argument(error));
        }
    }

    #[test]
    fn gemini_media_processing_failure_recognizes_sonarpad_ai_rejected_media() {
        let detail =
            "Unable to process input: the file or media data is empty, corrupted or malformed.";
        assert!(gemini_media_processing_failed(&format!(
            "HTTP 400 Sonarpad AI request failed: {detail}"
        )));
        assert!(!gemini_media_processing_failed(
            "HTTP 400 Sonarpad AI request failed: malformed JSON"
        ));
        assert!(!gemini_media_processing_failed(&format!(
            "HTTP 402 Sonarpad AI credit exhausted: {detail}"
        )));
    }

    #[test]
    fn gemini_invalid_argument_matcher_stays_separate_from_processing_failure() {
        assert!(gemini_media_invalid_argument(
            "HTTP 400 INVALID_ARGUMENT: Request contains an invalid argument"
        ));
        assert!(!gemini_media_invalid_argument(
            "Video processing failed on Gemini's servers. Final state: FAILED"
        ));
    }

    #[test]
    fn audio_description_source_duration_normalizes_large_matroska_clock_offset() {
        let normalized = normalize_audio_description_source_duration(
            Path::new("movie.mkv"),
            37_234.103,
            31_234.103,
        );
        assert!((normalized - 6_000.0).abs() < 0.001);
    }

    #[test]
    fn audio_description_source_duration_keeps_other_containers_unchanged() {
        assert_eq!(
            normalize_audio_description_source_duration(
                Path::new("movie.mp4"),
                6_000.0,
                31_234.103,
            ),
            6_000.0
        );
    }

    #[test]
    fn audio_description_source_duration_keeps_small_matroska_offsets_unchanged() {
        assert_eq!(
            normalize_audio_description_source_duration(Path::new("movie.mkv"), 6_002.0, 2.0),
            6_002.0
        );
    }

    #[test]
    fn gemini_chunk_duration_keeps_normal_zero_based_media_unchanged() {
        assert_eq!(
            normalize_prepared_gemini_chunk_duration(51.125, 0.0, 51),
            51.125
        );
    }

    #[test]
    fn gemini_chunk_duration_keeps_duration_semantics_with_large_start_time() {
        assert_eq!(
            normalize_prepared_gemini_chunk_duration(51.125, 31_234.103, 51),
            51.125
        );
    }

    #[test]
    fn gemini_chunk_duration_normalizes_absolute_end_timestamp_from_large_start_time() {
        let normalized = normalize_prepared_gemini_chunk_duration(31_285.228, 31_234.103, 51);
        assert!((normalized - 51.125).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_duration_does_not_rewrite_small_timestamp_offsets() {
        assert_eq!(
            normalize_prepared_gemini_chunk_duration(120.0, 2.0, 51),
            120.0
        );
    }

    #[test]
    fn gemini_chunk_timeline_keeps_existing_valid_measurements_unchanged() {
        let measured = vec![
            (PathBuf::from("chunk1.mkv"), 45.25),
            (PathBuf::from("chunk2.mkv"), 44.75),
            (PathBuf::from("chunk3.mkv"), 10.0),
        ];
        let timeline = build_gemini_chunk_timeline(&measured, 100.0, false).unwrap();
        assert!((timeline[0].start_sec - 0.0).abs() < 0.001);
        assert!((timeline[0].end_sec - 45.25).abs() < 0.001);
        assert!((timeline[1].start_sec - 45.25).abs() < 0.001);
        assert!((timeline[1].end_sec - 90.0).abs() < 0.001);
        assert!((timeline[2].start_sec - 90.0).abs() < 0.001);
        assert!((timeline[2].end_sec - 100.0).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_timeline_can_reconcile_small_accumulated_duration_drift() {
        let measured = vec![
            (PathBuf::from("chunk1.mkv"), 50.5),
            (PathBuf::from("chunk2.mkv"), 50.5),
            (PathBuf::from("chunk3.mkv"), 0.1),
        ];
        assert!(build_gemini_chunk_timeline(&measured, 100.0, false).is_none());
        let timeline = build_gemini_chunk_timeline(&measured, 100.0, true).unwrap();
        assert_eq!(timeline.len(), 3);
        assert!(timeline[0].end_sec > timeline[0].start_sec);
        assert!(timeline[1].end_sec > timeline[1].start_sec);
        assert!(timeline[2].end_sec > timeline[2].start_sec);
        assert!((timeline[2].end_sec - 100.0).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_timeline_rejects_large_duration_mismatch_even_in_fallback() {
        let measured = vec![
            (PathBuf::from("chunk1.mkv"), 60.0),
            (PathBuf::from("chunk2.mkv"), 60.0),
            (PathBuf::from("chunk3.mkv"), 1.0),
        ];
        assert!(build_gemini_chunk_timeline(&measured, 100.0, true).is_none());
    }

    #[test]
    fn gemini_chunk_timeline_repeated_small_start_fallback_repairs_live_recording_chunks() {
        let raw = vec![
            (PathBuf::from("chunk1.mkv"), 86.88, 3.88),
            (PathBuf::from("chunk2.mkv"), 86.88, 3.88),
            (PathBuf::from("chunk3.mkv"), 86.88, 3.88),
            (PathBuf::from("chunk4.mkv"), 35.88, 3.88),
        ];
        let result = build_gemini_chunk_timeline_with_repeated_small_start_offset(&raw, 284.0, 83)
            .expect("repeated small start_time should be repairable");
        assert_eq!(result.0.len(), 4);
        assert_eq!(result.1, 4);
        assert!((result.2 - 3.88).abs() < 0.001);
        assert!((result.0.last().unwrap().end_sec - 284.0).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_timeline_repeated_start_fallback_rejects_inconsistent_offsets() {
        let raw = vec![
            (PathBuf::from("chunk1.mkv"), 86.88, 3.88),
            (PathBuf::from("chunk2.mkv"), 84.20, 1.20),
            (PathBuf::from("chunk3.mkv"), 90.00, 7.00),
            (PathBuf::from("chunk4.mkv"), 35.88, 3.88),
        ];
        assert!(
            build_gemini_chunk_timeline_with_repeated_small_start_offset(&raw, 284.0, 83,)
                .is_none()
        );
    }

    #[test]
    fn gemini_chunk_timeline_repeated_start_fallback_rejects_large_offsets() {
        let raw = vec![
            (PathBuf::from("chunk1.mkv"), 103.0, 20.0),
            (PathBuf::from("chunk2.mkv"), 103.0, 20.0),
            (PathBuf::from("chunk3.mkv"), 103.0, 20.0),
        ];
        assert!(
            build_gemini_chunk_timeline_with_repeated_small_start_offset(&raw, 249.0, 83,)
                .is_none()
        );
    }

    #[test]
    fn gemini_chunk_timeline_segment_schedule_fallback_repairs_sparse_bad_duration_metadata() {
        let duration = 5_402.795;
        let segment_seconds = 83;
        let mut raw = Vec::new();
        for index in 0..66 {
            let duration_sec = if index == 65 {
                7.795
            } else if matches!(index, 19 | 39 | 59) {
                167.0
            } else if index % 4 == 0 {
                84.52
            } else {
                82.56
            };
            raw.push((
                PathBuf::from(format!("chunk{:04}.mkv", index + 1)),
                duration_sec,
                if index == 0 { 0.040 } else { 0.0 },
            ));
        }

        let (timeline, replaced, plausible, repaired_total) =
            build_gemini_chunk_timeline_with_segment_schedule_fallback(
                &raw,
                duration,
                segment_seconds,
            )
            .expect("sparse bad duration metadata should be repairable");
        assert_eq!(timeline.len(), 66);
        assert_eq!(replaced, 3);
        assert!(plausible >= 62);
        assert!((repaired_total - duration).abs() / duration < 0.02);
        assert!((timeline.last().unwrap().end_sec - duration).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_timeline_segment_schedule_fallback_handles_bounded_global_metadata_bias() {
        let duration = 5_402.795;
        let inflation = 1.04663;
        let raw = (0..66)
            .map(|index| {
                let nominal = if index == 65 { 7.795 } else { 83.0 };
                (
                    PathBuf::from(format!("chunk{:04}.mkv", index + 1)),
                    nominal * inflation,
                    if index == 0 { 0.040 } else { 0.0 },
                )
            })
            .collect::<Vec<_>>();

        let (timeline, replaced, plausible, repaired_total) =
            build_gemini_chunk_timeline_with_segment_schedule_fallback(&raw, duration, 83)
                .expect("bounded global duration bias should be repairable");
        assert_eq!(timeline.len(), 66);
        assert_eq!(replaced, 0);
        assert_eq!(plausible, 65);
        assert!((repaired_total - 5_654.72).abs() < 1.0);
        assert!((timeline.last().unwrap().end_sec - duration).abs() < 0.001);
    }

    #[test]
    fn gemini_chunk_timeline_segment_schedule_fallback_rejects_wrong_chunk_count() {
        let raw = vec![
            (PathBuf::from("chunk1.mkv"), 83.0, 0.0),
            (PathBuf::from("chunk2.mkv"), 83.0, 0.0),
            (PathBuf::from("chunk3.mkv"), 20.0, 0.0),
        ];
        assert!(
            build_gemini_chunk_timeline_with_segment_schedule_fallback(&raw, 250.0, 83).is_none()
        );
    }

    #[test]
    fn gemini_chunk_timeline_segment_schedule_fallback_rejects_many_bad_chunks() {
        let duration = 830.0;
        let raw = (0..10)
            .map(|index| {
                (
                    PathBuf::from(format!("chunk{:04}.mkv", index + 1)),
                    if index < 6 { 130.0 } else { 83.0 },
                    0.0,
                )
            })
            .collect::<Vec<_>>();
        assert!(
            build_gemini_chunk_timeline_with_segment_schedule_fallback(&raw, duration, 83)
                .is_none()
        );
    }

    #[test]
    fn empty_tts_validation_rejects_silent_pcm_and_accepts_voice_signal() {
        assert!(!audio_description_samples_have_signal(&[]));
        assert!(!audio_description_samples_have_signal(&[0.0, 0.0, 0.0]));
        assert!(audio_description_samples_have_signal(&[0.0, 0.001, 0.0]));
    }

    #[test]
    fn empty_tts_renderer_errors_are_marked_for_indefinite_retry() {
        assert!(audio_description_tts_error_is_empty_output(
            "Segment decode failed: decoded audio contains no samples"
        ));
        assert!(audio_description_tts_error_is_empty_output(
            "Audio description: empty WAV returned by engine"
        ));
        assert!(!audio_description_tts_error_is_empty_output(
            "selected voice is not installed"
        ));
    }

    #[test]
    fn project_path_keeps_the_audio_name_and_adds_project_suffix() {
        assert_eq!(
            audio_description_project_path(PathBuf::from("movie.mp3").as_path()),
            PathBuf::from("movie.sonarpad-ad.json")
        );
    }

    #[test]
    fn audio_description_tts_uses_voice_dictionary_replacements_and_replaces_underscores() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("movie.mkv"),
            output_path: PathBuf::from("movie.mp3"),
            audio_stream_index: None,
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: false,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: false,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: vec![DictionaryEntry {
                original: "Sonarpad".to_string(),
                replacement: "Sonar pad".to_string(),
                match_case: true,
                use_custom_voice: false,
                custom_voice_engine: None,
                custom_voice: None,
            }],
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let chunks = audio_description_tts_chunks("Sonarpad_descrive_la_scena.", &job);
        assert!(!chunks.is_empty());
        assert!(
            chunks
                .iter()
                .any(|chunk| chunk.text_to_read.contains("Sonar pad"))
        );
        assert!(
            chunks
                .iter()
                .all(|chunk| !chunk.text_to_read.contains("Sonarpad"))
        );
        assert!(chunks.iter().all(|chunk| !chunk.text_to_read.contains('_')));
        let spoken_text = chunks
            .iter()
            .map(|chunk| chunk.text_to_read.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(spoken_text.contains("descrive la scena"));
    }

    #[test]
    fn project_timeline_includes_prior_extended_pauses() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("movie.mkv"),
            output_path: PathBuf::from("movie.mp3"),
            audio_stream_index: None,
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let scheduled = vec![
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 0,
                text: "Prima".to_string(),
                desired_start_sec: 2.0,
                visual_evidence_time_sec: None,
                start_sec: 2.0,
                samples: Arc::from(vec![0.1_f32; 30]),
                sample_rate: 10,
                channels: 1,
                extended_pause: true,
            },
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 1,
                text: "Seconda".to_string(),
                desired_start_sec: 4.0,
                visual_evidence_time_sec: None,
                start_sec: 4.0,
                samples: Arc::from(vec![0.1_f32; 10]),
                sample_rate: 10,
                channels: 1,
                extended_pause: false,
            },
        ];
        let project = build_audio_description_project(&job, 10.0, 13.0, &[], &scheduled, &[]);
        assert!((project.descriptions[0].output_start_sec - 2.0).abs() < 0.001);
        assert!((project.descriptions[0].output_end_sec - 5.0).abs() < 0.001);
        assert!((project.descriptions[1].output_start_sec - 7.0).abs() < 0.001);
        assert!((project.descriptions[1].output_end_sec - 8.0).abs() < 0.001);
        assert!(project.recognize_characters);

        let mut legacy_json = serde_json::to_value(&project).expect("serialize project");
        legacy_json
            .as_object_mut()
            .expect("project object")
            .remove("recognize_characters");
        let legacy_project: super::AudioDescriptionProject =
            serde_json::from_value(legacy_json).expect("deserialize legacy project");
        assert!(legacy_project.recognize_characters);
    }

    #[test]
    fn dialogue_overlap_fallback_uses_visual_timing_without_silence_scheduler() {
        let description = SynthesizedDescription {
            tts_rate_override: None,
            original_index: 0,
            text: "Short visual description".to_string(),
            desired_start_sec: 2.0,
            visual_start_sec: 2.0,
            visual_evidence_time_sec: Some(2.0),
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
            samples: Arc::from(vec![0.25_f32; 1_000]),
            sample_rate: 1_000,
            channels: 1,
        };
        let (scheduled, dropped) =
            schedule_synthesized_descriptions_allow_dialogue_overlap(&[description], 10.0);
        assert_eq!(scheduled.len(), 1);
        assert!(dropped.is_empty());
        assert!((scheduled[0].start_sec - 2.0).abs() < f64::EPSILON);
        assert!(!scheduled[0].extended_pause);
    }

    #[test]
    fn exact_scheduler_moves_description_into_nearby_silence() {
        let free = vec![(0.0, 3.0), (5.0, 10.0)];
        assert_eq!(choose_slot(&free, 4.0, 4.0, 2.0, 0.0), Some(5.0));
    }

    #[test]
    fn exact_scheduler_enforces_global_shift_from_visual_origin() {
        let too_far = vec![(10.5, 20.0)];
        assert_eq!(choose_slot(&too_far, 10.0, 5.0, 1.0, 0.0), None);

        let boundary = vec![(10.0, 20.0)];
        assert_eq!(choose_slot(&boundary, 10.0, 5.0, 1.0, 0.0), Some(10.0));
    }

    #[test]
    fn exact_scheduler_reserves_mandatory_slot_before_optional_description() {
        let descriptions = vec![
            SynthesizedDescription {
                tts_rate_override: None,
                original_index: 0,
                text: "Optional".to_string(),
                desired_start_sec: 2.0,
                visual_start_sec: 2.0,
                visual_evidence_time_sec: None,
                mandatory: false,
                slot_start_sec: None,
                slot_end_sec: None,
                samples: Arc::from(vec![0.2_f32; 60]),
                sample_rate: 10,
                channels: 1,
            },
            SynthesizedDescription {
                tts_rate_override: None,
                original_index: 1,
                text: "Mandatory".to_string(),
                desired_start_sec: 5.0,
                visual_start_sec: 5.0,
                visual_evidence_time_sec: None,
                mandatory: true,
                slot_start_sec: Some(5.0),
                slot_end_sec: Some(8.0),
                samples: Arc::from(vec![0.2_f32; 30]),
                sample_rate: 10,
                channels: 1,
            },
        ];
        let (scheduled, dropped) =
            schedule_synthesized_descriptions(&descriptions, &[], 10.0, false);
        assert_eq!(scheduled.len(), 1);
        assert_eq!(scheduled[0].original_index, 1);
        assert!((scheduled[0].start_sec - 5.0).abs() < 0.001);
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].original_index, 0);
    }

    #[test]
    fn extended_mode_preserves_unfittable_description_as_pause() {
        let descriptions = vec![SynthesizedDescription {
            tts_rate_override: None,
            original_index: 0,
            text: "A description".to_string(),
            desired_start_sec: 3.0,
            visual_start_sec: 3.0,
            visual_evidence_time_sec: None,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
            samples: Arc::from(vec![0.2_f32; 4 * 44_100]),
            sample_rate: 44_100,
            channels: 1,
        }];
        let protected = vec![BridgeInterval {
            start_sec: 1.0,
            end_sec: 9.0,
        }];
        let (scheduled, dropped) =
            schedule_synthesized_descriptions(&descriptions, &protected, 10.0, true);
        assert!(dropped.is_empty());
        assert_eq!(scheduled.len(), 1);
        assert!(scheduled[0].extended_pause);
    }

    #[test]
    fn edge_trim_keeps_short_tail_but_removes_long_silence() {
        let rate = 1_000;
        let mut samples = vec![0.5_f32; 500];
        samples.extend(vec![0.0_f32; 300]);
        let removed = trim_edge_trailing_silence(&mut samples, rate, 1);
        assert!(removed >= 200);
        assert!(samples.len() >= 500);
        assert!(samples.len() <= 550);
    }

    #[test]
    fn edge_trim_does_not_delete_an_all_silent_cue() {
        let mut samples = vec![0.0_f32; 500];
        let removed = trim_edge_trailing_silence(&mut samples, 1_000, 1);
        assert_eq!(removed, 0);
        assert_eq!(samples.len(), 500);
    }

    #[test]
    fn omni_port_tts_trailing_silence_removed_without_cutting_speech() {
        let rate = 1_000;
        let mut samples = vec![0.45_f32; 500];
        samples.extend(vec![0.0_f32; 300]);
        let removed = trim_edge_trailing_silence(&mut samples, rate, 1);
        assert!(removed >= 200);
        assert!(
            samples[..500]
                .iter()
                .all(|sample| (*sample - 0.45).abs() < f32::EPSILON)
        );
        assert!((500..=550).contains(&samples.len()));
    }

    #[test]
    fn omni_port_short_tts_tail_is_preserved() {
        let rate = 1_000;
        let mut samples = vec![0.4_f32; 500];
        samples.extend(vec![0.0_f32; 40]);
        let original_len = samples.len();
        let removed = trim_edge_trailing_silence(&mut samples, rate, 1);
        assert_eq!(removed, 0);
        assert_eq!(samples.len(), original_len);
    }

    #[test]
    fn omni_port_json_project_round_trip_preserves_inserted_timeline() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("film.mkv"),
            output_path: PathBuf::from("film-audiodescritto.mp3"),
            audio_stream_index: Some(2),
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini-3.5-flash-lite".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let scheduled = vec![ScheduledDescription {
            tts_rate_override: None,
            original_index: 0,
            text: "Apre la porta.".to_string(),
            desired_start_sec: 2.0,
            visual_evidence_time_sec: None,
            start_sec: 2.5,
            samples: Arc::from(vec![0.2_f32; 20]),
            sample_rate: 10,
            channels: 1,
            extended_pause: false,
        }];
        let project = build_audio_description_project(
            &job,
            10.0,
            10.0,
            &[BridgeInterval {
                start_sec: 5.0,
                end_sec: 8.0,
            }],
            &scheduled,
            &[],
        );
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("sonarpad_ad_roundtrip_{stamp}.json"));
        save_audio_description_project(&path, &project).expect("save project");
        let loaded = load_audio_description_project(&path).expect("load project");
        crate::log_if_err!(
            std::fs::remove_file(path),
            "Audio description cleanup operation failed"
        );
        assert_eq!(loaded.descriptions.len(), 1);
        assert_eq!(loaded.descriptions[0].text, "Apre la porta.");
        assert!((loaded.descriptions[0].output_start_sec - 2.5).abs() < 0.001);
        assert_eq!(loaded.protected_intervals.len(), 1);
        assert_eq!(loaded.gemini_model, "gemini-3.5-flash-lite");
        assert_eq!(loaded.audio_stream_index, Some(2));
    }

    #[test]
    fn omni_port_legacy_project_defaults_character_recognition_to_true() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("film.mkv"),
            output_path: PathBuf::from("film.mp3"),
            audio_stream_index: Some(3),
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "voice".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let project = build_audio_description_project(&job, 1.0, 1.0, &[], &[], &[]);
        let mut value = serde_json::to_value(project).expect("serialize");
        let object = value.as_object_mut().expect("object");
        object.remove("recognize_characters");
        object.remove("audio_stream_index");
        let loaded: super::AudioDescriptionProject =
            serde_json::from_value(value).expect("legacy project");
        assert!(loaded.recognize_characters);
        assert_eq!(loaded.audio_stream_index, None);
    }

    #[test]
    fn omni_port_extended_pause_lengthens_output_timeline() {
        let descriptions = vec![SynthesizedDescription {
            tts_rate_override: None,
            original_index: 0,
            text: "Descrizione lunga".to_string(),
            desired_start_sec: 2.0,
            visual_start_sec: 2.0,
            visual_evidence_time_sec: None,
            mandatory: false,
            slot_start_sec: None,
            slot_end_sec: None,
            samples: Arc::from(vec![0.2_f32; 16_000]),
            sample_rate: 8_000,
            channels: 1,
        }];
        let protected = vec![
            BridgeInterval {
                start_sec: 0.0,
                end_sec: 2.0,
            },
            BridgeInterval {
                start_sec: 3.0,
                end_sec: 5.0,
            },
        ];
        let (scheduled, dropped) =
            schedule_synthesized_descriptions(&descriptions, &protected, 5.0, true);
        assert!(dropped.is_empty());
        assert_eq!(scheduled.len(), 1);
        assert!(scheduled[0].extended_pause);
        let final_duration = 5.0 + scheduled.iter().map(scheduled_duration_sec).sum::<f64>();
        assert!((final_duration - 7.0).abs() < 0.001);
    }
    #[test]
    fn omni_port_character_catalog_is_stored_below_audiodescriptions() {
        let directory = audio_description_character_catalog_dir("C:/Sonarpad/Audiodescriptions");
        assert!(directory.ends_with(PathBuf::from("Audiodescriptions").join("Catalogs")));
        let path = audio_description_character_catalog_path(
            "C:/Sonarpad/Audiodescriptions",
            "Serie: prova",
        );
        assert!(
            path.ends_with(
                PathBuf::from("Audiodescriptions")
                    .join("Catalogs")
                    .join("Serie_ prova.json")
            )
        );
    }

    #[test]
    fn omni_port_character_catalog_reuses_prior_episode_and_merges_new_characters() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sonarpad-character-catalog-{stamp}"));
        let path = root.join("Catalogs").join("Serie.json");
        let context = AudioDescriptionCharacterCatalogContext {
            name: "Serie".to_string(),
            path: path.clone(),
            characters: Vec::new(),
        };
        save_audio_description_character_catalog(
            &context,
            &[
                BridgeCharacter {
                    anilist: None,
                    tmdb: None,
                    provisional: false,
                    id: "c1".to_string(),
                    name: "Anna".to_string(),
                    description: "Donna dai capelli scuri".to_string(),
                },
                BridgeCharacter {
                    anilist: None,
                    tmdb: None,
                    provisional: false,
                    id: "c2".to_string(),
                    name: "Marco".to_string(),
                    description: "Uomo con barba corta".to_string(),
                },
            ],
        )
        .expect("save first episode catalog");

        let loaded =
            load_audio_description_character_catalog_context("Serie".to_string(), path.clone())
                .expect("load catalog for second episode");
        assert_eq!(loaded.characters.len(), 2);
        let mut second_episode = loaded.characters.clone();
        second_episode.push(BridgeCharacter {
            anilist: None,
            tmdb: None,
            provisional: false,
            id: "c1".to_string(),
            name: "Anna".to_string(),
            description: "Donna dai capelli scuri, occhi verdi e cappotto rosso".to_string(),
        });
        second_episode.push(BridgeCharacter {
            anilist: None,
            tmdb: None,
            provisional: false,
            id: "c3".to_string(),
            name: "Luca".to_string(),
            description: "Ragazzo alto con capelli ricci".to_string(),
        });
        save_audio_description_character_catalog(&loaded, &second_episode)
            .expect("save second episode catalog");

        let updated = load_audio_description_character_catalog_context("Serie".to_string(), path)
            .expect("reload updated catalog");
        assert_eq!(updated.characters.len(), 3);
        let anna = updated
            .characters
            .iter()
            .find(|character| character.name == "Anna")
            .expect("Anna remains in catalog");
        assert!(anna.description.contains("occhi verdi"));
        assert_eq!(anna.id, "c1");
        assert!(
            updated
                .characters
                .iter()
                .any(|character| character.name == "Marco")
        );
        assert!(
            updated
                .characters
                .iter()
                .any(|character| character.name == "Luca")
        );
        crate::log_if_err!(
            std::fs::remove_dir_all(root),
            "Audio description cleanup operation failed"
        );
    }

    #[test]
    fn character_catalog_single_entry_normalization_does_not_index_empty_alias_matches() {
        let characters = vec![BridgeCharacter {
            anilist: None,
            tmdb: None,
            provisional: false,
            id: "flo".to_string(),
            name: "Flo".to_string(),
            description: "Protagonista della serie.".to_string(),
        }];

        let normalized = normalize_catalog_characters(&characters);
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].id, "flo");
        assert_eq!(normalized[0].name, "Flo");
    }

    #[test]
    fn character_catalog_preserves_authoritative_id_against_shortened_duplicate() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sonarpad-character-id-{stamp}"));
        let path = root.join("Catalogs").join("Serie.json");
        let authoritative_description = format!(
            "{}{}",
            "Madre di Flo, Franz e Jack e moglie di Ernest. ",
            "Descrizione fisica stabile molto dettagliata. ".repeat(8)
        );
        let context = AudioDescriptionCharacterCatalogContext {
            name: "Serie".to_string(),
            path: path.clone(),
            characters: vec![BridgeCharacter {
                anilist: None,
                tmdb: None,
                provisional: false,
                id: "anna_robinson".to_string(),
                name: "Anna Robinson".to_string(),
                description: authoritative_description.clone(),
            }],
        };
        save_audio_description_character_catalog(
            &context,
            &[BridgeCharacter {
                anilist: None,
                tmdb: None,
                provisional: false,
                id: "anna".to_string(),
                name: "Anna".to_string(),
                description: "Indossa un abito azzurro chiaro con colletto alto.".to_string(),
            }],
        )
        .expect("save catalog with shortened Gemini alias");

        let loaded = load_audio_description_character_catalog_context("Serie".to_string(), path)
            .expect("reload authoritative catalog");
        assert_eq!(loaded.characters.len(), 1);
        assert_eq!(loaded.characters[0].id, "anna_robinson");
        assert_eq!(loaded.characters[0].name, "Anna Robinson");
        assert!(
            loaded.characters[0]
                .description
                .starts_with(&authoritative_description)
        );
        assert!(loaded.characters[0].description.contains("abito azzurro"));
        assert!(loaded.characters[0].description.chars().count() > 240);
        crate::log_if_err!(
            std::fs::remove_dir_all(root),
            "Audio description cleanup operation failed"
        );
    }

    #[test]
    fn character_catalog_rejects_repeated_and_corrupted_biography_sentences() {
        let existing = "Padre di Flo, Anna è sua moglie. Uomo adulto sui quarant’anni, medico, alto e robusto, con capelli castano scuro corti, folta barba e baffi scuri.";
        let observed = "Padre di Dio, Anna è sua moglie. Uomo adulto sui quarant'anni, medico, alto e robusto, con capelli castano scuro corti, folta barba e baffi scuri. Padre di Flo, medico robusto con barba e baffi scuri.";
        assert_eq!(merge_catalog_description(existing, observed), existing);
    }

    #[test]
    fn character_catalog_appends_only_genuinely_new_visual_sentence() {
        let existing = "Madre di Flo, Franz e Jack e moglie di Ernest. Donna adulta con capelli castano-ramati raccolti ordinatamente dietro la testa.";
        let observed = "Madre di Flo, Franz e Jack e moglie di Ernest. Indossa un abito azzurro chiaro con colletto alto volantato.";
        let merged = merge_catalog_description(existing, observed);
        assert!(merged.starts_with(existing));
        assert!(merged.contains("abito azzurro"));
        assert_eq!(merged.matches("Madre di Flo").count(), 1);
    }

    #[test]
    fn character_catalog_does_not_merge_ambiguous_first_name_only() {
        let established = vec![
            BridgeCharacter {
                anilist: None,
                tmdb: None,
                provisional: false,
                id: "eric_capretto".to_string(),
                name: "Capretto Eric".to_string(),
                description: "Capretto giovane.".to_string(),
            },
            BridgeCharacter {
                anilist: None,
                tmdb: None,
                provisional: false,
                id: "eric_beths".to_string(),
                name: "Eric Beths".to_string(),
                description: "Naufrago adulto.".to_string(),
            },
        ];
        let detected = vec![BridgeCharacter {
            anilist: None,
            tmdb: None,
            provisional: false,
            id: "eric".to_string(),
            name: "Eric".to_string(),
            description: "Figura vista nel filmato.".to_string(),
        }];
        let merged = merge_catalog_characters(&established, &detected);
        assert_eq!(merged.len(), 3);
        assert!(
            merged
                .iter()
                .any(|character| character.id == "eric_capretto")
        );
        assert!(merged.iter().any(|character| character.id == "eric_beths"));
        assert!(merged.iter().any(|character| character.id == "eric"));
    }

    #[test]
    fn omni_port_project_edit_checks_the_exact_remaining_silence() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("film.mkv"),
            output_path: PathBuf::from("film.mp3"),
            audio_stream_index: None,
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini-3.5-flash-lite".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let scheduled = vec![
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 0,
                text: "Prima".to_string(),
                desired_start_sec: 2.0,
                visual_evidence_time_sec: None,
                start_sec: 2.0,
                samples: Arc::from(vec![0.2_f32; 20]),
                sample_rate: 10,
                channels: 1,
                extended_pause: false,
            },
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 1,
                text: "Seconda".to_string(),
                desired_start_sec: 7.0,
                visual_evidence_time_sec: None,
                start_sec: 7.0,
                samples: Arc::from(vec![0.2_f32; 10]),
                sample_rate: 10,
                channels: 1,
                extended_pause: false,
            },
        ];
        let project = build_audio_description_project(
            &job,
            12.0,
            12.0,
            &[
                BridgeInterval {
                    start_sec: 0.0,
                    end_sec: 1.0,
                },
                BridgeInterval {
                    start_sec: 10.0,
                    end_sec: 12.0,
                },
            ],
            &scheduled,
            &[],
        );
        let available = audio_description_project_edit_available_duration(&project, 0)
            .expect("available duration");
        assert_eq!(available, Some(5.0));
        // Opting in removes only dialogue constraints, not the next cue boundary.
        let mut overlap_project = project.clone();
        overlap_project.allow_dialogue_overlap = true;
        assert_eq!(
            audio_description_project_edit_available_duration(&project, 1).unwrap(),
            Some(3.0)
        );
        assert_eq!(
            audio_description_project_edit_available_duration(&overlap_project, 1).unwrap(),
            Some(5.0)
        );
        assert_eq!(
            audio_description_project_edit_available_duration(&overlap_project, 0).unwrap(),
            Some(5.0)
        );
        let encoded = serde_json::to_value(&overlap_project).unwrap();
        let decoded: super::AudioDescriptionProject =
            serde_json::from_value(encoded.clone()).unwrap();
        assert!(decoded.allow_dialogue_overlap);
        let mut legacy = encoded;
        legacy
            .as_object_mut()
            .unwrap()
            .remove("allow_dialogue_overlap");
        let legacy: super::AudioDescriptionProject = serde_json::from_value(legacy).unwrap();
        assert!(!legacy.allow_dialogue_overlap);
        let mut overlap_job = job.clone();
        overlap_job.allow_dialogue_overlap = true;
        let created = build_audio_description_project(
            &overlap_job,
            12.0,
            12.0,
            &[BridgeInterval {
                start_sec: 0.0,
                end_sec: 12.0,
            }],
            &scheduled,
            &[],
        );
        assert!(created.allow_dialogue_overlap);
        assert!(created.protected_intervals.is_empty());
        assert!(validate_audio_description_project_edit_duration(available, 4.9).is_ok());
        assert!(matches!(
            validate_audio_description_project_edit_duration(available, 5.2),
            Err(AudioDescriptionProjectEditError::TooLong { .. })
        ));
    }

    #[test]
    fn omni_port_extended_pause_edit_has_no_fixed_duration_limit() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("film.mkv"),
            output_path: PathBuf::from("film.mp3"),
            audio_stream_index: None,
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini-3.5-flash-lite".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let scheduled = vec![ScheduledDescription {
            tts_rate_override: None,
            original_index: 0,
            text: "Pausa".to_string(),
            desired_start_sec: 2.0,
            visual_evidence_time_sec: None,
            start_sec: 2.0,
            samples: Arc::from(vec![0.2_f32; 20]),
            sample_rate: 10,
            channels: 1,
            extended_pause: true,
        }];
        let project = build_audio_description_project(&job, 5.0, 7.0, &[], &scheduled, &[]);
        let available = audio_description_project_edit_available_duration(&project, 0)
            .expect("available duration");
        assert_eq!(available, None);
        assert!(validate_audio_description_project_edit_duration(available, 120.0).is_ok());
    }

    #[test]
    fn omni_port_deleting_a_description_saves_the_project_immediately() {
        let job = AudioDescriptionJob {
            input_path: PathBuf::from("film.mkv"),
            output_path: PathBuf::from("film.mp3"),
            audio_stream_index: None,
            language_code: "it".to_string(),
            tts_language: Language::Italian,
            verbosity: AudioDescriptionVerbosity::Detailed,
            allow_extended_pauses: true,
            allow_nonverbal_vocals: false,
            allow_dialogue_overlap: false,
            recognize_characters: true,
            recognize_screen_text: false,
            user_prompt: String::new(),
            character_catalog: None,
            save_project: true,
            create_video_output: false,
            tts_engine: TtsEngine::Edge,
            tts_voice: "it-IT-ElsaNeural".to_string(),
            tts_rate: 0,
            tts_pitch: 0,
            tts_volume: 100,
            source_volume: 1.0,
            dictionary: Vec::new(),
            gemini_api_key: String::new(),
            sonarpad_ai_service_url: String::new(),
            sonarpad_ai_access_code: String::new(),
            sonarpad_ai_device_id: String::new(),
            gemini_model: "gemini-3.5-flash-lite".to_string(),
            audiobook_bitrate_kbps: 192,
            output_bitrate_kbps: 192,
            resume_checkpoint_path: None,
        };
        let scheduled = vec![
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 0,
                text: "Prima".to_string(),
                desired_start_sec: 1.0,
                visual_evidence_time_sec: None,
                start_sec: 1.0,
                samples: Arc::from(vec![0.2_f32; 10]),
                sample_rate: 10,
                channels: 1,
                extended_pause: false,
            },
            ScheduledDescription {
                tts_rate_override: None,
                original_index: 1,
                text: "Seconda".to_string(),
                desired_start_sec: 3.0,
                visual_evidence_time_sec: None,
                start_sec: 3.0,
                samples: Arc::from(vec![0.2_f32; 10]),
                sample_rate: 10,
                channels: 1,
                extended_pause: false,
            },
        ];
        let project = build_audio_description_project(&job, 5.0, 5.0, &[], &scheduled, &[]);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("sonarpad_ad_delete_{stamp}.json"));
        save_audio_description_project(&path, &project).expect("initial save");
        let updated = delete_audio_description_project_description(&path, &project, 0)
            .expect("delete description");
        assert_eq!(updated.descriptions.len(), 1);
        assert_eq!(updated.descriptions[0].text, "Seconda");
        let reloaded = load_audio_description_project(&path).expect("reload saved project");
        assert_eq!(reloaded.descriptions.len(), 1);
        assert_eq!(reloaded.descriptions[0].text, "Seconda");
        crate::log_if_err!(
            std::fs::remove_file(path),
            "Audio description cleanup operation failed"
        );
    }
}

#[cfg(test)]
mod isolated_sapi5_description_tests {
    use super::audio_description_sapi5_retry_limit;
    use crate::settings::TtsEngine;

    #[test]
    fn empty_wav_recovery_only_changes_repeated_parallel_sapi5_failures() {
        for attempts in [0, 1, 2] {
            assert!(!super::empty_tts_needs_batch_recovery(
                TtsEngine::Sapi5,
                true,
                attempts
            ));
        }
        for attempts in [3, 694, u64::MAX] {
            assert!(super::empty_tts_needs_batch_recovery(
                TtsEngine::Sapi5,
                true,
                attempts
            ));
            // No limit or error for empty WAVs when already serial, including previews.
            assert!(!super::empty_tts_needs_batch_recovery(
                TtsEngine::Sapi5,
                false,
                attempts
            ));
            for engine in [TtsEngine::Edge, TtsEngine::Sapi4, TtsEngine::Google] {
                assert!(!super::empty_tts_needs_batch_recovery(
                    engine, true, attempts
                ));
            }
        }
    }

    #[test]
    fn empty_wav_batches_recover_to_serial_without_losing_successes() -> Result<(), String> {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut attempts = [0; 8];
        let mut sizes = Vec::new();
        let mut progress = Vec::new();
        let (results, limit) = super::run_description_batches(
            8,
            TtsEngine::Sapi5,
            8,
            &cancel,
            |indices| {
                sizes.push(indices.len());
                indices
                    .iter()
                    .map(|&index| {
                        attempts[index] += 1;
                        if index != 0
                            && super::empty_tts_needs_batch_recovery(
                                TtsEngine::Sapi5,
                                indices.len() > 1,
                                3,
                            )
                        {
                            Err(super::SAPI5_EMPTY_OUTPUT_RETRY.to_string())
                        } else {
                            Ok(index)
                        }
                    })
                    .collect()
            },
            |done, total| progress.push((done, total)),
        )?;
        assert_eq!(&sizes[..3], &[8, 4, 2]);
        assert!(sizes[3..].iter().all(|&size| size == 1));
        assert_eq!(results, (0..8).collect::<Vec<_>>());
        assert_eq!(attempts[0], 1);
        assert_eq!(limit, 1);
        assert_eq!(progress, (1..=8).map(|n| (n, 8)).collect::<Vec<_>>());
        Ok(())
    }

    #[test]
    fn normal_sapi5_batch_and_empty_retry_cancellation_are_unchanged() -> Result<(), String> {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut sizes = Vec::new();
        let (results, limit) = super::run_description_batches(
            16,
            TtsEngine::Sapi5,
            8,
            &cancel,
            |indices| {
                sizes.push(indices.len());
                indices.iter().copied().map(Ok).collect()
            },
            |_, _| {},
        )?;
        assert_eq!(sizes, vec![8, 8]);
        assert_eq!(limit, 8);
        assert_eq!(results, (0..16).collect::<Vec<_>>());
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        for parallel in [true, false] {
            assert_eq!(
                super::wait_for_empty_description_retry(
                    TtsEngine::Sapi5,
                    parallel,
                    u64::MAX,
                    &cancel
                ),
                Err("cancelled".to_string())
            );
        }
        Ok(())
    }

    #[test]
    fn batch_recovery_keeps_successes_and_original_order() -> Result<(), String> {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut attempts = [0; 10];
        let mut progress = Vec::new();
        let (results, limit) = super::run_description_batches(
            10,
            TtsEngine::Sapi5,
            8,
            &cancel,
            |indices| {
                indices
                    .iter()
                    .map(|&index| {
                        attempts[index] += 1;
                        if (index == 1 || index == 3) && attempts[index] == 1 {
                            Err("SAPI5 isolated synthesis failed: simulated native crash"
                                .to_string())
                        } else {
                            Ok(index)
                        }
                    })
                    .collect()
            },
            |done, total| progress.push((done, total)),
        )?;
        assert_eq!(results, (0..10).collect::<Vec<_>>());
        assert_eq!(limit, 4);
        assert_eq!(attempts, [1, 2, 1, 2, 1, 1, 1, 1, 1, 1]);
        assert_eq!(progress, (1..=10).map(|n| (n, 10)).collect::<Vec<_>>());
        Ok(())
    }

    #[test]
    fn persistent_worker_failure_stops_at_one_and_cancel_does_not_retry() {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut calls = 0;
        let result = super::run_description_batches::<usize, _, _>(
            1,
            TtsEngine::Sapi5,
            8,
            &cancel,
            |_| {
                calls += 1;
                vec![Err("SAPI5 isolated synthesis failed: crash".to_string())]
            },
            |_, _| {},
        );
        assert!(result.is_err());
        assert_eq!(calls, 4);
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        let result = super::run_description_batches::<usize, _, _>(
            1,
            TtsEngine::Sapi5,
            8,
            &cancel,
            |_| {
                calls += 1;
                vec![Ok(0)]
            },
            |_, _| {},
        );
        assert_eq!(result, Err("cancelled".to_string()));
        assert_eq!(calls, 4);
    }

    #[test]
    fn only_isolated_sapi5_failures_reduce_concurrency_and_retries_are_bounded() {
        let crash = "SAPI5 isolated synthesis failed: worker terminated unexpectedly";
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 8, crash),
            Some(4)
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 4, crash),
            Some(2)
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 2, crash),
            Some(1)
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 1, crash),
            None
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Edge, 8, crash),
            None
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 8, "disk full"),
            None
        );
        assert_eq!(
            audio_description_sapi5_retry_limit(TtsEngine::Sapi5, 8, "cancelled"),
            None
        );
    }
}
