//! Plain application state shared by the GUI modules.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Local};
use dawatchface_core::error::Issue;
use dawatchface_core::face::FaceComputation;
use dawatchface_core::format_id::StoreParams;
use dawatchface_core::project::Project;
use dawatchface_core::store::ProjectSummary;
use dawatchface_core::text::FontStore;
use eframe::egui::{Pos2, TextureHandle, Vec2};
use image::RgbaImage;

use crate::history::UndoStack;
use crate::store_check::CheckOutcome;

// ---------------------------------------------------------------------------
// Screens and toasts
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Library,
    Builder,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastRetry {
    Save,
}

/// A non-blocking notification shown bottom-right.
#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
    pub detail: Option<String>,
    /// SHA-256 digest offered via a "Copy SHA-256" button.
    pub sha: Option<String>,
    /// File or folder offered via "Show in folder".
    pub path: Option<PathBuf>,
    /// Error toasts can offer an inline retry action.
    pub retry: Option<ToastRetry>,
    pub created: Instant,
}

impl Toast {
    pub fn lifetime(&self) -> Duration {
        match self.kind {
            ToastKind::Error => Duration::from_secs(60 * 60 * 24),
            ToastKind::Success => {
                if self.sha.is_some() || self.path.is_some() {
                    Duration::from_secs(7)
                } else {
                    Duration::from_secs(4)
                }
            }
            ToastKind::Info => Duration::from_secs(5),
        }
    }

    pub fn is_expired(&self, now: Instant) -> bool {
        self.kind != ToastKind::Error && now.duration_since(self.created) > self.lifetime()
    }
}

// ---------------------------------------------------------------------------
// Library state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LibraryTab {
    Projects,
    WatchFormat,
    About,
}

/// State of the Watch format tab: store inputs, run progress and last result.
#[derive(Default)]
pub struct WatchFormatState {
    pub inputs: StoreParams,
    pub running: bool,
    pub progress: String,
    pub generation: u64,
    /// Client-side validation message for the inputs.
    pub input_error: Option<String>,
    pub result: Option<CheckOutcome>,
}

pub struct CachedThumb {
    pub updated_at: String,
    pub tex: TextureHandle,
}

pub struct NewProjectDraft {
    pub name: String,
    pub focus: bool,
    pub error: Option<String>,
}

pub struct InlineRename {
    pub id: String,
    pub buf: String,
    pub error: Option<String>,
    pub focus: bool,
}

pub struct DeleteTarget {
    pub id: String,
    pub name: String,
    /// Set when deleting a corrupt folder card (no name available).
    pub corrupt: bool,
}

#[derive(Clone, Debug)]
pub struct CorruptInfo {
    pub id: String,
    pub name: String,
    pub error: String,
}

pub struct LibraryState {
    pub projects: Vec<ProjectSummary>,
    pub thumbs: HashMap<String, CachedThumb>,
    pub tab: LibraryTab,
    pub watch_format: WatchFormatState,
    pub new_project: Option<NewProjectDraft>,
    pub renaming: Option<InlineRename>,
    pub delete_target: Option<DeleteTarget>,
    pub corrupt: Option<CorruptInfo>,
}

