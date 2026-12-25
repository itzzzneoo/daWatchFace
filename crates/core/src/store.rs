//! Project storage: per-project folders, atomic saves, imports, thumbnails
//! and app settings.

use std::fs;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::background::decode_source;
use crate::error::{BackgroundError, StoreError, TextError};
use crate::face::{FaceComputation, FaceInputs, compute_face};
use crate::fsutil::{copy_dir_all, sha256_hex, write_atomic};
use crate::project::{
    BackgroundSettings, Compatibility, CustomFont, Project, SCHEMA_VERSION, new_id, now_utc_iso,
};
use crate::text::{FontStore, validate_font_bytes};
use crate::{CANVAS_H, CANVAS_W, THUMB_H, THUMB_W};

/// Application data folder name under the OS data directory.
pub const DATA_DIR_NAME: &str = "daWatchFace";

/// Summary of one project for the Library screen.
#[derive(Clone, Debug)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    /// 140 × 163 RGB8 thumbnail from `cache/thumb.png`, if present and valid.
    pub thumbnail: Option<Vec<u8>>,
    pub element_count: usize,
    /// Set when `project.json` could not be read or parsed.
    pub error: Option<String>,
    pub compatibility: Compatibility,
}

/// A loaded project plus any normalisation notices.
#[derive(Clone, Debug)]
pub struct LoadedProject {
    pub project: Project,
    pub notices: Vec<String>,
}

/// Handle to the daWatchFace data directory.
#[derive(Clone, Debug)]
pub struct ProjectStore {
    root: PathBuf,
}

fn validate_id(id: &str) -> Result<(), StoreError> {
    if id.is_empty()
        || id.len() > 80
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(StoreError::InvalidData(format!(
            "'{id}' is not a valid project id"
        )));
    }
    Ok(())
}

