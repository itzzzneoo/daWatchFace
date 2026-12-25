//! Builder centre canvas: vector watch mockup, live face preview, selection
//! handles, snapping guides, zoom/pan, keyboard shortcuts and the status strip.

use std::cell::RefCell;
use std::collections::HashMap;

use dawatchface_core::face::{ElementGeometry, effective_font, layout_geometry};
use dawatchface_core::pixel::Rgb565;
use dawatchface_core::project::{
    Element, MAX_FONT_SIZE, MIN_FONT_SIZE, Project, TimeLayout, format_preview_time,
    parse_preview_time,
};
use dawatchface_core::text::{FontInfo, FontStore, rasterise_digits};
use dawatchface_core::{CANVAS_H, CANVAS_W};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Id, Key, Layout, Margin, PointerButton,
    Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::builder::clamp_xy;
use crate::state::{
    ActionKind, BuilderDialog, BuilderState, DragState, HandleKind, ResizeStart, SnapGuide,
    ZOOM_MAX, ZOOM_MIN,
};
use crate::theme::{self, BtnKind, Icon, Weight};
use crate::{WatchFaceApp, scope_at};

/// Bezel width around the 240 × 296 display, in mockup units.
pub const BEZEL: f32 = 18.0;
/// Watch case outer dimensions (display plus an even bezel on all sides).
pub const CASE_W: f32 = CANVAS_W as f32 + 2.0 * BEZEL;
pub const CASE_H: f32 = CANVAS_H as f32 + 2.0 * BEZEL;
/// How far the digital crown protrudes past the right edge of the case.
pub const CROWN_OUT: f32 = 12.0;
/// Overall footprint (case plus crown) used for fitting and centring.
pub const MOCKUP_W: f32 = CASE_W + CROWN_OUT;
pub const MOCKUP_H: f32 = CASE_H;

/// Corner radius of the watch case in mockup units.
const CASE_RADIUS: f32 = 68.0;
/// Corner radius of the display face in canvas pixels. Concentric with the
/// glass and case so the screen never pokes out over the bezel: the glass
/// radius (CASE_RADIUS - 8) minus the bezel between the glass edge and the
/// display opening.
const DISPLAY_RADIUS: f32 = CASE_RADIUS - 8.0 - (BEZEL - 8.0);
/// Near-black glass colour used for the bezel.
const GLASS: Color32 = Color32::from_rgb(0x06, 0x06, 0x08);

/// Arc segments per rounded display corner.
const DISPLAY_CORNER_SEGMENTS: usize = 12;
/// Base backdrop grid spacing in canvas pixels; doubled while zoomed out so
/// the grid never gets denser than about 12 pt on screen.
const GRID_STEP: f32 = 8.0;
/// Faint line colour for the backdrop grid.
const GRID_MINOR: Color32 = Color32::from_rgb(0xE3, 0xE9, 0xF3);
/// Slightly stronger line colour for every fourth grid line.
const GRID_MAJOR: Color32 = Color32::from_rgb(0xD2, 0xDB, 0xE8);

const HANDLE_SIZE: f32 = 9.0;
const HANDLE_HIT: f32 = 9.0;
/// Snap distance in screen pixels at 100 %.
const SNAP_PX: f32 = 4.0;

// ---------------------------------------------------------------------------
// Canvas <-> screen mapping
// ---------------------------------------------------------------------------

/// Maps 240 × 296 canvas pixels to screen points for the current zoom/pan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasMap {
    /// Screen position of canvas (0, 0).
    pub origin: Pos2,
    /// Screen pixels per canvas pixel.
    pub scale: f32,
}

impl CanvasMap {
    pub fn canvas_to_screen(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(
            self.origin.x + x * self.scale,
            self.origin.y + y * self.scale,
        )
    }

    pub fn screen_to_canvas(&self, p: Pos2) -> (f32, f32) {
        (
            (p.x - self.origin.x) / self.scale,
            (p.y - self.origin.y) / self.scale,
        )
    }

