//! Shared error and issue types.

use std::fmt;

/// An error while decoding a single RLE row.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RowError {
    #[error("unexpected end of RLE data")]
    UnexpectedEnd,
    #[error("zero-length RLE opcode at byte {0}")]
    ZeroOpcode(usize),
    #[error("RLE row produces more than {expected} pixels")]
    TooManyPixels { expected: usize },
    #[error("RLE row ended after {got} pixels, expected {expected}")]
    TooFewPixels { got: usize, expected: usize },
}

/// An error while encoding or decoding an image blob.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImageError {
    #[error("image has zero width or height")]
    ZeroSize,
    #[error("pixel buffer has {got} pixels, expected {expected}")]
    PixelCount { got: usize, expected: usize },
    #[error("row {row} RLE is {len} bytes, limit is 2047")]
    RowTooLong { row: usize, len: usize },
    #[error("image blob is {0} bytes, limit is 65535")]
    BlobTooLarge(usize),
    #[error("image preamble is invalid ({0})")]
    BadPreamble(String),
    #[error("image header is truncated")]
    TruncatedHeader,
    #[error("row {row} length word at offset {at} is inconsistent: {reason}")]
    BadRowLength {
        row: usize,
        at: usize,
        reason: String,
    },
    #[error("row {row} header start {start} / end {end} is out of bounds (blob {len} bytes)")]
    RowOutOfBounds {
        row: usize,
        start: usize,
        end: usize,
        len: usize,
    },
    #[error("row {row}: {source}")]
    Row {
        row: usize,
        #[source]
        source: RowError,
    },
}

/// Errors from the pack builder / parser.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PackError {
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("digit-table index {0} out of range (0..4)")]
    TableIndex(u8),
    #[error("element stream is missing or malformed: {0}")]
    ElementStream(String),
    #[error("pack size {0} exceeds maximum {1}")]
    PackTooLarge(usize, usize),
    #[error("pack parse error at offset {offset}: {message}")]
    Parse { offset: usize, message: String },
    #[error("too many digit styles: {0} (at most 4 distinct font/size/colour styles)")]
    TooManyStyles(usize),
}

/// A single validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IssueCode {
    BadMagic,
    FileTooSmall,
    FileTooLarge,
    UnalignedFileSize,
    PreviewNotAligned,
    PreviewBad,
    TableCount,
    TableTerminator,
    ContainerBad,
    SectionMismatch,
    ElementStreamBad,
    TerminatorTooShort,
    ElementNotSupported,
    ElementOutOfCanvas,
    BackgroundBad,
    BackgroundTooLarge,
    RowTooLong,
    GlyphShared,
    GlyphTransparent,
    GlyphDimsMismatch,
    GlyphBad,
    SpareTableDims,
    TableDimsMismatch,
    TrailingBytes,
    ParseError,
    TimeDoesNotFit,
    TooManyDigitStyles,
    BackgroundFits,
    MissingBackground,
    InvalidElement,
    InvalidFont,
    FontTooLarge,
}

impl IssueCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BadMagic => "bad_magic",
            Self::FileTooSmall => "file_too_small",
            Self::FileTooLarge => "file_too_large",
            Self::UnalignedFileSize => "unaligned_file_size",
            Self::PreviewNotAligned => "preview_not_aligned",
            Self::PreviewBad => "preview_bad",
            Self::TableCount => "table_count",
            Self::TableTerminator => "table_terminator",
            Self::ContainerBad => "container_bad",
            Self::SectionMismatch => "section_mismatch",
            Self::ElementStreamBad => "element_stream_bad",
            Self::TerminatorTooShort => "terminator_too_short",
            Self::ElementNotSupported => "element_not_supported",
            Self::ElementOutOfCanvas => "element_out_of_canvas",
            Self::BackgroundBad => "background_bad",
            Self::BackgroundTooLarge => "background_too_large",
            Self::RowTooLong => "row_too_long",
            Self::GlyphShared => "glyph_shared",
            Self::GlyphTransparent => "glyph_transparent",
            Self::GlyphDimsMismatch => "glyph_dims_mismatch",
            Self::GlyphBad => "glyph_bad",
            Self::SpareTableDims => "spare_table_dims",
            Self::TableDimsMismatch => "table_dims_mismatch",
            Self::TrailingBytes => "trailing_bytes",
            Self::ParseError => "parse_error",
            Self::TimeDoesNotFit => "time_does_not_fit",
            Self::TooManyDigitStyles => "too_many_digit_styles",
            Self::BackgroundFits => "background_fits",
            Self::MissingBackground => "missing_background",
            Self::InvalidElement => "invalid_element",
            Self::InvalidFont => "invalid_font",
            Self::FontTooLarge => "font_too_large",
        }
    }
}

/// A human-readable validation issue with an optional fix hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub code: IssueCode,
    pub message: String,
    pub hint: Option<String>,
}

impl Issue {
    pub fn new(code: IssueCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)?;
        if let Some(h) = &self.hint {
            write!(f, " ({h})")?;
        }
        Ok(())
    }
}

/// Errors from glyph measurement / rasterisation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TextError {
    #[error("unknown font id: {0}")]
    FontNotFound(String),
    #[error("invalid font: {0}")]
    InvalidFont(String),
    #[error("font is missing a glyph for digit '{0}'")]
    MissingDigit(char),
    #[error("the outline for digit '{0}' is empty")]
    EmptyGlyph(char),
    #[error("font size {0} px is out of range")]
    SizeOutOfRange(u32),
    #[error("glyph cell {w}x{h} does not fit the 240x296 canvas")]
    CellTooLarge { w: u32, h: u32 },
    #[error("the element cannot fit on the canvas with the current layout gaps")]
    NoFit,
    #[error("image error: {0}")]
    Image(#[from] ImageError),
}

/// Errors from the background pipeline.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BackgroundError {
    #[error("could not decode image: {0}")]
    Decode(String),
    #[error("image is too large to process safely")]
    TooLarge,
    #[error("background image is {size} bytes, limit is 65535")]
    TooLargeForWatch { size: usize },
    #[error("background row {row} RLE is {len} bytes, limit is 2047")]
    RowTooLong { row: usize, len: usize },
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("auto-fit could not find settings that fit the background budget")]
    AutoFitFailed,
}

/// Errors from project storage.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("io error: {0}")]
    Io(String),
    #[error("project not found: {0}")]
    NotFound(String),
    #[error("project data is invalid: {0}")]
    InvalidData(String),
    #[error("json error: {0}")]
    Json(String),
    #[error("unsupported font: {0}")]
    Font(String),
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e.to_string())
    }
}
