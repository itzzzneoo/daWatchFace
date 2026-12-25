//! Background worker threads for face computation and Auto-fit search.
//!
//! Both workers keep only the newest pending request (latest wins) so rapid
//! slider edits never build up a backlog. Results carry the generation they
//! were computed for; the UI drops stale results. The workers repaint the UI
//! thread after sending a result.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use dawatchface_core::background::{BackgroundParams, auto_fit};
use dawatchface_core::face::{FaceComputation, FaceInputs, background_params, compute_face};
use dawatchface_core::project::Project;
use dawatchface_core::text::FontStore;
use eframe::egui;
use image::RgbaImage;

pub struct ComputeRequest {
    pub generation: u64,
    pub project: Project,
    pub fonts: FontStore,
    pub source: Option<Arc<RgbaImage>>,
}

pub struct ComputeDone {
    pub generation: u64,
    pub comp: Box<FaceComputation>,
}

struct ComputeSlot {
    pending: Option<ComputeRequest>,
}

/// Face pipeline worker (debounced by the UI).
pub struct ComputeWorker {
    rx: Receiver<ComputeDone>,
    slot: Arc<(Mutex<ComputeSlot>, Condvar)>,
}

impl ComputeWorker {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (done_tx, done_rx) = channel::<ComputeDone>();
        let slot = Arc::new((Mutex::new(ComputeSlot { pending: None }), Condvar::new()));
        let slot_bg = slot.clone();
        let tx_bg: Sender<ComputeDone> = done_tx;
        let _ = thread::Builder::new()
            .name("dawatchface-compute".to_string())
            .spawn(move || {
                loop {
                    let req = {
                        let (lock, cv) = &*slot_bg;
                        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if let Some(req) = guard.pending.take() {
                                break req;
                            }
                            guard = cv.wait(guard).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    let comp = compute_face(&FaceInputs {
                        project: &req.project,
                        fonts: &req.fonts,
                        background_source: req.source.as_deref(),
                        preview_time: req.project.preview_time_hm(),
                    });
                    let _ = tx_bg.send(ComputeDone {
                        generation: req.generation,
                        comp: Box::new(comp),
                    });
                    ctx.request_repaint();
                }
            })
            .expect("failed to spawn face compute worker");
        Self { rx: done_rx, slot }
    }

    /// Queue a request; any earlier pending request that has not started is
    /// replaced.
    pub fn submit(&self, req: ComputeRequest) {
        let (lock, cv) = &*self.slot;
        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        guard.pending = Some(req);
        cv.notify_one();
    }

    pub fn try_recv(&self) -> Option<ComputeDone> {
        self.rx.try_recv().ok()
    }
}

pub struct AutoFitRequest {
    pub generation: u64,
    pub project: Project,
    pub source: Option<Arc<RgbaImage>>,
}

pub struct AutoFitDone {
    pub generation: u64,
    pub result: Option<BackgroundParams>,
}

struct AutoFitSlot {
    pending: Option<AutoFitRequest>,
}

/// Background Auto-fit search worker.
pub struct AutoFitWorker {
    rx: Receiver<AutoFitDone>,
    slot: Arc<(Mutex<AutoFitSlot>, Condvar)>,
}

impl AutoFitWorker {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (done_tx, done_rx) = channel::<AutoFitDone>();
        let slot = Arc::new((Mutex::new(AutoFitSlot { pending: None }), Condvar::new()));
        let slot_bg = slot.clone();
        let tx_bg: Sender<AutoFitDone> = done_tx;
        let _ = thread::Builder::new()
            .name("dawatchface-autofit".to_string())
            .spawn(move || {
                loop {
                    let req = {
                        let (lock, cv) = &*slot_bg;
                        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if let Some(req) = guard.pending.take() {
                                break req;
                            }
                            guard = cv.wait(guard).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    let params = background_params(&req.project);
                    let result = auto_fit(req.source.as_deref(), &params);
                    let _ = tx_bg.send(AutoFitDone {
                        generation: req.generation,
                        result,
                    });
                    ctx.request_repaint();
                }
            })
            .expect("failed to spawn Auto-fit worker");
        Self { rx: done_rx, slot }
    }

    pub fn submit(&self, req: AutoFitRequest) {
        let (lock, cv) = &*self.slot;
        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        guard.pending = Some(req);
        cv.notify_one();
    }

    pub fn try_recv(&self) -> Option<AutoFitDone> {
        self.rx.try_recv().ok()
    }
}
