//! JieLi `0x23` watch-face core: pack codec, layout, validator, background
//! pipeline, glyph rasterisation, project model and storage.
//!
//! This crate has no GUI or Bluetooth dependencies so it can be tested
//! headlessly and reused from the CLI.

pub mod background;
pub mod error;
pub mod face;
pub mod format_id;
pub mod fsutil;
pub mod image_blob;
pub mod layout;
pub mod pack;
pub mod pixel;
pub mod project;
pub mod render;
pub mod rle;
pub mod store;
pub mod text;
pub mod tinyfont;

pub const CANVAS_W: u32 = 240;
pub const CANVAS_H: u32 = 296;
pub const THUMB_W: u32 = 140;
pub const THUMB_H: u32 = 163;
pub const MAX_PACK_SIZE: usize = 1_572_864;
pub const MIN_PACK_SIZE: usize = 0x6a4;
pub const MAX_IMAGE_BLOB: usize = 65_536;
pub const MAX_ROW_RLE: usize = 2047;
pub const SEC_HDR: [u8; 8] = [0x04, 0x00, 0x80, 0x00, 0x01, 0x00, 0x00, 0x00];
pub const NUM_TABLES: usize = 4;
pub const TINY_W: u16 = 8;
pub const TINY_H: u16 = 12;