    pub fn canvas_rect_to_screen(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.canvas_to_screen(x, y),
            Vec2::new(w * self.scale, h * self.scale),
        )
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

thread_local! {
    static CELL_CACHE: RefCell<HashMap<(String, u32), (u16, u16)>> = RefCell::new(HashMap::new());
}

/// Rasterised cell dimensions for `font` at `size` (memoised; purely a
/// function of the font file and the integer size).
pub fn cell_size(font: &FontInfo, size: u32) -> Option<(u16, u16)> {
    let key = (font.id.clone(), size);
    if let Some(v) = CELL_CACHE.with(|c| c.borrow().get(&key).copied()) {
        return Some(v);
    }
    let masks = rasterise_digits(&font.bytes, size).ok()?;
    let v = (masks.w, masks.h);
    CELL_CACHE.with(|c| {
        c.borrow_mut().insert(key, v);
    });
    Some(v)
}

/// Layout geometry of an element at its current position/size/gaps.
pub fn element_geometry(
    project: &Project,
    fonts: &FontStore,
    el: &Element,
) -> Option<ElementGeometry> {
    let font = effective_font(project, el, fonts);
    let (cw, ch) = cell_size(font, el.style.size_px)?;
    Some(layout_geometry(el.x, el.y, cw, ch, &el.time_spec()))
}

/// Ids of elements whose bounds contain `pt` (canvas coordinates), topmost
/// first. Bounds are expanded by a 2 px grabbing tolerance.
pub fn elements_at(project: &Project, fonts: &FontStore, pt: (f32, f32)) -> Vec<String> {
    let mut out = Vec::new();
    for el in project.elements.iter().rev() {
        if !el.is_digital_time() {
            continue;
        }
        let Some(g) = element_geometry(project, fonts, el) else {
            continue;
        };
        let (bx, by, bw, bh) = g.bounds;
        let left = bx as f32 - 2.0;
        let top = by as f32 - 2.0;
        let right = (bx + bw as i32) as f32 + 2.0;
        let bottom = (by + bh as i32) as f32 + 2.0;
        if pt.0 >= left && pt.0 <= right && pt.1 >= top && pt.1 <= bottom {
            out.push(el.id.clone());
        }
    }
    out
}

/// Bounding boxes `(x, y, w, h)` of every other measurable element.
pub fn other_bounds(
    project: &Project,
    fonts: &FontStore,
    exclude_id: &str,
) -> Vec<(i32, i32, u32, u32)> {
    project
        .elements
        .iter()
        .filter(|e| e.id != exclude_id)
        .filter_map(|e| element_geometry(project, fonts, e).map(|g| g.bounds))
        .collect()
}

/// Pick the element for a click among `hits` (topmost first). Plain click
/// picks the topmost; Shift cycles through overlapping elements.
pub fn choose_hit(hits: &[String], current: Option<&str>, shift: bool) -> Option<String> {
    let first = hits.first()?.clone();
    if !shift {
        return Some(first);
    }
    match current.and_then(|c| hits.iter().position(|h| h == c)) {
        Some(i) => Some(hits[(i + 1) % hits.len()].clone()),
        None => Some(first),
    }
}

/// Snap a moving `bw × bh` box whose raw top-left is `(x, y)` to canvas
/// lines and other elements' edges/centres. `threshold` is in canvas px.
/// Returns the adjusted top-left and the guide lines that are aligned.
pub fn snap_move(
    x: i32,
    y: i32,
    bw: u32,
    bh: u32,
    others: &[(i32, i32, u32, u32)],
    threshold: f32,
    disabled: bool,
) -> (i32, i32, Vec<SnapGuide>) {
    let (cx, cy) = clamp_xy(bw, bh, x, y);
    if disabled || threshold <= 0.0 {
        return (cx, cy, Vec::new());
    }
    let mut vlines: Vec<f32> = vec![0.0, CANVAS_W as f32 * 0.5, CANVAS_W as f32];
    let mut hlines: Vec<f32> = vec![0.0, CANVAS_H as f32 * 0.5, CANVAS_H as f32];
    for &(ox, oy, ow, oh) in others {
        let x0 = ox as f32;
        let y0 = oy as f32;
        vlines.push(x0);
        vlines.push(x0 + ow as f32 * 0.5);
        vlines.push(x0 + ow as f32);
        hlines.push(y0);
        hlines.push(y0 + oh as f32 * 0.5);
        hlines.push(y0 + oh as f32);
    }
    let mw = bw as f32;
    let mh = bh as f32;
    let fx = cx as f32;
    let fy = cy as f32;
    let v_edges = [fx, fx + mw * 0.5, fx + mw];
    let h_edges = [fy, fy + mh * 0.5, fy + mh];

    // Closest vertical alignment.
    let mut best_dx: Option<f32> = None;
    for &e in &v_edges {
        for &l in &vlines {
            let d = l - e;
            if d.abs() <= threshold && best_dx.is_none_or(|b| d.abs() < b.abs()) {
                best_dx = Some(d);
            }
        }
    }
    // Closest horizontal alignment.
    let mut best_dy: Option<f32> = None;
    for &e in &h_edges {
        for &l in &hlines {
            let d = l - e;
            if d.abs() <= threshold && best_dy.is_none_or(|b| d.abs() < b.abs()) {
                best_dy = Some(d);
            }
        }
    }

    let raw_x = match best_dx {
        Some(d) => cx + d.round() as i32,
        None => cx,
    };
    let raw_y = match best_dy {
        Some(d) => cy + d.round() as i32,
        None => cy,
    };
    let (nx, _) = clamp_xy(bw, bh, raw_x, cy);
    let (_, ny) = clamp_xy(bw, bh, cx, raw_y);

    let mut guides = Vec::new();
    // Guides are only shown when the axis actually snapped and clamping did
    // not pull the box away from the aligned line.
    if best_dx.is_some() && nx == raw_x {
        let edges = [nx as f32, nx as f32 + mw * 0.5, nx as f32 + mw];
        let mut lines: Vec<f32> = Vec::new();
        for &e in &edges {
            for &l in &vlines {
                if (l - e).abs() <= 0.51 && !lines.iter().any(|g| (g - l).abs() < 0.5) {
                    lines.push(l);
                }
            }
        }
        guides.extend(lines.into_iter().map(SnapGuide::Vertical));
    }
    if best_dy.is_some() && ny == raw_y {
        let edges = [ny as f32, ny as f32 + mh * 0.5, ny as f32 + mh];
        let mut lines: Vec<f32> = Vec::new();
        for &e in &edges {
            for &l in &hlines {
                if (l - e).abs() <= 0.51 && !lines.iter().any(|g| (g - l).abs() < 0.5) {
                    lines.push(l);
                }
            }
        }
        guides.extend(lines.into_iter().map(SnapGuide::Horizontal));
    }
    (nx, ny, guides)
}

/// Apply a handle drag to `el`. `start` captures the geometry at gesture
/// start; `delta` is the pointer movement in canvas pixels since then.
/// Returns the new `(x, y, size_px)`.
///
/// Corners scale uniformly (the axis dragged further dominates) around the
/// opposite corner; edge handles scale one dimension around the opposite
/// edge. The resulting box is clamped inside the canvas and the font size is
/// clamped to 8–240 px.
pub fn resize_element(
    project: &Project,
    fonts: &FontStore,
    el: &Element,
    handle: HandleKind,
    start: &ResizeStart,
    delta: (f32, f32),
) -> Option<(i32, i32, u32)> {
    let (dx, dy) = delta;
    if !dx.is_finite() || !dy.is_finite() {
        return None;
    }
    let bw = start.bw.max(1.0);
    let bh = start.bh.max(1.0);
    let sx = handle.fx();
    let sy = handle.fy();
    let dir_x = if sx < 0.5 {
        -1.0
    } else if sx > 0.5 {
        1.0
    } else {
        0.0
    };
    let dir_y = if sy < 0.5 {
        -1.0
    } else if sy > 0.5 {
        1.0
    } else {
        0.0
    };

    let mut ratio = if handle.is_corner() {
        let rw = (bw + dx * dir_x) / bw;
        let rh = (bh + dy * dir_y) / bh;
        if (rw - 1.0).abs() >= (rh - 1.0).abs() {
            rw
        } else {
            rh
        }
    } else if dir_x != 0.0 {
        (bw + dx * dir_x) / bw
    } else {
        (bh + dy * dir_y) / bh
    };
    if !ratio.is_finite() {
        return None;
    }

    // Anchors: the fixed side/corner opposite the dragged handle.
    let anchor_x = if sx == 0.0 {
        start.x as f32 + start.bw
    } else {
        start.x as f32
    };
    let anchor_y = if sy == 0.0 {
        start.y as f32 + start.bh
    } else {
        start.y as f32
    };

    // Cap growth by the space available from the anchor to the canvas edge.
    let start_size = start.size.max(1) as f32;
    let mut cap = MAX_FONT_SIZE as f32 / start_size;
    if dir_x > 0.0 {
        cap = cap.min((CANVAS_W as f32 - anchor_x) / bw);
    } else if dir_x < 0.0 {
        cap = cap.min(anchor_x / bw);
    }
    if dir_y > 0.0 {
        cap = cap.min((CANVAS_H as f32 - anchor_y) / bh);
    } else if dir_y < 0.0 {
        cap = cap.min(anchor_y / bh);
    }
    // Font size scales the box uniformly, so an edge drag also grows the
    // other dimension around the fixed edge. Cap that growth at the canvas
    // so the anchor never has to shift to stay inside the canvas.
    if dir_x == 0.0 {
        cap = cap.min((CANVAS_W as f32 - anchor_x) / bw);
    } else if dir_y == 0.0 {
        cap = cap.min((CANVAS_H as f32 - anchor_y) / bh);
    }
    ratio = ratio.min(cap).max(0.0);

    let new_size = ((start_size * ratio).round() as i64)
        .clamp(MIN_FONT_SIZE as i64, MAX_FONT_SIZE as i64) as u32;
    let mut probe = el.clone();
    probe.style.size_px = new_size;
    let g = element_geometry(project, fonts, &probe)?;
    let nw = g.bounds.2 as f32;
    let nh = g.bounds.3 as f32;
    let new_x = if sx == 1.0 {
        anchor_x
    } else if sx == 0.0 {
        anchor_x - nw
    } else {
        start.x as f32
    };
    let new_y = if sy == 1.0 {
        anchor_y
    } else if sy == 0.0 {
        anchor_y - nh
    } else {
        start.y as f32
    };
    let (x, y) = clamp_xy(
        g.bounds.2,
        g.bounds.3,
        new_x.round() as i32,
        new_y.round() as i32,
    );
    Some((x, y, new_size))
}

/// Screen position of one of the eight selection handles.
pub fn handle_screen_pos(map: &CanvasMap, g: &ElementGeometry, h: HandleKind) -> Pos2 {
    let (x, y, w, hh) = g.bounds;
    map.canvas_to_screen(x as f32 + h.fx() * w as f32, y as f32 + h.fy() * hh as f32)
}

/// The handle under `press` (within the grab radius), nearest first.
pub fn handle_at(map: &CanvasMap, g: &ElementGeometry, press: Pos2) -> Option<HandleKind> {
    let mut best: Option<(f32, HandleKind)> = None;
    for h in HandleKind::ALL {
        let c = handle_screen_pos(map, g, h);
        let dx = (c.x - press.x).abs();
        let dy = (c.y - press.y).abs();
        if dx <= HANDLE_HIT && dy <= HANDLE_HIT {
            let d = dx * dx + dy * dy;
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, h));
            }
        }
    }
    best.map(|(_, h)| h)
}

fn handle_cursor(h: HandleKind) -> CursorIcon {
    match h {
        HandleKind::Nw | HandleKind::Se => CursorIcon::ResizeNwSe,
        HandleKind::Ne | HandleKind::Sw => CursorIcon::ResizeNeSw,
        HandleKind::E | HandleKind::W => CursorIcon::ResizeHorizontal,
        HandleKind::N | HandleKind::S => CursorIcon::ResizeVertical,
    }
}

fn bounds_screen_rect(map: &CanvasMap, g: &ElementGeometry) -> Rect {
    let (bx, by, bw, bh) = g.bounds;
    map.canvas_rect_to_screen(bx as f32, by as f32, bw as f32, bh as f32)
}

// ---------------------------------------------------------------------------
// Painting helpers
// ---------------------------------------------------------------------------

fn dashed_line(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    let total = (b - a).length();
    if total <= 0.5 {
        return;
    }
    let dir = (b - a) / total;
    let dash = 6.0;
    let gap = 4.0;
    let mut t = 0.0;
    while t < total {
        let t2 = (t + dash).min(total);
        painter.line_segment([a + dir * t, a + dir * t2], Stroke::new(1.0, color));
        t += dash + gap;
    }
}

fn paint_tooltip(painter: &egui::Painter, pos: Pos2, text: &str) {
    let font = theme::font_w(11.5, Weight::Medium);
    let galley = painter.layout_no_wrap(text.to_string(), font, theme::TEXT);
    let size = galley.size();
    let rect = Rect::from_min_size(pos, size + Vec2::new(16.0, 10.0));
    painter.rect(
        rect,
        CornerRadius::same(8),
        theme::CARD,
        Stroke::new(1.0, theme::BORDER_STRONG),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + Vec2::new(8.0, 5.0), galley, theme::TEXT);
}