impl ProjectStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Open the per-user data directory (`%APPDATA%\daWatchFace` etc.).
    pub fn open_default() -> Result<Self, StoreError> {
        let dirs = directories::BaseDirs::new()
            .ok_or_else(|| StoreError::Io("could not determine the user data directory".into()))?;
        let root = dirs.data_dir().join(DATA_DIR_NAME);
        let store = Self::new(root);
        fs::create_dir_all(store.projects_dir())?;
        Ok(store)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn projects_dir(&self) -> PathBuf {
        self.root.join("projects")
    }

    pub fn project_dir(&self, id: &str) -> PathBuf {
        self.projects_dir().join(id)
    }

    pub fn settings_path(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    fn project_json_path(&self, id: &str) -> PathBuf {
        self.project_dir(id).join("project.json")
    }

    fn ensure_project_dirs(&self, id: &str) -> Result<(), StoreError> {
        let dir = self.project_dir(id);
        fs::create_dir_all(dir.join("assets").join("fonts"))?;
        fs::create_dir_all(dir.join("cache"))?;
        Ok(())
    }

    /// List all projects, newest first. Corrupt projects appear with `error`.
    pub fn list(&self) -> Vec<ProjectSummary> {
        let mut out: Vec<ProjectSummary> = Vec::new();
        let Ok(entries) = fs::read_dir(self.projects_dir()) else {
            return out;
        };
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            let json_path = entry.path().join("project.json");
            if !json_path.exists() {
                continue;
            }
            let thumb = read_thumb_rgb(&entry.path().join("cache").join("thumb.png"));
            match fs::read_to_string(&json_path) {
                Ok(text) => match Project::from_json_normalised(&text) {
                    Ok((p, _notices)) => {
                        let compatibility = p.compatibility();
                        let name = p.name.clone();
                        let created_at = p.created_at.clone();
                        let updated_at = p.updated_at.clone();
                        let element_count = p.elements.len();
                        out.push(ProjectSummary {
                            id,
                            name,
                            created_at,
                            updated_at,
                            thumbnail: thumb,
                            element_count,
                            error: None,
                            compatibility,
                        });
                    }
                    Err(e) => out.push(ProjectSummary {
                        id: id.clone(),
                        name: id.clone(),
                        created_at: String::new(),
                        updated_at: String::new(),
                        thumbnail: thumb,
                        element_count: 0,
                        error: Some(format!("project.json is not valid: {e}")),
                        compatibility: Compatibility::ReadOnly("Project file is corrupt.".into()),
                    }),
                },
                Err(e) => out.push(ProjectSummary {
                    id: id.clone(),
                    name: id.clone(),
                    created_at: String::new(),
                    updated_at: String::new(),
                    thumbnail: thumb,
                    element_count: 0,
                    error: Some(format!("project.json could not be read: {e}")),
                    compatibility: Compatibility::ReadOnly("Project file is unreadable.".into()),
                }),
            }
        }
        // Newest first; corrupt entries (no timestamp) go last.
        out.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        out
    }

    /// Create a new project folder with the default document.
    pub fn create(&self, name: &str) -> Result<Project, StoreError> {
        let mut project = Project::new(name);
        project.schema_version = SCHEMA_VERSION;
        let id = project.id.clone();
        self.ensure_project_dirs(&id)?;
        self.save(&mut project)?;
        Ok(project)
    }

    /// Load a project by folder id, applying normalisation.
    pub fn load(&self, id: &str) -> Result<LoadedProject, StoreError> {
        validate_id(id)?;
        let path = self.project_json_path(id);
        if !path.exists() {
            return Err(StoreError::NotFound(id.to_string()));
        }
        let text = fs::read_to_string(&path)?;
        let (mut project, mut notices) = Project::from_json_normalised(&text)?;
        if project.id != id {
            project.id = id.to_string();
            notices.push("Project id did not match its folder; the folder id is used.".to_string());
        }
        Ok(LoadedProject { project, notices })
    }

    /// Raw project JSON (for diagnostics / import).
    pub fn load_raw_json(&self, id: &str) -> Result<String, StoreError> {
        validate_id(id)?;
        let path = self.project_json_path(id);
        if !path.exists() {
            return Err(StoreError::NotFound(id.to_string()));
        }
        Ok(fs::read_to_string(&path)?)
    }

    /// Save a project atomically and update `updated_at`.
    pub fn save(&self, project: &mut Project) -> Result<(), StoreError> {
        validate_id(&project.id)?;
        self.ensure_project_dirs(&project.id)?;
        project.updated_at = now_utc_iso();
        let json = project.to_json_pretty()?;
        write_atomic(&self.project_json_path(&project.id), json.as_bytes())?;
        Ok(())
    }

    /// Rename a project and persist it.
    pub fn rename(&self, id: &str, new_name: &str) -> Result<Project, StoreError> {
        let mut loaded = self.load(id)?;
        let trimmed = new_name.trim();
        loaded.project.name = if trimmed.is_empty() {
            crate::project::DEFAULT_PROJECT_NAME.to_string()
        } else {
            trimmed.to_string()
        };
        self.save(&mut loaded.project)?;
        Ok(loaded.project)
    }

    /// Duplicate a project (new id, copied assets and thumbnail, name + " copy").
    pub fn duplicate(&self, id: &str) -> Result<Project, StoreError> {
        let loaded = self.load(id)?;
        let src_dir = self.project_dir(id);
        let mut project = loaded.project.clone();
        project.id = new_id();
        project.name = format!("{} copy", project.name);
        let now = now_utc_iso();
        project.created_at = now.clone();
        project.updated_at = now;
        let dst_dir = self.project_dir(&project.id);
        self.ensure_project_dirs(&project.id)?;
        if src_dir.join("assets").exists() {
            copy_dir_all(&src_dir.join("assets"), &dst_dir.join("assets"))?;
        }
        let old_thumb = src_dir.join("cache").join("thumb.png");
        if old_thumb.exists() {
            fs::copy(&old_thumb, dst_dir.join("cache").join("thumb.png"))?;
        }
        let json = project.to_json_pretty()?;
        write_atomic(&self.project_json_path(&project.id), json.as_bytes())?;
        Ok(project)
    }

    /// Delete a project folder recursively.
    pub fn delete(&self, id: &str) -> Result<(), StoreError> {
        validate_id(id)?;
        let dir = self.project_dir(id);
        if !dir.exists() {
            return Err(StoreError::NotFound(id.to_string()));
        }
        fs::remove_dir_all(&dir)?;
        Ok(())
    }

    /// Copy a background source image into the project after verifying it
    /// decodes. Returns the project-relative asset path.
    pub fn import_background(&self, id: &str, source: &Path) -> Result<String, StoreError> {
        validate_id(id)?;
        if !self.project_dir(id).exists() {
            return Err(StoreError::NotFound(id.to_string()));
        }
        let bytes = fs::read(source)
            .map_err(|e| StoreError::Io(format!("could not read {}: {e}", source.display())))?;
        decode_source(&bytes).map_err(|e| {
            StoreError::InvalidData(format!("{} is not a usable image: {e}", source.display()))
        })?;
        let format = image::guess_format(&bytes).map_err(|e| {
            StoreError::InvalidData(format!("{}: unknown image format: {e}", source.display()))
        })?;
        let ext = match format {
            image::ImageFormat::Png => "png",
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::WebP => "webp",
            image::ImageFormat::Bmp => "bmp",
            other => {
                return Err(StoreError::InvalidData(format!(
                    "{} is a {other:?} image; use PNG, JPEG, WebP or BMP.",
                    source.display()
                )));
            }
        };
        let rel = format!("assets/background.{ext}");
        let dest = self.project_dir(id).join(&rel);
        write_atomic(&dest, &bytes)?;
        Ok(rel)
    }

    /// Validate and copy a font file into `assets/fonts/<sha256>.<ext>`.
    pub fn import_font(&self, id: &str, source: &Path) -> Result<CustomFont, StoreError> {
        validate_id(id)?;
        if !self.project_dir(id).exists() {
            return Err(StoreError::NotFound(id.to_string()));
        }
        let bytes = fs::read(source)
            .map_err(|e| StoreError::Io(format!("could not read {}: {e}", source.display())))?;
        validate_font_bytes(&bytes)
            .map_err(|e: TextError| StoreError::Font(format!("{}: {e}", source.display())))?;
        let ext = source
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_else(|| "ttf".to_string());
        if !matches!(ext.as_str(), "ttf" | "otf" | "ttc") {
            return Err(StoreError::Font(format!(
                "{}: unsupported font file type '.{ext}' (use .ttf, .otf or .ttc)",
                source.display()
            )));
        }
        let sha = sha256_hex(&bytes);
        let rel = format!("assets/fonts/{sha}.{ext}");
        let dest = self.project_dir(id).join(&rel);
        if !dest.exists() {
            write_atomic(&dest, &bytes)?;
        }
        let id_str = format!("font:{}", &sha[..12.min(sha.len())]);
        let name = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Imported font")
            .to_string();
        Ok(CustomFont {
            id: id_str,
            name,
            file: rel,
            sha256: sha,
            extra: Map::new(),
        })
    }

    /// Write the 140 × 163 cached thumbnail PNG atomically.
    pub fn write_thumbnail(&self, id: &str, thumb_rgb: &[u8]) -> Result<(), StoreError> {
        validate_id(id)?;
        if thumb_rgb.len() != (THUMB_W * THUMB_H * 3) as usize {
            return Err(StoreError::InvalidData(format!(
                "thumbnail buffer is {} bytes, expected {}",
                thumb_rgb.len(),
                THUMB_W * THUMB_H * 3
            )));
        }
        let img = image::RgbImage::from_raw(THUMB_W, THUMB_H, thumb_rgb.to_vec())
            .ok_or_else(|| StoreError::InvalidData("thumbnail buffer size mismatch".into()))?;
        let mut png: Vec<u8> = Vec::new();
        let dynimg = image::DynamicImage::ImageRgb8(img);
        dynimg
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .map_err(|e| StoreError::Io(format!("could not encode thumbnail PNG: {e}")))?;
        let path = self.project_dir(id).join("cache").join("thumb.png");
        write_atomic(&path, &png)?;
        Ok(())
    }

    /// Read the cached thumbnail as RGB8 (140 × 163), if present and valid.
    pub fn read_thumbnail(&self, id: &str) -> Option<Vec<u8>> {
        if validate_id(id).is_err() {
            return None;
        }
        read_thumb_rgb(&self.project_dir(id).join("cache").join("thumb.png"))
    }

    /// Build the font store for a project (bundled + its imported fonts).
    pub fn load_fonts(&self, project: &Project) -> FontStore {
        let dir = self.project_dir(&project.id);
        FontStore::for_project(&project.fonts.custom, |rel| fs::read(dir.join(rel)).ok())
    }

    /// Decode the project's background source image, if it has one.
    pub fn load_background_source(
        &self,
        project: &Project,
    ) -> Result<Option<RgbaImage>, BackgroundError> {
        let Some(rel) = &project.background.image else {
            return Ok(None);
        };
        let path = self.project_dir(&project.id).join(rel);
        let bytes = fs::read(&path).map_err(|e| {
            BackgroundError::Decode(format!(
                "could not read background '{}': {e}",
                path.display()
            ))
        })?;
        decode_source(&bytes).map(Some)
    }

    /// Run the full face pipeline for a project stored in this data folder.
    pub fn compute(&self, project: &Project, preview_time: (u8, u8)) -> FaceComputation {
        let fonts = self.load_fonts(project);
        let source = match self.load_background_source(project) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("background source unavailable: {e}");
                None
            }
        };
        compute_face(&FaceInputs {
            project,
            fonts: &fonts,
            background_source: source.as_ref(),
            preview_time,
        })
    }

    /// Replace the background settings with defaults for a newly imported image.
    pub fn reset_background_for_import(project: &mut Project, rel: String) {
        project.background = BackgroundSettings {
            image: Some(rel),
            ..BackgroundSettings::default()
        };
    }

    /// Load `settings.json`; missing or corrupt files yield defaults.
    pub fn load_settings(&self) -> AppSettings {
        let path = self.settings_path();
        match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<AppSettings>(&text) {
                Ok(s) => s,
                Err(e) => {
                    log::warn!("settings.json is invalid ({e}); using defaults");
                    AppSettings::default()
                }
            },
            Err(_) => AppSettings::default(),
        }
    }

    /// Save `settings.json` atomically.
    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StoreError> {
        let mut text = serde_json::to_string_pretty(settings)?;
        text.push('\n');
        write_atomic(&self.settings_path(), text.as_bytes())?;
        Ok(())
    }
}

