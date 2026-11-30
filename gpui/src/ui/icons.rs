use gpui::*;
use super::theme::rgb;
use std::borrow::Cow;

// 24x24 rounded Lucide/Herdr SVG assets (stroke-width="2.1", stroke-linecap="round", stroke-linejoin="round").
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    FolderOpen,
    Plus,
    Command,
    Refresh,
    Save,
    More,
    Focus,
    BrokenLink,
    Layout,
    Minus,
    ZoomIn,
    ZoomOut,
    File,
    Code,
    Skill,
    Search,
    ChevronDown,
    Close,
    Import,
    Export,
    Undo,
    Check,
    Graph,
    Layers,
    ArrowRight,
    Branch,
    Settings,
    Wrap,
    Numbers,
    Eye,
    Link,
    ArrowLeft,
    ResetZoom,
    Replace,
    ReplaceAll,
    ToggleOn,
    ToggleOff,
    Maximize,
    Restore,
    ChevronRight,
    Folder,
    CollapseAll,
    Image,
    Terminal,
    Copy,
    Paste,
    Stop,
    Mouse,
    Play,
    Explorer,
    ExternalWindow,
    Diff,
    Target,
    Camera,
    Spark,
}

impl Icon {
    pub const ALL: &[Self] = &[
        Self::FolderOpen, Self::Plus, Self::Command, Self::Refresh, Self::Save, Self::More,
        Self::Focus, Self::BrokenLink, Self::Layout, Self::Minus, Self::ZoomIn, Self::ZoomOut,
        Self::File, Self::Code, Self::Skill, Self::Search, Self::ChevronDown, Self::Close,
        Self::Import, Self::Export, Self::Undo, Self::Check, Self::Graph, Self::Layers,
        Self::ArrowRight, Self::Branch, Self::Settings, Self::Wrap, Self::Numbers, Self::Eye,
        Self::Link, Self::ArrowLeft, Self::ResetZoom, Self::Replace, Self::ReplaceAll,
        Self::ToggleOn, Self::ToggleOff, Self::Maximize, Self::Restore, Self::ChevronRight,
        Self::Folder, Self::CollapseAll, Self::Image, Self::Terminal, Self::Copy, Self::Paste,
        Self::Stop, Self::Mouse, Self::Play, Self::Explorer, Self::ExternalWindow, Self::Diff,
        Self::Target, Self::Camera, Self::Spark,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::FolderOpen => "folder-open",
            Self::Plus => "plus",
            Self::Command => "command",
            Self::Refresh => "refresh",
            Self::Save => "save",
            Self::More => "more",
            Self::Focus => "focus",
            Self::BrokenLink => "broken-link",
            Self::Layout => "layout",
            Self::Minus => "minus",
            Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
            Self::File => "file",
            Self::Code => "code",
            Self::Skill => "skill",
            Self::Search => "search",
            Self::ChevronDown => "chevron-down",
            Self::Close => "close",
            Self::Import => "import",
            Self::Export => "export",
            Self::Undo => "undo",
            Self::Check => "check",
            Self::Graph => "graph",
            Self::Layers => "layers",
            Self::ArrowRight => "arrow-right",
            Self::Branch => "branch",
            Self::Settings => "settings",
            Self::Wrap => "wrap",
            Self::Numbers => "numbers",
            Self::Eye => "eye",
            Self::Link => "link",
            Self::ArrowLeft => "arrow-left",
            Self::ResetZoom => "reset-zoom",
            Self::Replace => "replace",
            Self::ReplaceAll => "replace-all",
            Self::ToggleOn => "toggle-on",
            Self::ToggleOff => "toggle-off",
            Self::Maximize => "maximize",
            Self::Restore => "restore",
            Self::ChevronRight => "chevron-right",
            Self::Folder => "folder",
            Self::CollapseAll => "collapse-all",
            Self::Image => "image",
            Self::Terminal => "terminal",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::Stop => "stop",
            Self::Mouse => "mouse",
            Self::Play => "play",
            Self::Explorer => "explorer",
            Self::ExternalWindow => "external-window",
            Self::Diff => "diff",
            Self::Target => "target",
            Self::Camera => "camera",
            Self::Spark => "spark",
        }
    }

    fn paths(self) -> &'static str {
        match self {
            // Exact Herdr / Skillshare 24x24 rounded path geometries
            Self::FolderOpen => "M6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
            Self::Folder => "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
            Self::Plus => "M12 5v14 M5 12h14",
            Self::Command => "M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3",
            Self::Refresh => "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8 M21 3v5h-5 M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16 M3 21v-5h5",
            Self::Save => "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7 M7 3v4a1 1 0 0 0 1 1h7",
            Self::More => "M5 12h.01 M12 12h.01 M19 12h.01",
            Self::Focus => "M8 3H5a2 2 0 0 0-2 2v3 M21 8V5a2 2 0 0 0-2-2h-3 M3 16v3a2 2 0 0 0 2 2h3 M16 21h3a2 2 0 0 0 2-2v-3 M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::BrokenLink => "M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z M12 9v4 M12 17h.01",
            Self::Layout => "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M3 9h18 M9 21V9",
            Self::Minus => "M5 12h14",
            Self::ZoomIn => "M4 11a7 7 0 1 0 14 0 7 7 0 1 0-14 0 M20 20l-3.5-3.5 M11 8v6 M8 11h6",
            Self::ZoomOut => "M4 11a7 7 0 1 0 14 0 7 7 0 1 0-14 0 M20 20l-3.5-3.5 M8 11h6",
            Self::File => "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z M14 2v4a2 2 0 0 0 2 2h4 M10 9H8 M16 13H8 M16 17H8",
            Self::Code => "M16 18l6-6-6-6 M8 6l-6 6 6 6",
            Self::Skill => "M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z M22 12.65l-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65 M22 17.65l-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65",
            Self::Search => "M4 11a7 7 0 1 0 14 0 7 7 0 1 0-14 0 M20 20l-3.5-3.5",
            Self::ChevronDown => "M6 9l6 6 6-6",
            Self::ChevronRight => "M9 6l6 6-6 6",
            Self::Close => "M18 6L6 18 M6 6l12 12",
            Self::Import => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M7 10l5 5 5-5 M12 15V3",
            Self::Export => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M17 8l-5-5-5 5 M12 3v12",
            Self::Undo => "M3 7v6h6 M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13",
            Self::Check => "M20 6L9 17l-5-5",
            Self::Graph => "M15 5a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M3 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M15 19a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M8.59 13.51l6.83 3.98 M15.41 6.51l-6.82 3.98",
            Self::Layers => "M12 2L2 7l10 5 10-5-10-5z M2 17l10 5 10-5 M2 12l10 5 10-5",
            Self::ArrowRight => "M5 12h14 M12 5l7 7-7 7",
            Self::ArrowLeft => "M19 12H5 M12 19l-7-7 7-7",
            Self::Branch => "M6 3v12 M15 6a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M18 9a9 9 0 0 1-9 9",
            Self::Settings => "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::Explorer => "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
            Self::Wrap => "M3 6h18 M3 12h15a3 3 0 1 1 0 6h-4 M16 16l-2 2 2 2 M3 18h7",
            Self::Numbers => "M10 6h11 M10 12h11 M10 18h11 M4 6h1v4 M4 10h2 M6 18H4c0-1 2-2 2-3s-1-1.5-2-1",
            Self::Eye => "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0 M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::Link => "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71 M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71",
            Self::ResetZoom => "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8 M3 3v5h5 M10 10h2v5 M10 15h4",
            Self::Replace => "M14 4a2 2 0 0 1 2-2 M16 10a2 2 0 0 1-2-2 M20 2a2 2 0 0 1 2 2 M22 8a2 2 0 0 1-2 2 M3 7l3 3 3-3 M6 10V5a3 3 0 0 1 3-3h1 M2 16a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z",
            Self::ReplaceAll => "M14 4a2 2 0 0 1 2-2 M16 10a2 2 0 0 1-2-2 M20 2a2 2 0 0 1 2 2 M22 8a2 2 0 0 1-2 2 M3 7l3 3 3-3 M6 10V5a3 3 0 0 1 3-3h1 M2 16a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z M14 14h8 M14 18h8 M14 22h8",
            Self::ToggleOn => "M8 5h8a7 7 0 0 1 0 14H8A7 7 0 0 1 8 5z M13 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::ToggleOff => "M8 5h8a7 7 0 0 1 0 14H8A7 7 0 0 1 8 5z M5 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::Maximize => "M15 3h6v6 M9 21H3v-6 M21 3l-7 7 M3 21l7-7",
            Self::Restore => "M4 14h6v6 M20 10h-6V4 M14 10l7-7 M3 21l7-7",
            Self::CollapseAll => "M8 8h12a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z M4 16H3a1 1 0 0 1-1-1V4a2 2 0 0 1 2-2h11a1 1 0 0 1 1 1v1 M11 15h6",
            Self::Image => "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M7 9a2 2 0 1 0 4 0 2 2 0 1 0-4 0 M21 15l-3.086-3.086a2 2 0 0 0-2.828 0L6 21",
            Self::Terminal => "M4 17l6-6-6-6 M12 19h8",
            Self::Copy => "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2",
            Self::Paste => "M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2 M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z",
            Self::Stop => "M7 6h10a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z",
            Self::Play => "M6 4l14 8-14 8V4z",
            Self::Mouse => "M6 9a6 6 0 0 1 12 0v6a6 6 0 0 1-12 0z M12 5v4",
            Self::Diff => "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z M14 2v4a2 2 0 0 0 2 2h4 M9 10h6 M12 7v6 M9 17h6",
            Self::ExternalWindow => "M15 3h6v6 M10 14L21 3 M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
            Self::Target => "M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0 M7 12a5 5 0 1 0 10 0 5 5 0 1 0-10 0 M11 12a1 1 0 1 0 2 0 1 1 0 1 0-2 0",
            Self::Camera => "M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z M9 13a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
            Self::Spark => "M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z M20 3v4 M22 5h-4",
        }
    }

    fn path(self) -> String {
        format!("icons/{}.svg", self.name())
    }

    fn bytes(self) -> Vec<u8> {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{}" fill="none" stroke="black" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
            self.paths()
        )
        .into_bytes()
    }
}