/// Build the rounded screen as a single textured mesh: a triangle fan over the
/// display rectangle plus a one-pixel alpha-feathered rim. Using one mesh
/// instead of separate corner masks avoids seams and paints nothing outside
/// the rounded display opening.
fn rounded_display_mesh(map: &CanvasMap, tex: egui::TextureId, ppp: f32) -> egui::Mesh {
    use egui::epaint::{Mesh, Vertex};

    let r = DISPLAY_RADIUS;
    let cw = CANVAS_W as f32;
    let ch = CANVAS_H as f32;
    // Perimeter points `(x, y, nx, ny)` in canvas units, clockwise around the
    // display: top-left, top-right, bottom-right, bottom-left corner arcs.
    let mut points: Vec<(f32, f32, f32, f32)> = Vec::new();
    let corners = [
        (r, r, std::f32::consts::PI),
        (cw - r, r, 1.5 * std::f32::consts::PI),
        (cw - r, ch - r, 0.0_f32),
        (r, ch - r, 0.5 * std::f32::consts::PI),
    ];
    for (ccx, ccy, start) in corners {
        for i in 0..=DISPLAY_CORNER_SEGMENTS {
            let a =
                start + std::f32::consts::FRAC_PI_2 * (i as f32 / DISPLAY_CORNER_SEGMENTS as f32);
            let (sin_a, cos_a) = a.sin_cos();
            points.push((ccx + r * cos_a, ccy + r * sin_a, cos_a, sin_a));
        }
    }
    let n = points.len();
    // Half of the 1-physical-pixel feather sits on each side of the edge.
    let feather = 0.5 / ppp.max(0.1);
    let mut mesh = Mesh::with_texture(tex);
    mesh.vertices.push(Vertex {
        pos: map.canvas_to_screen(cw * 0.5, ch * 0.5),
        uv: Pos2::new(0.5, 0.5),
        color: Color32::WHITE,
    });
    for &(x, y, nx, ny) in &points {
        let uv = Pos2::new(x / cw, y / ch);
        let base = map.canvas_to_screen(x, y);
        let normal = Vec2::new(nx, ny);
        mesh.vertices.push(Vertex {
            pos: base - normal * feather,
            uv,
            color: Color32::WHITE,
        });
        mesh.vertices.push(Vertex {
            pos: base + normal * feather,
            uv,
            color: Color32::TRANSPARENT,
        });
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let inner_i = 1 + 2 * i as u32;
        let outer_i = inner_i + 1;
        let inner_j = 1 + 2 * j as u32;
        let outer_j = inner_j + 1;
        // Fill fan across the display.
        mesh.indices.extend_from_slice(&[0, inner_i, inner_j]);
        // Feathered rim fading into the glass.
        mesh.indices.extend_from_slice(&[inner_i, outer_i, outer_j]);
        mesh.indices.extend_from_slice(&[inner_i, outer_j, inner_j]);
    }
    mesh
}

/// Paint a subtle square grid across the builder backdrop behind the watch
/// mockup. Grid lines are anchored to the watch canvas so they pan and zoom
/// with it, and the grid follows the theme's light neutral surface.
fn paint_grid(painter: &egui::Painter, area: Rect, map: &CanvasMap) {
    if map.scale <= 0.0 || area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let mut step = GRID_STEP;
    while step * map.scale < 12.0 {
        step *= 2.0;
    }
    let spacing = step * map.scale;
    let first = |origin: f32, lo: f32| ((lo - origin) / spacing).floor() as i64 - 1;
    let last = |origin: f32, hi: f32| ((hi - origin) / spacing).ceil() as i64 + 1;
    let snap = |v: f32| (v - 0.5).round() + 0.5;

    let (ix0, ix1) = (
        first(map.origin.x, area.left()),
        last(map.origin.x, area.right()),
    );
    for ix in ix0..=ix1 {
        let x = map.origin.x + ix as f32 * spacing;
        if x < area.left() - 0.5 || x > area.right() + 0.5 {
            continue;
        }
        let color = if ix.rem_euclid(4) == 0 {
            GRID_MAJOR
        } else {
            GRID_MINOR
        };
        painter.vline(snap(x), area.y_range(), Stroke::new(1.0, color));
    }
    let (iy0, iy1) = (
        first(map.origin.y, area.top()),
        last(map.origin.y, area.bottom()),
    );
    for iy in iy0..=iy1 {
        let y = map.origin.y + iy as f32 * spacing;
        if y < area.top() - 0.5 || y > area.bottom() + 0.5 {
            continue;
        }
        let color = if iy.rem_euclid(4) == 0 {
            GRID_MAJOR
        } else {
            GRID_MINOR
        };
        painter.hline(area.x_range(), snap(y), Stroke::new(1.0, color));
    }
}

/// Paint the watch case only (no straps): a dark aluminium rounded case with a
/// machined rim, black glass bezel, digital crown with an orange accent ring
/// and a side button. The live face is drawn inside the display opening.
fn paint_mockup(painter: &egui::Painter, map: &CanvasMap, tl: Pos2, b: &BuilderState) {
    let s = map.scale;
    let px = |x: f32, y: f32| Pos2::new(tl.x + x * s, tl.y + y * s);
    let rect =
        |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(px(x, y), Vec2::new(w * s, h * s));
    let rad = |r: f32| CornerRadius::same((r * s).round().clamp(0.0, 255.0) as u8);

    // Side hardware, painted first so its base tucks under the case edge.
    let hardware = Color32::from_rgb(0x2B, 0x2B, 0x31);
    let hardware_edge = Stroke::new(
        (1.0 * s).clamp(1.0, 2.0),
        Color32::from_rgb(0x49, 0x49, 0x53),
    );
    // Side button.
    painter.rect(
        rect(CASE_W - 2.0, 176.0, 6.5, 64.0),
        rad(3.0),
        hardware,
        hardware_edge,
        StrokeKind::Inside,
    );
    // Digital crown.
    painter.rect(
        rect(CASE_W - 2.0, 62.0, CROWN_OUT + 2.0, 50.0),
        rad(9.0),
        Color32::from_rgb(0x35, 0x35, 0x3C),
        hardware_edge,
        StrokeKind::Inside,
    );
    // Crown knurling: alternating dark and light ridges.
    let ridge_dark = Stroke::new(
        (1.2 * s).clamp(1.0, 2.2),
        Color32::from_rgb(0x1B, 0x1B, 0x20),
    );
    let ridge_light = Stroke::new(
        (1.0 * s).clamp(1.0, 1.6),
        Color32::from_rgb(0x58, 0x58, 0x63),
    );
    for i in 0..9 {
        let y = 67.5 + i as f32 * 4.8;
        painter.line_segment(
            [px(CASE_W + 5.0, y), px(CASE_W + CROWN_OUT - 0.5, y)],
            ridge_dark,
        );
        painter.line_segment(
            [
                px(CASE_W + 5.0, y + 2.2),
                px(CASE_W + CROWN_OUT - 0.5, y + 2.2),
            ],
            ridge_light,
        );
    }
    // Thin orange accent ring at the crown base.
    painter.rect_filled(
        rect(CASE_W + 1.0, 65.0, 3.0, 44.0),
        rad(1.5),
        Color32::from_rgb(0xFF, 0x7A, 0x2B),
    );

    // Case: dark silhouette, bright machined rim, brushed body.
    painter.rect_filled(
        rect(0.0, 0.0, CASE_W, CASE_H),
        rad(CASE_RADIUS),
        Color32::from_rgb(0x15, 0x15, 0x18),
    );
    painter.rect_filled(
        rect(2.0, 2.0, CASE_W - 4.0, CASE_H - 4.0),
        rad(CASE_RADIUS - 2.0),
        Color32::from_rgb(0x55, 0x55, 0x5F),
    );
    painter.rect_filled(
        rect(4.0, 4.0, CASE_W - 8.0, CASE_H - 8.0),
        rad(CASE_RADIUS - 4.0),
        Color32::from_rgb(0x23, 0x23, 0x28),
    );
    // Soft inner glint along the body edge.
    painter.rect_stroke(
        rect(4.6, 4.6, CASE_W - 9.2, CASE_H - 9.2),
        rad(CASE_RADIUS - 4.6),
        Stroke::new((1.0 * s).clamp(1.0, 1.8), Color32::from_white_alpha(22)),
        StrokeKind::Inside,
    );

    // Black glass front.
    painter.rect_filled(
        rect(8.0, 8.0, CASE_W - 16.0, CASE_H - 16.0),
        rad(CASE_RADIUS - 8.0),
        GLASS,
    );
    painter.rect_stroke(
        rect(8.5, 8.5, CASE_W - 17.0, CASE_H - 17.0),
        rad(CASE_RADIUS - 8.5),
        Stroke::new(1.0, Color32::from_white_alpha(16)),
        StrokeKind::Inside,
    );

    // Display: the live face clipped to a rounded rectangle concentric with
    // the glass and case, so the screen stays inside the bezel.
    let display_rect = map.canvas_rect_to_screen(0.0, 0.0, CANVAS_W as f32, CANVAS_H as f32);
    let fallback = Rgb565::from_hex(&b.project.background.fallback_colour)
        .unwrap_or(Rgb565::BLACK)
        .to_rgb8();
    let display_radius = (DISPLAY_RADIUS * s).round().clamp(0.0, 255.0) as u8;
    painter.rect_filled(
        display_rect,
        CornerRadius::same(display_radius),
        Color32::from_rgb(fallback[0], fallback[1], fallback[2]),
    );
    if let Some(tex) = &b.face_tex {
        let mesh = rounded_display_mesh(map, tex.id(), painter.ctx().pixels_per_point());
        painter.add(Shape::mesh(mesh));
    }
}

// ---------------------------------------------------------------------------
// Post-borrow actions and keyboard commands
// ---------------------------------------------------------------------------

enum CanvasPost {
    Undo,
    Redo,
    Save,
    Action(ActionKind),
}

#[derive(Default)]
struct Cmds {
    undo: bool,
    redo: bool,
    save: bool,
    action: Option<ActionKind>,
    zoom_in: bool,
    zoom_out: bool,
    zoom_fit: bool,
    duplicate: bool,
    delete: bool,
    escape: bool,
    nudge: Option<(i32, i32)>,
    z_up: bool,
    z_down: bool,
}

