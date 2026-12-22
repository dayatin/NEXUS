//! NEXUS Layer 4 module `editor` — safe edit sessions, recovery, and document format editors.

pub mod csv_editor;
pub mod formats;
pub mod media_editor;
pub mod recovery;
pub mod session;
pub mod stored_office;
pub mod text_editor;
pub mod wav_pcm;

pub use csv_editor::CsvDocument;
pub use formats::{
    DocumentFormatEditor, EditingTier, FormatSupportInfo, UnavailableFormatEditor,
    format_support_registry,
};
pub use media_editor::{
    BANNED_CODECS, MediaExporter, RgbaImage, UnavailableMediaExporter, VideoEditOp,
    fade_in_out_pcm_f32, normalize_peak_pcm_f32, trim_pcm_f32, validate_video_edit_plan,
};
pub use recovery::{
    RECOVERY_MAGIC, RECOVERY_VERSION, RecoveryOutcome, RecoverySnapshot, discard_recovery,
    load_recovery, recover_session, write_autosave,
};
pub use session::{
    DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession, EditSessionState,
};
pub use stored_office::{StoredOfficeEditor, build_stored_zip_from_parts, crc32_ieee};
pub use text_editor::{LineEnding, TextDocument, TextFormatMeta};
pub use wav_pcm::{
    MAX_WAV_BYTES, WavEditRecipe, WavPcm16, apply_wav_recipe, encode_wav_pcm16, parse_wav_pcm16,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "editor";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "editor");
        assert_eq!(MODULE_LAYER, 4);
    }
}