pub fn icon(icon: Icon) -> Svg {
    svg()
        .path(icon.path())
        .size(px(16.))
        .flex_none()
        .text_color(rgb(super::theme::MUTED))
}
pub fn file_icon(kind: &str) -> Icon {
    match kind {
        "skill" | "main" => Icon::Skill,
        "script" => Icon::Code,
        "subflow" => Icon::Branch,
        "missing" => Icon::BrokenLink,
        _ => Icon::File,
    }
}
pub fn command_icon(command: crate::commands::Command) -> Icon {
    use crate::commands::Command::*;
    match command {
        Open => Icon::FolderOpen,
        Refresh => Icon::Refresh,
        Save => Icon::Save,
        SaveLayout => Icon::Layout,
        Import => Icon::Import,
        Export => Icon::Export,
        Reset => Icon::Undo,
        Create => Icon::Plus,
        Settings => Icon::Settings,
        Close => Icon::Close,
    }
}
pub fn app_logo() -> Img {
    use std::sync::{Arc, OnceLock};
    static LOGO: OnceLock<Arc<Image>> = OnceLock::new();
    img(
        LOGO.get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                include_bytes!("../../../app-icon.svg").to_vec(),
            ))
        })
        .clone(),
    )
}
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL
            .iter()
            .copied()
            .find(|i| i.path() == path)
            .map(|i| Cow::Owned(i.bytes())))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .filter(|i| i.path().starts_with(path))
            .map(|i| i.path().into())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{Assets, Icon};
    use gpui::AssetSource;
    #[test]
    fn every_icon_has_unique_embedded_asset() {
        let assets = Assets;
        let paths = assets.list("icons/").unwrap();
        assert_eq!(paths.len(), Icon::ALL.len());
        let unique: std::collections::HashSet<_> = paths.iter().collect();
        assert_eq!(unique.len(), paths.len());
        for path in paths {
            let data = assets.load(&path).unwrap().unwrap();
            assert!(std::str::from_utf8(&data)
                .unwrap()
                .contains("stroke-linecap=\"round\""));
        }
        assert!(assets.load("icons/missing.svg").unwrap().is_none());
    }
}