/// Map the pointer drag start onto a handle gesture or a body move.
fn start_drag_at(b: &mut BuilderState, map: &CanvasMap, press: Pos2, shift: bool) {
    let (cx, cy) = map.screen_to_canvas(press);
    if b.read_only.is_none() {
        if let Some(sel) = b.selected_element().cloned() {
            if let Some(g) = element_geometry(&b.project, &b.fonts, &sel) {
                if let Some(handle) = handle_at(map, &g, press) {
                    b.begin_tx();
                    b.drag = Some(DragState::Resize {
                        id: sel.id.clone(),
                        handle,
                        press_screen: press,
                        start: ResizeStart {
                            x: sel.x,
                            y: sel.y,
                            bw: g.bounds.2 as f32,
                            bh: g.bounds.3 as f32,
                            size: sel.style.size_px,
                        },
                        moved: false,
                    });
                    return;
                }
            }
        }
    }
    let hits = elements_at(&b.project, &b.fonts, (cx, cy));
    let Some(id) = choose_hit(&hits, b.selection.as_deref(), shift) else {
        return;
    };
    if b.selection.as_deref() != Some(id.as_str()) {
        b.selection = Some(id.clone());
        b.el_hex = None;
        b.el_fit_error = None;
        b.rename_buf = None;
        b.el_rename_id = None;
        b.el_rename_buf = None;
    }
    if b.read_only.is_some() {
        return;
    }
    if let Some(el) = b.project.elements.iter().find(|e| e.id == id).cloned() {
        if let Some(g) = element_geometry(&b.project, &b.fonts, &el) {
            b.begin_tx();
            b.drag = Some(DragState::Move {
                id,
                press_screen: press,
                start_x: el.x,
                start_y: el.y,
                bw: g.bounds.2 as f32,
                bh: g.bounds.3 as f32,
                moved: false,
            });
        }
    }
}

/// Advance an active drag with the current pointer position (screen).
fn advance_drag(b: &mut BuilderState, cur: Pos2, scale: f32, alt: bool) {
    let Some(mut drag) = b.drag.take() else {
        return;
    };
    drag.set_moved();
    match &drag {
        DragState::Move {
            id,
            press_screen,
            start_x,
            start_y,
            bw,
            bh,
            ..
        } => {
            let raw_x = *start_x + ((cur.x - press_screen.x) / scale).round() as i32;
            let raw_y = *start_y + ((cur.y - press_screen.y) / scale).round() as i32;
            let others = other_bounds(&b.project, &b.fonts, id);
            let (nx, ny, guides) = snap_move(
                raw_x,
                raw_y,
                *bw as u32,
                *bh as u32,
                &others,
                SNAP_PX / scale.max(0.01),
                alt,
            );
            let idc = id.clone();
            b.edit_live(|p| {
                if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                    e.x = nx;
                    e.y = ny;
                }
            });
            b.guides = guides;
        }
        DragState::Resize {
            id,
            handle,
            press_screen,
            start,
            ..
        } => {
            let delta = (
                (cur.x - press_screen.x) / scale,
                (cur.y - press_screen.y) / scale,
            );
            let idc = id.clone();
            let handle = *handle;
            let start_c = start.clone();
            if let Some(el) = b.project.elements.iter().find(|e| e.id == idc).cloned() {
                if let Some((x, y, size)) =
                    resize_element(&b.project, &b.fonts, &el, handle, &start_c, delta)
                {
                    if x != el.x || y != el.y || size != el.style.size_px {
                        b.edit_live(|p| {
                            if let Some(e) = p.elements.iter_mut().find(|e| e.id == idc) {
                                e.x = x;
                                e.y = y;
                                e.style.size_px = size;
                            }
                        });
                    }
                }
            }
        }
    }
    b.drag = Some(drag);
}