fn read_thumb_rgb(path: &Path) -> Option<Vec<u8>> {
    let bytes = fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let rgb = img.to_rgb8();
    if rgb.width() != THUMB_W || rgb.height() != THUMB_H {
        return None;
    }
    Some(rgb.into_raw())
}

/// Window / interface settings persisted in `settings.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub window_width: f32,
    pub window_height: f32,
    pub maximized: bool,
    pub sidebar_width: f32,
    pub background_expanded: bool,
    pub elements_expanded: bool,
    pub fonts_expanded: bool,
    pub projects_expanded: bool,
    pub last_export_dir: Option<String>,
    pub last_render_dir: Option<String>,
    pub last_import_dir: Option<String>,
    /// "fit" or "1" / "1.5" / "2" etc.
    pub zoom_mode: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            window_width: 1320.0,
            window_height: 880.0,
            maximized: false,
            sidebar_width: 340.0,
            background_expanded: true,
            elements_expanded: true,
            fonts_expanded: true,
            projects_expanded: true,
            last_export_dir: None,
            last_render_dir: None,
            last_import_dir: None,
            zoom_mode: "fit".to_string(),
            extra: Map::new(),
        }
    }
}

/// Convenience: true when canvas constants match the project defaults.
pub fn canvas_is_default(width: u32, height: u32) -> bool {
    width == CANVAS_W && height == CANVAS_H
}
