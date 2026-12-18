//! Embedded assets: GPUI Kit's default icons plus the extra Lucide icons
//! Riffle uses. One icon family only (Lucide, ISC licence).

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

gpui_kit_assets::icon_assets!(
    ExtraIcons,
    [
        House,
        BookOpen,
        ArrowDownWideNarrow,
        PanelLeft,
        StarOff,
        Clock,
        FolderPlus,
        LayoutGrid,
        LayoutList,
        ZoomIn,
        ZoomOut,
        RotateCcw,
        RotateCw,
        Printer,
        Contrast,
        Guitar,
        FileMusic,
        X,
        Pin,
        PinOff,
        FileDown,
        Scan,
        MoveHorizontal,
        Keyboard,
        Library,
        FolderSearch,
        ImageOff,
        FileX,
        CircleQuestionMark,
        Trash,
        ChevronsLeft,
        ChevronsRight,
        GalleryThumbnails,
        SunMoon,
        ExternalLink,
        Copy,
        Eye,
        Image,
        Sparkles,
        Download,
        CircleArrowUp,
        Columns2,
        GalleryHorizontalEnd,
        Crop,
        WandSparkles,
        Heading
    ]
);

/// The asset source registered with the application.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        // The extra set answers `Ok(None)` for paths it does not hold, while
        // the default set errors on unknown paths, so ask the extras first.
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut paths = gpui_kit_assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