impl WatchFaceApp {
    /// Draw and interact with the Builder centre area (mockup canvas plus the
    /// thin status strip underneath).
    pub fn show_canvas(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect().intersect(ui.clip_rect());
        if full.width() < 20.0 || full.height() < 80.0 {
            return;
        }
        let status_h = 44.0_f32;
        let status_rect =
            Rect::from_min_max(Pos2::new(full.left(), full.bottom() - status_h), full.max);
        let top_area =
            Rect::from_min_max(full.min, Pos2::new(full.right(), full.bottom() - status_h));
        let mut post: Vec<CanvasPost> = Vec::new();

        if let Some(b) = self.builder.as_mut() {
            let dialog_open = !matches!(b.dialog, BuilderDialog::None);
            let space_down =
                !ctx.egui_wants_keyboard_input() && ui.input(|i| i.key_down(Key::Space));

            // -- layout -----------------------------------------------------
            let fit_scale = ((top_area.width() * 0.90) / MOCKUP_W)
                .min((top_area.height() * 0.88) / MOCKUP_H)
                .max(0.05);
            let scale = fit_scale * b.zoom.mult();
            let pan_limit = |sc: f32, fit: bool| -> Vec2 {
                let extra = if fit { 0.0 } else { 80.0 };
                let lx = (((MOCKUP_W * sc - top_area.width()) * 0.5).max(0.0)) + extra;
                let ly = (((MOCKUP_H * sc - top_area.height()) * 0.5).max(0.0)) + extra;
                Vec2::new(lx, ly)
            };
            {
                let lim = pan_limit(scale, b.zoom.is_fit());
                if b.zoom.is_fit() {
                    b.zoom.pan = Vec2::ZERO;
                } else {
                    b.zoom.pan.x = b.zoom.pan.x.clamp(-lim.x, lim.x);
                    b.zoom.pan.y = b.zoom.pan.y.clamp(-lim.y, lim.y);
                }
            }
            let centre = top_area.center() + b.zoom.pan;
            let mockup_tl = Pos2::new(
                centre.x - MOCKUP_W * 0.5 * scale,
                centre.y - MOCKUP_H * 0.5 * scale,
            );
            let origin = Pos2::new(mockup_tl.x + BEZEL * scale, mockup_tl.y + BEZEL * scale);
            let map = CanvasMap { origin, scale };

            let bar_w = 288.0_f32;
            let bar_h = 36.0_f32;
            let bar_rect = Rect::from_min_size(
                Pos2::new(
                    (top_area.right() - 12.0 - bar_w).max(top_area.left() + 4.0),
                    (top_area.bottom() - 10.0 - bar_h).max(top_area.top() + 4.0),
                ),
                Vec2::new(bar_w, bar_h),
            );

            // Register the canvas surface first; the zoom bar widgets added
            // later sit above it and win pointer interaction.
            let canvas_resp = ui.interact(
                top_area,
                Id::unique("canvas_surface"),
                Sense::click_and_drag(),
            );

            // -- painting ---------------------------------------------------
            let painter = ui
                .painter()
                .with_clip_rect(top_area.intersect(ui.clip_rect()));
            paint_grid(&painter, top_area, &map);
            paint_mockup(&painter, &map, mockup_tl, b);
            let display_rect =
                map.canvas_rect_to_screen(0.0, 0.0, CANVAS_W as f32, CANVAS_H as f32);

            // Hover outline for an unselected element.
            if !dialog_open && b.drag.is_none() {
                if let Some(hid) = b.hover.clone() {
                    if b.selection.as_deref() != Some(hid.as_str()) {
                        if let Some(el) = b.project.elements.iter().find(|e| e.id == hid) {
                            if let Some(g) = element_geometry(&b.project, &b.fonts, el) {
                                painter.rect_stroke(
                                    bounds_screen_rect(&map, &g).expand(1.5),
                                    CornerRadius::same(2),
                                    Stroke::new(1.0, theme::accent_alpha(110)),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                    }
                }
            }

            // Selection outline, handles and colon hint.
            if let Some(sel) = b.selected_element().cloned() {
                if let Some(g) = element_geometry(&b.project, &b.fonts, &sel) {
                    painter.rect_stroke(
                        bounds_screen_rect(&map, &g),
                        CornerRadius::same(1),
                        Stroke::new(1.5, theme::ACCENT),
                        StrokeKind::Middle,
                    );
                    if b.read_only.is_none() {
                        for h in HandleKind::ALL {
                            let c = handle_screen_pos(&map, &g, h);
                            let hr = Rect::from_center_size(c, Vec2::splat(HANDLE_SIZE));
                            painter.rect_filled(
                                hr.expand(1.0),
                                CornerRadius::same(1),
                                Color32::from_black_alpha(70),
                            );
                            painter.rect(
                                hr,
                                CornerRadius::same(1),
                                Color32::WHITE,
                                Stroke::new(1.5, theme::ACCENT),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if sel.time_spec().layout == TimeLayout::Row {
                        let gap_l = (g.positions[1].0 + g.cell_w as i32) as f32;
                        let gap_r = g.positions[2].0 as f32;
                        let mid_x = (gap_l + gap_r) * 0.5;
                        let mid_y = g.positions[0].1 as f32 + g.cell_h as f32 * 0.5;
                        let c = map.canvas_to_screen(mid_x, mid_y);
                        let dot = theme::accent_alpha(120);
                        painter.circle_filled(Pos2::new(c.x, c.y - 7.0), 2.2, dot);
                        painter.circle_filled(Pos2::new(c.x, c.y + 7.0), 2.2, dot);
                    }
                }
            }

            // Snap guides.
            if b.drag.is_some() && !b.guides.is_empty() {
                let col = theme::accent_alpha(200);
                for g in &b.guides {
                    match *g {
                        SnapGuide::Vertical(x) => {
                            let sx = origin.x + x * scale;
                            dashed_line(
                                &painter,
                                Pos2::new(sx, top_area.top()),
                                Pos2::new(sx, top_area.bottom()),
                                col,
                            );
                        }
                        SnapGuide::Horizontal(y) => {
                            let sy = origin.y + y * scale;
                            dashed_line(
                                &painter,
                                Pos2::new(top_area.left(), sy),
                                Pos2::new(top_area.right(), sy),
                                col,
                            );
                        }
                    }
                }
            }

            // Size tooltip while resizing.
            if let Some(DragState::Resize {
                id, moved: true, ..
            }) = &b.drag
            {
                if let Some(el) = b.project.elements.iter().find(|e| e.id == *id) {
                    if let Some(g) = element_geometry(&b.project, &b.fonts, el) {
                        let txt =
                            format!("{} px · {} × {}", el.style.size_px, g.bounds.2, g.bounds.3);
                        if let Some(cur) = ui.input(|i| i.pointer.latest_pos()) {
                            let x = (cur.x + 16.0)
                                .min(top_area.right() - 170.0)
                                .max(top_area.left() + 4.0);
                            let y = (cur.y + 18.0)
                                .min(top_area.bottom() - 32.0)
                                .max(top_area.top() + 4.0);
                            paint_tooltip(&painter, Pos2::new(x, y), &txt);
                        }
                    }
                }
            }

            // Empty-state hint.
            if b.project.elements.is_empty() {
                let font = theme::font_w(13.0, Weight::Medium);
                let galley = painter.layout_no_wrap(
                    "Add an element from the left".to_string(),
                    font,
                    theme::TEXT,
                );
                let size = galley.size();
                let pill =
                    Rect::from_center_size(display_rect.center(), size + Vec2::new(28.0, 18.0));
                painter.rect_filled(
                    pill.translate(Vec2::new(0.0, 2.0)),
                    CornerRadius::same(12),
                    Color32::from_black_alpha(36),
                );
                painter.rect(
                    pill,
                    CornerRadius::same(12),
                    Color32::from_rgba_unmultiplied(0xF9, 0xF9, 0xFF, 244),
                    Stroke::new(1.0, theme::BORDER),
                    StrokeKind::Inside,
                );
                painter.galley(pill.min + Vec2::new(14.0, 9.0), galley, theme::TEXT);
            }

            // Floating zoom bar background + soft shadow.
            painter.rect_filled(
                bar_rect.translate(Vec2::new(0.0, 3.0)).expand(1.0),
                CornerRadius::same(20),
                Color32::from_black_alpha(24),
            );
            painter.rect(
                bar_rect,
                CornerRadius::same(18),
                theme::PANEL,
                Stroke::new(1.0, theme::BORDER),
                StrokeKind::Inside,
            );

            // -- zoom bar widgets (drawn above the canvas surface) ----------
            scope_at(
                ui,
                bar_rect.shrink2(Vec2::new(8.0, 0.0)),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                    if theme::icon_button(ui, Icon::Minus, 28.0, "Zoom out (Ctrl+-)").clicked() {
                        b.zoom.zoom_out();
                    }
                    ui.add_sized(
                        Vec2::new(46.0, 28.0),
                        egui::Label::new(
                            RichText::new(format!("{} %", b.zoom.percent()))
                                .font(theme::font_w(12.5, Weight::Medium))
                                .color(theme::TEXT),
                        ),
                    );
                    if theme::icon_button(ui, Icon::Plus, 28.0, "Zoom in (Ctrl+=)").clicked() {
                        b.zoom.zoom_in();
                    }
                    let fit_kind = if b.zoom.is_fit() {
                        BtnKind::Primary
                    } else {
                        BtnKind::Secondary
                    };
                    if theme::button_sized(ui, Vec2::new(42.0, 28.0), None, "Fit", fit_kind)
                        .on_hover_text("Fit to view (Ctrl+0)")
                        .clicked()
                    {
                        b.zoom.fit();
                    }
                    ui.add_space(4.0);
                    let (sep, _) = ui.allocate_exact_size(Vec2::new(1.0, 20.0), Sense::hover());
                    ui.painter().vline(
                        sep.center().x,
                        sep.y_range(),
                        Stroke::new(1.0, theme::BORDER),
                    );
                    ui.add_space(4.0);
                    theme::icon_widget(ui, Icon::Clock, 15.0, theme::MUTED)
                        .on_hover_text("Preview time (never stored in the pack)");

                    let (hh, mm) = b.project.preview_time_hm();
                    let mut text = b
                        .preview_time_edit
                        .take()
                        .unwrap_or_else(|| format_preview_time(hh, mm));
                    let te = ui.add(
                        TextEdit::singleline(&mut text)
                            .id(Id::unique("preview_time_edit"))
                            .desired_width(48.0)
                            .char_limit(5)
                            .hint_text("HH:MM")
                            .margin(Margin::symmetric(6, 4))
                            .align(Align2::CENTER_CENTER),
                    );
                    if b.preview_time_focus {
                        te.request_focus();
                        b.preview_time_focus = false;
                    }
                    if te.lost_focus() {
                        if let Some((h, m)) = parse_preview_time(&text) {
                            let s = format_preview_time(h, m);
                            if s != format_preview_time(hh, mm) {
                                b.edit(|p| p.preview_time = s);
                            }
                        }
                        // Invalid input resets to the stored preview time.
                    } else {
                        b.preview_time_edit = Some(text);
                    }
                },
            );

            // -- panning (middle drag or Space+drag when zoomed past Fit) ----
            if !dialog_open {
                let in_area = ui
                    .input(|i| i.pointer.hover_pos())
                    .is_some_and(|p| top_area.contains(p) && !bar_rect.contains(p));
                let middle_pressed = ui.input(|i| i.pointer.button_pressed(PointerButton::Middle));
                let primary_pressed =
                    ui.input(|i| i.pointer.button_pressed(PointerButton::Primary));
                if !b.panning
                    && in_area
                    && !b.zoom.is_fit()
                    && (middle_pressed || (space_down && primary_pressed))
                {
                    b.panning = true;
                }
                if b.panning {
                    let still = ui.input(|i| {
                        i.pointer.middle_down() || (space_down && i.pointer.primary_down())
                    });
                    if still {
                        let d = ui.input(|i| i.pointer.delta());
                        b.zoom.pan += d;
                    } else {
                        b.panning = false;
                    }
                }
            } else {
                b.panning = false;
            }

            // -- drag start --------------------------------------------------
            if !dialog_open
                && canvas_resp.drag_started_by(PointerButton::Primary)
                && !b.panning
                && !space_down
                && b.drag.is_none()
            {
                if let Some(press) = ui.input(|i| i.pointer.press_origin()) {
                    if top_area.contains(press) && !bar_rect.contains(press) {
                        let shift = ui.input(|i| i.modifiers.shift);
                        start_drag_at(b, &map, press, shift);
                    }
                }
            }

            // -- active drag -------------------------------------------------
            if b.drag.is_some() {
                let primary_down = ui.input(|i| i.pointer.primary_down());
                let stopped = canvas_resp.drag_stopped_by(PointerButton::Primary);
                if !primary_down || stopped {
                    b.commit_tx();
                    b.guides.clear();
                    b.drag = None;
                } else if canvas_resp.dragged_by(PointerButton::Primary) || canvas_resp.dragged() {
                    let cur = ui
                        .input(|i| i.pointer.interact_pos().or(i.pointer.latest_pos()))
                        .or_else(|| {
                            b.drag.as_ref().map(|d| match d {
                                DragState::Move { press_screen, .. }
                                | DragState::Resize { press_screen, .. } => *press_screen,
                            })
                        });
                    if let Some(cur) = cur {
                        let alt = ui.input(|i| i.modifiers.alt);
                        advance_drag(b, cur, scale, alt);
                    }
                }
                if let Some(d) = &b.drag {
                    match d {
                        DragState::Move { .. } => ctx.set_cursor_icon(CursorIcon::Grabbing),
                        DragState::Resize { handle, .. } => {
                            ctx.set_cursor_icon(handle_cursor(*handle))
                        }
                    }
                }
            }

            // -- hover + cursor ----------------------------------------------
            if !dialog_open && b.drag.is_none() {
                let ptr = ui.input(|i| i.pointer.hover_pos());
                if b.panning {
                    ctx.set_cursor_icon(CursorIcon::Grabbing);
                    b.hover = None;
                } else {
                    match ptr {
                        Some(pos) if top_area.contains(pos) && !bar_rect.contains(pos) => {
                            let (cx, cy) = map.screen_to_canvas(pos);
                            let mut hover: Option<String> = None;
                            let mut cursor = CursorIcon::Default;
                            if b.read_only.is_none() {
                                if let Some(sel) = b.selected_element() {
                                    if let Some(g) = element_geometry(&b.project, &b.fonts, sel) {
                                        if let Some(h) = handle_at(&map, &g, pos) {
                                            hover = Some(sel.id.clone());
                                            cursor = handle_cursor(h);
                                        }
                                    }
                                }
                            }
                            if hover.is_none() {
                                let hits = elements_at(&b.project, &b.fonts, (cx, cy));
                                if let Some(top) = hits.first() {
                                    hover = Some(top.clone());
                                    cursor = CursorIcon::Move;
                                }
                            }
                            b.hover = hover;
                            ctx.set_cursor_icon(cursor);
                        }
                        _ => {
                            b.hover = None;
                        }
                    }
                }
            } else if dialog_open {
                b.hover = None;
            }

            // -- click selection ---------------------------------------------
            if !dialog_open
                && !b.panning
                && b.drag.is_none()
                && !space_down
                && canvas_resp.clicked()
            {
                if let Some(pos) = canvas_resp.interact_pointer_pos() {
                    if !bar_rect.contains(pos) {
                        let (cx, cy) = map.screen_to_canvas(pos);
                        let inside = (0.0..CANVAS_W as f32).contains(&cx)
                            && (0.0..CANVAS_H as f32).contains(&cy);
                        let hits = if inside {
                            elements_at(&b.project, &b.fonts, (cx, cy))
                        } else {
                            Vec::new()
                        };
                        let shift = ui.input(|i| i.modifiers.shift);
                        let new_sel = choose_hit(&hits, b.selection.as_deref(), shift);
                        if b.selection != new_sel {
                            b.selection = new_sel;
                            b.el_hex = None;
                            b.el_fit_error = None;
                            b.rename_buf = None;
                            b.el_rename_id = None;
                            b.el_rename_buf = None;
                            b.el_rename_error = None;
                        }
                    }
                }
            }

            // -- Ctrl+wheel zoom ---------------------------------------------
            if !dialog_open {
                let over_canvas = ui
                    .input(|i| i.pointer.hover_pos())
                    .is_some_and(|p| top_area.contains(p) && !bar_rect.contains(p));
                if over_canvas {
                    let zd = ui.input(|i| i.zoom_delta());
                    if (zd - 1.0).abs() > 0.001 {
                        let mult = (b.zoom.mult() * zd).clamp(ZOOM_MIN, ZOOM_MAX);
                        b.zoom.set_mult(mult);
                    }
                }
            }

            // -- keyboard shortcuts ------------------------------------------
            if !dialog_open && !ctx.egui_wants_keyboard_input() {
                let mut c = Cmds::default();
                ui.input(|i| {
                    let cmd = i.modifiers.command;
                    let shift = i.modifiers.shift;
                    let alt = i.modifiers.alt;
                    if cmd && i.key_pressed(Key::Z) {
                        if shift {
                            c.redo = true;
                        } else {
                            c.undo = true;
                        }
                    }
                    if cmd && i.key_pressed(Key::Y) {
                        c.redo = true;
                    }
                    if cmd && i.key_pressed(Key::S) {
                        c.save = true;
                    }
                    if cmd && i.key_pressed(Key::E) {
                        c.action = Some(ActionKind::Export);
                    }
                    if cmd && i.key_pressed(Key::R) {
                        c.action = Some(ActionKind::Render);
                    }
                    if cmd && i.key_pressed(Key::U) && dawatchface_ble::upload_supported() {
                        c.action = Some(ActionKind::Upload);
                    }
                    if cmd && i.key_pressed(Key::D) {
                        c.duplicate = true;
                    }
                    if cmd && (i.key_pressed(Key::Equals) || i.key_pressed(Key::Plus)) {
                        c.zoom_in = true;
                    }
                    if cmd && i.key_pressed(Key::Minus) {
                        c.zoom_out = true;
                    }
                    if cmd && i.key_pressed(Key::Num0) {
                        c.zoom_fit = true;
                    }
                    if i.key_pressed(Key::Escape) {
                        c.escape = true;
                    }
                    if !cmd && !alt {
                        if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                            c.delete = true;
                        }
                        let step = if shift { 10 } else { 1 };
                        if i.key_pressed(Key::ArrowLeft) {
                            c.nudge = Some((-step, 0));
                        }
                        if i.key_pressed(Key::ArrowRight) {
                            c.nudge = Some((step, 0));
                        }
                        if i.key_pressed(Key::ArrowUp) {
                            c.nudge = Some((0, -step));
                        }
                        if i.key_pressed(Key::ArrowDown) {
                            c.nudge = Some((0, step));
                        }
                    }
                    if alt && i.key_pressed(Key::ArrowUp) {
                        c.z_up = true;
                    }
                    if alt && i.key_pressed(Key::ArrowDown) {
                        c.z_down = true;
                    }
                });

                if c.zoom_in {
                    b.zoom.zoom_in();
                }
                if c.zoom_out {
                    b.zoom.zoom_out();
                }
                if c.zoom_fit {
                    b.zoom.fit();
                }
                if c.escape
                    && b.rename_buf.is_none()
                    && b.el_rename_buf.is_none()
                    && b.drag.is_none()
                {
                    b.selection = None;
                    b.el_hex = None;
                    b.el_fit_error = None;
                    b.guides.clear();
                }
                if c.undo {
                    post.push(CanvasPost::Undo);
                }
                if c.redo {
                    post.push(CanvasPost::Redo);
                }
                if c.save {
                    post.push(CanvasPost::Save);
                }
                if let Some(kind) = c.action {
                    post.push(CanvasPost::Action(kind));
                }

                // Direct mutations (ignored for read-only projects).
                if b.read_only.is_none() {
                    if let Some((dx, dy)) = c.nudge {
                        if let Some(sel) = b.selected_element().cloned() {
                            if let Some(g) = element_geometry(&b.project, &b.fonts, &sel) {
                                let (nx, ny) =
                                    clamp_xy(g.bounds.2, g.bounds.3, sel.x + dx, sel.y + dy);
                                if nx != sel.x || ny != sel.y {
                                    let id = sel.id.clone();
                                    b.edit(|p| {
                                        if let Some(e) = p.elements.iter_mut().find(|e| e.id == id)
                                        {
                                            e.x = nx;
                                            e.y = ny;
                                        }
                                    });
                                    b.guides.clear();
                                }
                            }
                        }
                    }
                    if c.delete {
                        if let Some(id) = b.selection.clone() {
                            b.delete_element(&id);
                        }
                    }
                    if c.duplicate {
                        if let Some(id) = b.selection.clone() {
                            b.duplicate_element(&id);
                        }
                    }
                    if let Some(id) = b.selection.clone() {
                        if c.z_up {
                            b.move_element_z(&id, true);
                        }
                        if c.z_down {
                            b.move_element_z(&id, false);
                        }
                    }
                }
            }

            // -- status strip ------------------------------------------------
            {
                let sp = ui.painter().with_clip_rect(full);
                sp.rect_filled(status_rect, CornerRadius::ZERO, theme::TOPBAR);
                sp.hline(
                    status_rect.x_range(),
                    status_rect.top() + 0.5,
                    Stroke::new(1.0, theme::BORDER),
                );
                let left_text = if let Some(sel) = b.selected_element() {
                    match element_geometry(&b.project, &b.fonts, sel) {
                        Some(g) => format!(
                            "{} · {}, {} · {} × {} px",
                            sel.name, g.bounds.0, g.bounds.1, g.bounds.2, g.bounds.3
                        ),
                        None => format!("{} · geometry unavailable", sel.name),
                    }
                } else {
                    format!("Canvas {} × {} px", CANVAS_W, CANVAS_H)
                };
                sp.text(
                    Pos2::new(status_rect.left() + 14.0, status_rect.center().y),
                    Align2::LEFT_CENTER,
                    left_text,
                    theme::font(12.0),
                    theme::MUTED,
                );

                let right_w = 440.0_f32.min((status_rect.width() - 300.0).max(140.0));
                let right_rect = Rect::from_min_max(
                    Pos2::new(status_rect.right() - right_w - 8.0, status_rect.top() + 1.0),
                    Pos2::new(status_rect.right() - 8.0, status_rect.bottom()),
                );
                let mut open_issues: Option<Vec<dawatchface_core::error::Issue>> = None;
                scope_at(ui, right_rect, Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    match b.comp.as_ref() {
                        None => {
                            ui.add(egui::Spinner::new().size(12.0).color(theme::MUTED));
                            ui.add(egui::Label::new(
                                RichText::new("Computing…")
                                    .font(theme::font(12.0))
                                    .color(theme::MUTED),
                            ));
                        }
                        Some(comp) => {
                            if !comp.issues.is_empty() {
                                let n = comp.issues.len();
                                let label = format!("{n} issue{}", if n == 1 { "" } else { "s" });
                                let font = theme::font_w(12.0, Weight::Medium);
                                let tw = ui
                                    .painter()
                                    .layout_no_wrap(label.clone(), font.clone(), theme::WARN)
                                    .size()
                                    .x;
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(tw + 36.0, 28.0),
                                    Sense::click(),
                                );
                                let p = ui.painter();
                                if resp.hovered() {
                                    p.rect_filled(r, CornerRadius::same(7), theme::WARN_SOFT);
                                }
                                theme::paint_icon(
                                    p,
                                    Rect::from_center_size(
                                        Pos2::new(r.left() + 12.0, r.center().y),
                                        Vec2::splat(15.0),
                                    ),
                                    Icon::Warning,
                                    theme::WARN,
                                );
                                p.text(
                                    Pos2::new(r.left() + 24.0, r.center().y),
                                    Align2::LEFT_CENTER,
                                    &label,
                                    font,
                                    theme::WARN,
                                );
                                if resp.has_focus() {
                                    p.rect_stroke(
                                        r,
                                        CornerRadius::same(7),
                                        Stroke::new(1.5, theme::WARN),
                                        StrokeKind::Inside,
                                    );
                                }
                                let hovered = resp.hovered();
                                let clicked = resp.clicked();
                                if hovered {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                if clicked {
                                    open_issues = Some(comp.issues.clone());
                                }
                                let _ = resp.on_hover_text("Click to view validation issues");
                            } else if comp.pack.is_none() {
                                ui.add(egui::Spinner::new().size(12.0).color(theme::MUTED));
                                ui.add(egui::Label::new(
                                    RichText::new("Computing.")
                                        .font(theme::font(12.0))
                                        .color(theme::MUTED),
                                ));
                            }
                        }
                    }
                });
                if let Some(issues) = open_issues {
                    b.dialog = BuilderDialog::Issues {
                        heading: "Validation issues".to_string(),
                        offer_auto_fit: BuilderState::only_background_blocker(&issues),
                        issues,
                        action: None,
                        message: None,
                    };
                }
            }
        }

        // -- actions that need &mut self outside the builder borrow ----------
        for p in post {
            match p {
                CanvasPost::Undo => self.undo_builder(&ctx),
                CanvasPost::Redo => self.redo_builder(&ctx),
                CanvasPost::Save => {
                    let editable = self.builder.as_ref().is_some_and(|b| b.read_only.is_none());
                    if self.save_builder_now() && editable {
                        self.toast_success("Project saved.");
                    }
                }
                CanvasPost::Action(kind) => self.run_action(&ctx, kind),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dawatchface_core::face::new_time_element;

    fn fixture() -> (Project, FontStore) {
        let fonts = FontStore::new_bundled();
        let mut p = Project::new("Test");
        let el = new_time_element(&p, &fonts);
        p.elements.push(el);
        (p, fonts)
    }

    #[test]
    fn canvas_map_round_trips_points_and_rects() {
        let map = CanvasMap {
            origin: Pos2::new(120.5, 80.25),
            scale: 1.75,
        };
        let s = map.canvas_to_screen(37.0, 201.0);
        let (cx, cy) = map.screen_to_canvas(s);
        assert!((cx - 37.0).abs() < 1e-4);
        assert!((cy - 201.0).abs() < 1e-4);
        let r = map.canvas_rect_to_screen(10.0, 20.0, 240.0, 296.0);
        assert!((r.width() - 240.0 * 1.75).abs() < 1e-3);
        assert!((r.height() - 296.0 * 1.75).abs() < 1e-3);
        assert_eq!(map.screen_to_canvas(r.min), (10.0, 20.0));
    }

    #[test]
    fn rounded_display_mesh_stays_inside_the_rounded_screen() {
        let map = CanvasMap {
            origin: Pos2::new(100.0, 50.0),
            scale: 2.0,
        };
        let mesh = rounded_display_mesh(&map, egui::TextureId::Managed(0), 1.0);
        let r = DISPLAY_RADIUS;
        let cw = CANVAS_W as f32;
        let ch = CANVAS_H as f32;
        // Every vertex must lie within the rounded display rectangle; only
        // the outer feather vertices may sit by half a feather outside it.
        for (i, v) in mesh.vertices.iter().enumerate() {
            let (x, y) = map.screen_to_canvas(v.pos);
            let cx = x.clamp(r, cw - r);
            let cy = y.clamp(r, ch - r);
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let limit = if i == 0 {
                0.0
            } else if (i - 1) % 2 == 0 {
                r + 1e-3
            } else {
                r + 0.5 / map.scale + 1e-3
            };
            assert!(
                d <= limit,
                "vertex {i} at ({x}, {y}) is {d} from the corner"
            );
            assert!(
                (0.0..=1.0).contains(&v.uv.x) && (0.0..=1.0).contains(&v.uv.y),
                "vertex {i} has uv outside the texture"
            );
        }
        // The square corner of the display rectangle lies outside the
        // rounded screen, so nothing is painted over the case there.
        let square_corner_dist = (r * r + r * r).sqrt();
        assert!(square_corner_dist > r);
        assert!(mesh.indices.len() % 3 == 0);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len())
        );
    }

    #[test]
    fn hit_testing_prefers_topmost_and_has_tolerance() {
        let (mut p, fonts) = fixture();
        let base = p.elements[0].clone();
        let mut top = base.clone();
        top.id = "top-element".to_string();
        top.x += 1;
        top.y += 1;
        p.elements.push(top);
        let g = element_geometry(&p, &fonts, &base).unwrap();
        let (bx, by, bw, bh) = g.bounds;
        // Inside both boxes: topmost wins.
        let hits = elements_at(&p, &fonts, ((bx + 5) as f32, (by + 5) as f32));
        assert_eq!(hits.first().map(String::as_str), Some("top-element"));
        assert_eq!(hits.len(), 2);
        // Just outside the base's left edge, within the 2 px tolerance,
        // but outside the offset top element's tolerance.
        let edge = elements_at(&p, &fonts, (bx as f32 - 1.5, (by + 5) as f32));
        assert_eq!(edge, vec![base.id.clone()]);
        // Beyond tolerance: no hits.
        let miss = elements_at(&p, &fonts, (bx as f32 - 3.0, (by + 5) as f32));
        assert!(miss.is_empty());
        // Centre of the box hits; far away misses.
        let inside = elements_at(
            &p,
            &fonts,
            ((bx + bw as i32 / 2) as f32, (by + bh as i32 / 2) as f32),
        );
        assert_eq!(inside.len(), 2);
        assert!(elements_at(&p, &fonts, (400.0, 400.0)).is_empty());
    }

    #[test]
    fn shift_click_cycles_through_overlapping_elements() {
        let hits: Vec<String> = ["top", "mid", "bottom"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            choose_hit(&hits, Some("mid"), false).as_deref(),
            Some("top")
        );
        assert_eq!(choose_hit(&hits, None, true).as_deref(), Some("top"));
        assert_eq!(choose_hit(&hits, Some("top"), true).as_deref(), Some("mid"));
        assert_eq!(
            choose_hit(&hits, Some("mid"), true).as_deref(),
            Some("bottom")
        );
        assert_eq!(
            choose_hit(&hits, Some("bottom"), true).as_deref(),
            Some("top")
        );
        assert_eq!(
            choose_hit(&hits, Some("stale"), true).as_deref(),
            Some("top")
        );
        assert_eq!(choose_hit(&[], Some("top"), true), None);
    }

    #[test]
    fn snapping_aligns_centres_edges_and_respects_alt() {
        // 40 x 20 box at x=97: centre x=117 is 3 px from the canvas centre
        // (120) -> snaps to x=100 and reports the guide.
        let (x, y, guides) = snap_move(97, 50, 40, 20, &[], 4.0, false);
        assert_eq!((x, y), (100, 50));
        assert!(
            guides
                .iter()
                .any(|g| matches!(g, SnapGuide::Vertical(v) if (*v - 120.0).abs() < 0.01))
        );
        // Left edge near canvas left edge clamps/snaps to 0.
        let (x, _, _) = snap_move(2, 50, 40, 20, &[], 4.0, false);
        assert_eq!(x, 0);
        // Bottom edge near canvas bottom edge: y + 20 near 296 -> y=276.
        let (_, y, guides) = snap_move(50, 273, 40, 20, &[], 4.0, false);
        assert_eq!(y, 276);
        assert!(
            guides
                .iter()
                .any(|g| matches!(g, SnapGuide::Horizontal(v) if (*v - 296.0).abs() < 0.01))
        );
        // Alt disables snapping (position is still clamped to the canvas).
        let (x, y, guides) = snap_move(97, 50, 40, 20, &[], 4.0, true);
        assert_eq!((x, y), (97, 50));
        assert!(guides.is_empty());
        // Snap to another element's left edge (100): right edge 103 -> x=60.
        let others = [(100, 200, 30, 30)];
        let (x, y, guides) = snap_move(63, 10, 40, 20, &others, 4.0, false);
        assert_eq!((x, y), (60, 10));
        assert!(
            guides
                .iter()
                .any(|g| matches!(g, SnapGuide::Vertical(v) if (*v - 100.0).abs() < 0.01))
        );
        // Outside the threshold nothing snaps. (x=65 puts the edges at
        // 65/85/105, none within 4 px of 0/100/115/120/130/240.)
        let (x, y, guides) = snap_move(65, 10, 40, 20, &others, 4.0, false);
        assert_eq!((x, y), (65, 10));
        assert!(guides.is_empty());
    }

    fn start_for(p: &Project, fonts: &FontStore, el: &Element) -> (ResizeStart, ElementGeometry) {
        let g = element_geometry(p, fonts, el).unwrap();
        (
            ResizeStart {
                x: el.x,
                y: el.y,
                bw: g.bounds.2 as f32,
                bh: g.bounds.3 as f32,
                size: el.style.size_px,
            },
            g,
        )
    }

    fn geom_at(
        p: &Project,
        fonts: &FontStore,
        el: &Element,
        x: i32,
        y: i32,
        size: u32,
    ) -> ElementGeometry {
        let mut probe = el.clone();
        probe.x = x;
        probe.y = y;
        probe.style.size_px = size;
        element_geometry(p, fonts, &probe).unwrap()
    }

    #[test]
    fn corner_resize_anchors_opposite_corner_and_stays_in_canvas() {
        let (p, fonts) = fixture();
        let el = &p.elements[0];
        let (start, g) = start_for(&p, &fonts, el);
        let (ax, ay) = (g.bounds.0, g.bounds.1);
        let (right0, bottom0) = (ax + g.bounds.2 as i32, ay + g.bounds.3 as i32);

        // SE handle dragged outward: top-left anchor stays put, size grows.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::Se, &start, (12.0, 6.0)).unwrap();
        assert_eq!((x, y), (ax, ay));
        assert!(size > el.style.size_px);
        let g2 = geom_at(&p, &fonts, el, x, y, size);
        assert_eq!((g2.bounds.0, g2.bounds.1), (ax, ay));

        // SE handle dragged far outward: limited by the canvas, still fits.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::Se, &start, (900.0, 900.0)).unwrap();
        assert_eq!((x, y), (ax, ay));
        let g3 = geom_at(&p, &fonts, el, x, y, size);
        assert!(g3.fits, "bounds {:?}", g3.bounds);
        assert!(g3.bounds.0 >= 0 && g3.bounds.1 >= 0);
        assert!(g3.bounds.0 as u32 + g3.bounds.2 <= CANVAS_W);
        assert!(g3.bounds.1 as u32 + g3.bounds.3 <= CANVAS_H);

        // NW handle dragged inward: bottom-right anchor stays put, shrinks.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::Nw, &start, (6.0, 10.0)).unwrap();
        assert!(size < el.style.size_px);
        assert!(size >= MIN_FONT_SIZE);
        let g4 = geom_at(&p, &fonts, el, x, y, size);
        assert_eq!(g4.bounds.0, x);
        assert_eq!(g4.bounds.1, y);
        assert!((g4.bounds.0 + g4.bounds.2 as i32 - right0).abs() <= 1);
        // Height is quantised by integer font sizes, so allow a small slack.
        assert!((g4.bounds.1 + g4.bounds.3 as i32 - bottom0).abs() <= 4);
        assert!(g4.fits);

        // NW dragged far outward: size capped by the space to the left/top
        // edges and the clamped top-left stays at >= 0.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::Nw, &start, (-900.0, -900.0)).unwrap();
        assert!(x >= 0 && y >= 0);
        let g5 = geom_at(&p, &fonts, el, x, y, size);
        assert!(g5.fits, "bounds {:?}", g5.bounds);
        assert_eq!(g5.bounds.0, x);
        assert_eq!(g5.bounds.1, y);
    }

    #[test]
    fn edge_resize_changes_one_dimension_around_opposite_edge() {
        let (p, fonts) = fixture();
        let el = &p.elements[0];
        let (start, g) = start_for(&p, &fonts, el);
        let (ax, ay) = (g.bounds.0, g.bounds.1);
        let bottom0 = ay + g.bounds.3 as i32;

        // S edge dragged downward: top stays, size (and so height and width)
        // grows, and the box is capped so x stays inside the canvas.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::S, &start, (30.0, 14.0)).unwrap();
        assert_eq!((x, y), (ax, ay));
        assert!(size > el.style.size_px);
        let g2 = geom_at(&p, &fonts, el, x, y, size);
        assert_eq!(g2.bounds.1, ay);
        assert!(g2.bounds.2 > g.bounds.2);
        assert!(g2.bounds.0 >= 0 && g2.bounds.0 as u32 + g2.bounds.2 <= CANVAS_W);

        // N edge dragged inward (down): bottom stays anchored, uniform font
        // scaling shrinks both height and width, x unchanged.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::N, &start, (0.0, 8.0)).unwrap();
        assert_eq!(x, ax);
        assert!(size < el.style.size_px);
        assert!(y > ay);
        let g3 = geom_at(&p, &fonts, el, x, y, size);
        assert!((g3.bounds.1 + g3.bounds.3 as i32 - bottom0).abs() <= 4);
        assert!(g3.bounds.2 < g.bounds.2);
        assert!(g3.bounds.3 < g.bounds.3);

        // E edge dragged right: left stays anchored; size only grows until
        // the box reaches the canvas right edge.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::E, &start, (16.0, 0.0)).unwrap();
        assert_eq!((x, y), (ax, ay));
        assert!(size >= el.style.size_px);
        let g4 = geom_at(&p, &fonts, el, x, y, size);
        assert_eq!(g4.bounds.0, ax);
        assert!(g4.bounds.0 as u32 + g4.bounds.2 <= CANVAS_W);

        // Degenerate deltas are rejected only when non-finite; zero is a no-op.
        let (x, y, size) =
            resize_element(&p, &fonts, el, HandleKind::W, &start, (0.0, 0.0)).unwrap();
        assert_eq!((x, y, size), (el.x, el.y, el.style.size_px));
        assert!(resize_element(&p, &fonts, el, HandleKind::W, &start, (f32::NAN, 0.0)).is_none());
    }

    #[test]
    fn move_drag_stays_on_canvas_when_dragged_onto_bezel() {
        let (p, fonts) = fixture();
        let el = &p.elements[0];
        let g = element_geometry(&p, &fonts, el).unwrap();
        let bw = g.bounds.2;
        let bh = g.bounds.3;
        let assert_inside = |x: i32, y: i32| {
            assert!(x >= 0 && y >= 0, "top-left ({x}, {y}) left the canvas");
            assert!(
                x + bw as i32 <= CANVAS_W as i32,
                "right edge {} passed the canvas (x={x}, w={bw})",
                x + bw as i32
            );
            assert!(
                y + bh as i32 <= CANVAS_H as i32,
                "bottom edge {} passed the canvas (y={y}, h={bh})",
                y + bh as i32
            );
        };

        // Other elements hugging every edge of the 240 x 296 canvas, so their
        // edges and centres create snap lines all over (including near the
        // borders), plus a full-canvas-wide element whose centre is at 120.
        let others: [(i32, i32, u32, u32); 6] = [
            (0, 0, 40, 30),
            (CANVAS_W as i32 - 40, 0, 40, 30),
            (0, CANVAS_H as i32 - 30, 40, 30),
            (CANVAS_W as i32 - 40, CANVAS_H as i32 - 30, 40, 30),
            (100, 0, 40, CANVAS_H),
            (0, 140, CANVAS_W, 16),
        ];

        // Drag far past each bezel edge, with snapping on and off.
        let far = [
            (-10_000, 50),
            (10_000, 50),
            (50, -10_000),
            (50, 10_000),
            (-10_000, -10_000),
            (10_000, 10_000),
            (-10_000, 10_000),
            (10_000, -10_000),
        ];
        for &(x, y) in &far {
            for disabled in [false, true] {
                for set in [&[][..], &others[..]] {
                    let (nx, ny, _) = snap_move(x, y, bw, bh, set, 8.0, disabled);
                    assert_inside(nx, ny);
                }
            }
            // Clamped right against the matching edge, not merely "somewhere".
            let (nx, ny, _) = snap_move(x, y, bw, bh, &others, 8.0, false);
            if x < 0 {
                assert_eq!(nx, 0);
            }
            if x + bw as i32 > CANVAS_W as i32 {
                assert_eq!(nx + bw as i32, CANVAS_W as i32);
            }
            if y < 0 {
                assert_eq!(ny, 0);
            }
            if y + bh as i32 > CANVAS_H as i32 {
                assert_eq!(ny + bh as i32, CANVAS_H as i32);
            }
        }

        // Positions just inside the border whose nearest snap line lies
        // outside the allowed range: the snap pull must still be clamped.
        for &(x, y) in &[
            (-6, 50),
            (CANVAS_W as i32 - bw as i32 + 6, 50),
            (50, -6),
            (50, CANVAS_H as i32 - bh as i32 + 6),
            (0, 0),
            (CANVAS_W as i32 - bw as i32, CANVAS_H as i32 - bh as i32),
        ] {
            for threshold in [2.0_f32, 8.0, 40.0] {
                for set in [&[][..], &others[..]] {
                    let (nx, ny, _) = snap_move(x, y, bw, bh, set, threshold, false);
                    assert_inside(nx, ny);
                }
            }
        }

        // A wide box (almost the canvas width) cannot be snapped out of bounds
        // by another element's centre line.
        let (nx, ny, _) = snap_move(10, 10, 222, 52, &[(110, 200, 20, 20)], 20.0, false);
        assert!(nx >= 0 && nx + 222 <= CANVAS_W as i32, "nx={nx}");
        assert_inside(nx, ny);
    }
}