impl Default for LibraryState {
    fn default() -> Self {
        Self {
            projects: Vec::new(),
            thumbs: HashMap::new(),
            tab: LibraryTab::Projects,
            watch_format: WatchFormatState::default(),
            new_project: None,
            renaming: None,
            delete_target: None,
            corrupt: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Builder state
// ---------------------------------------------------------------------------

pub const ZOOM_LEVELS: [f32; 12] = [
    0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0,
];
pub const ZOOM_MIN: f32 = 0.25;
pub const ZOOM_MAX: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ZoomMode {
    Fit,
    Manual(f32),
}

#[derive(Clone, Debug)]
pub struct ZoomState {
    pub mode: ZoomMode,
    pub pan: Vec2,
}

impl Default for ZoomState {
    fn default() -> Self {
        Self {
            mode: ZoomMode::Fit,
            pan: Vec2::ZERO,
        }
    }
}

impl ZoomState {
    pub fn mult(&self) -> f32 {
        match self.mode {
            ZoomMode::Fit => 1.0,
            ZoomMode::Manual(m) => m.clamp(ZOOM_MIN, ZOOM_MAX),
        }
    }

    pub fn percent(&self) -> u32 {
        (self.mult() * 100.0).round() as u32
    }

    pub fn is_fit(&self) -> bool {
        matches!(self.mode, ZoomMode::Fit)
    }

    pub fn set_mult(&mut self, mult: f32) {
        self.mode = ZoomMode::Manual(mult.clamp(ZOOM_MIN, ZOOM_MAX));
    }

    pub fn zoom_in(&mut self) {
        let cur = self.mult();
        if let Some(next) = ZOOM_LEVELS.iter().copied().find(|&l| l > cur + 0.001) {
            self.set_mult(next);
        } else {
            self.set_mult(ZOOM_MAX);
        }
    }

    pub fn zoom_out(&mut self) {
        let cur = self.mult();
        if let Some(prev) = ZOOM_LEVELS.iter().rev().copied().find(|&l| l < cur - 0.001) {
            self.set_mult(prev);
        }
    }

    pub fn fit(&mut self) {
        self.mode = ZoomMode::Fit;
        self.pan = Vec2::ZERO;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandleKind {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
}

impl HandleKind {
    pub const ALL: [HandleKind; 8] = [
        HandleKind::Nw,
        HandleKind::N,
        HandleKind::Ne,
        HandleKind::E,
        HandleKind::Se,
        HandleKind::S,
        HandleKind::Sw,
        HandleKind::W,
    ];

    /// Fraction of the bounding box width (0 = left, 0.5 = middle, 1 = right).
    pub fn fx(self) -> f32 {
        match self {
            HandleKind::Nw | HandleKind::W | HandleKind::Sw => 0.0,
            HandleKind::N | HandleKind::S => 0.5,
            HandleKind::Ne | HandleKind::E | HandleKind::Se => 1.0,
        }
    }

    /// Fraction of the bounding box height (0 = top, 0.5 = middle, 1 = bottom).
    pub fn fy(self) -> f32 {
        match self {
            HandleKind::Nw | HandleKind::N | HandleKind::Ne => 0.0,
            HandleKind::E | HandleKind::W => 0.5,
            HandleKind::Sw | HandleKind::S | HandleKind::Se => 1.0,
        }
    }

    pub fn is_corner(self) -> bool {
        matches!(
            self,
            HandleKind::Nw | HandleKind::Ne | HandleKind::Se | HandleKind::Sw
        )
    }
}

/// Element geometry at the start of a resize gesture.
#[derive(Clone, Debug)]
pub struct ResizeStart {
    pub x: i32,
    pub y: i32,
    pub bw: f32,
    pub bh: f32,
    pub size: u32,
}

#[derive(Clone, Debug)]
pub enum DragState {
    Move {
        id: String,
        press_screen: Pos2,
        start_x: i32,
        start_y: i32,
        bw: f32,
        bh: f32,
        moved: bool,
    },
    Resize {
        id: String,
        handle: HandleKind,
        press_screen: Pos2,
        start: ResizeStart,
        moved: bool,
    },
}

impl DragState {
    pub fn element_id(&self) -> &str {
        match self {
            DragState::Move { id, .. } | DragState::Resize { id, .. } => id,
        }
    }

    pub fn set_moved(&mut self) {
        match self {
            DragState::Move { moved, .. } | DragState::Resize { moved, .. } => *moved = true,
        }
    }
}

/// A snap alignment guide in canvas coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapGuide {
    Vertical(f32),
    Horizontal(f32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionKind {
    Export,
    Render,
    Upload,
}

impl ActionKind {
    pub fn label(self) -> &'static str {
        match self {
            ActionKind::Export => "Export",
            ActionKind::Render => "Render",
            ActionKind::Upload => "Upload",
        }
    }

    pub fn heading(self) -> &'static str {
        match self {
            ActionKind::Export => "Fix these before exporting",
            ActionKind::Render => "Fix these before rendering",
            ActionKind::Upload => "Fix these before uploading",
        }
    }
}

#[derive(Clone, Debug)]
pub enum BuilderDialog {
    None,
    Issues {
        heading: String,
        issues: Vec<Issue>,
        offer_auto_fit: bool,
        /// Action to retry automatically after a successful Auto-fit from this dialog.
        action: Option<ActionKind>,
        message: Option<String>,
    },
    Upload,
}

/// One inline hex colour edit (element colour or background fallback colour).
#[derive(Clone, Debug)]
pub struct HexEdit {
    pub id: String,
    pub buf: String,
    pub error: Option<String>,
    pub focus: bool,
}

pub struct BuilderState {
    pub project_id: String,
    pub project: Project,
    pub read_only: Option<String>,

    pub fonts: FontStore,
    pub bg_source: Option<Arc<RgbaImage>>,
    pub bg_source_error: Option<String>,
    /// `background.image` path the loaded source/error corresponds to, so a
    /// reload only happens when undo/redo actually changes the image.
    pub bg_source_path: Option<String>,
    pub bg_source_tex: Option<TextureHandle>,

    /// Last accepted computation (may be stale relative to `generation`).
    pub comp: Option<Box<FaceComputation>>,
    pub comp_generation: u64,
    pub last_submitted_generation: u64,
    pub generation: u64,
    pub compute_due: Option<Instant>,

    /// Live 240 x 296 RGB8 preview: previous background + current elements.
    pub preview_rgb: Vec<u8>,
    pub live_dirty: bool,
    /// Set whenever `preview_rgb` changes and the face texture must be re-uploaded.
    pub preview_tex_dirty: bool,
    pub face_tex: Option<TextureHandle>,

    pub undo: UndoStack,
    pub tx_before: Option<Project>,
    pub selection: Option<String>,
    pub hover: Option<String>,
    pub now: Instant,

    // Autosave
    pub save_due: Option<Instant>,
    pub saving: bool,
    pub dirty: bool,
    pub last_saved: Option<DateTime<Local>>,
    pub save_error: Option<String>,
    pub last_thumb_hash: Option<String>,

    // Canvas interaction
    pub zoom: ZoomState,
    pub drag: Option<DragState>,
    pub guides: Vec<SnapGuide>,
    /// True while a middle-mouse or Space+drag pan gesture is in progress.
    pub panning: bool,

    // Dialog and Auto-fit state
    pub dialog: BuilderDialog,
    pub computing_autofit: bool,
    pub autofit_generation: Option<u64>,
    pub autofit_then: Option<ActionKind>,
    pub auto_fit_message: Option<String>,

    // Sidebar state
    pub sec_background: bool,
    pub sec_elements: bool,
    pub sec_fonts: bool,
    pub rename_buf: Option<String>,
    pub rename_focus: bool,
    /// Inline rename of a layer row in the Elements list (separate from the
    /// top-bar project rename above).
    pub el_rename_id: Option<String>,
    pub el_rename_buf: Option<String>,
    pub el_rename_focus: bool,
    pub el_rename_error: Option<String>,
    /// Inline error from "Fit to canvas" in the element editor.
    pub el_fit_error: Option<String>,
    pub el_hex: Option<HexEdit>,
    pub bg_hex: Option<HexEdit>,
    pub preview_time_edit: Option<String>,
    pub preview_time_focus: bool,
    pub font_error: Option<String>,
}

impl BuilderState {
    pub fn is_computing(&self) -> bool {
        self.comp_generation < self.generation || self.last_submitted_generation < self.generation
    }

    pub fn is_ready(&self) -> bool {
        self.comp.as_ref().is_some_and(|c| c.is_ready())
    }

    pub fn selected_index(&self) -> Option<usize> {
        let id = self.selection.as_deref()?;
        self.project.elements.iter().position(|e| e.id == id)
    }

    pub fn selected_element(&self) -> Option<&dawatchface_core::project::Element> {
        let id = self.selection.as_deref()?;
        self.project.elements.iter().find(|e| e.id == id)
    }

    /// True when a background budget problem is the only blocker.
    pub fn only_background_blocker(issues: &[Issue]) -> bool {
        use dawatchface_core::error::IssueCode;
        !issues.is_empty()
            && issues.iter().all(|i| {
                matches!(
                    i.code,
                    IssueCode::BackgroundTooLarge
                        | IssueCode::RowTooLong
                        | IssueCode::BackgroundFits
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps_below_one_hundred_percent() {
        let mut z = ZoomState::default();
        z.zoom_out();
        assert_eq!(z.mode, ZoomMode::Manual(0.75));
        assert_eq!(z.percent(), 75);
        z.zoom_out();
        z.zoom_out();
        assert_eq!(z.percent(), 25);
        z.zoom_out();
        assert_eq!(z.percent(), 25);
        z.set_mult(0.01);
        assert_eq!(z.mult(), ZOOM_MIN);
        z.set_mult(9.0);
        assert_eq!(z.mult(), ZOOM_MAX);
        z.set_mult(0.25);
        z.zoom_in();
        assert_eq!(z.percent(), 50);
        z.fit();
        assert!(z.is_fit());
        assert_eq!(z.percent(), 100);
    }
}
