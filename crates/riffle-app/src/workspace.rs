//! The single root view: one persistent shell whose content area changes
//! with the current [`Route`].
//!
//! `Workspace` owns all application state (settings, navigation history,
//! the folder being shown, search, the reader and thumbnail textures).
//! Screens are rendered by the modules in `crate::views`, each an `impl
//! Workspace` block, so every screen reads the same state and navigation
//! always goes through [`Workspace::navigate`].

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, PathPromptOptions, Pixels,
    ScrollHandle, SharedString, Subscription, Task, Window, px,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::notification::Notification;
use gpui_component::slider::{SliderEvent, SliderState};
use gpui_component::{Theme, ThemeMode, WindowExt as _};
use riffle_library::history::Entry;
use riffle_library::search::{SearchHit, search};
use riffle_library::settings::{FitMode, ReaderLayout, ViewMode};
use riffle_library::thumbnails::ThumbnailCache;
use riffle_library::{
    Document, FolderEntry, FolderListing, FolderSummary, History, PageRef, Preparation, Route,
    Settings, list_folder, resolve_document, summarize_folder,
};
use riffle_library::{SortKey, SortOrder};

use crate::reader::ReaderState;
use crate::theme::Palette;
use crate::thumbs::ThumbStore;

/// Where Riffle keeps its own files (never next to the user's scans).
#[derive(Debug, Clone)]
pub(crate) struct AppPaths {
    /// The settings TOML.
    pub(crate) settings: PathBuf,
    /// Thumbnail cache directory.
    pub(crate) thumbnails: PathBuf,
    /// Scratch directory for the PDFs being printed.
    pub(crate) print_spool: PathBuf,
}

/// An entry in a folder view, in display order (folders first).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Item<'a> {
    /// A subfolder.
    Folder(&'a FolderEntry),
    /// A tab document.
    Document(&'a Document),
}

impl Item<'_> {
    /// The item's identity.
    #[must_use]
    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Folder(folder) => &folder.path,
            Self::Document(document) => document.path(),
        }
    }
}

/// Per-library statistics shown on Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct LibraryStats {
    /// Documents anywhere under the root.
    pub(crate) documents: usize,
    /// Pages whose count is known without opening files.
    pub(crate) pages: usize,
}

/// Root view state.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent UI flags (loading, overlays, printing)"
)]
pub(crate) struct Workspace {
    pub(crate) focus: FocusHandle,
    pub(crate) paths: AppPaths,
    pub(crate) settings: Settings,
    pub(crate) history: History,
    pub(crate) palette: Palette,
    /// The listing for the current folder route.
    pub(crate) listing: Option<FolderListing>,
    pub(crate) listing_error: Option<SharedString>,
    pub(crate) loading: bool,
    listing_task: Option<Task<()>>,
    /// Shallow summaries for folder cards and the sidebar.
    pub(crate) summaries: HashMap<PathBuf, FolderSummary>,
    summaries_pending: HashSet<PathBuf>,
    /// Subfolders by parent, for the sidebar tree.
    pub(crate) children: HashMap<PathBuf, Vec<FolderEntry>>,
    children_pending: HashSet<PathBuf>,
    /// Recursive counts for library roots.
    pub(crate) library_stats: HashMap<PathBuf, LibraryStats>,
    stats_pending: HashSet<PathBuf>,
    /// Resolved documents for recents and favourites.
    pub(crate) resolved: HashMap<PathBuf, Option<Document>>,
    resolve_pending: HashSet<PathBuf>,
    pub(crate) grid_scroll: ScrollHandle,
    /// Columns in the last rendered grid, for keyboard navigation.
    pub(crate) last_columns: usize,
    pub(crate) search_input: Entity<InputState>,
    pub(crate) search_results: Vec<SearchHit>,
    pub(crate) searching: bool,
    search_cancel: Arc<AtomicBool>,
    search_task: Option<Task<()>>,
    pub(crate) thumb_slider: Entity<SliderState>,
    pub(crate) reader: Option<ReaderState>,
    pub(crate) thumbs: ThumbStore,
    /// Native page sizes discovered while decoding, for info panels.
    pub(crate) page_sizes: HashMap<PageRef, (u32, u32)>,
    pub(crate) quick_look: bool,
    pub(crate) shortcuts_open: bool,
    pub(crate) printing: bool,
    /// The first-run tour, while it is open.
    pub(crate) tour: Option<crate::tour::TourStep>,
    /// Where the check for a newer release stands.
    pub(crate) update: crate::views::update::UpdateState,
    /// Whether the update dialog is open.
    pub(crate) update_dialog: bool,
    /// The Print & save dialog, while open.
    pub(crate) print_dialog: Option<crate::views::print::PrintDialog>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    /// Builds the workspace, restoring settings and opening `initial` when
    /// given (a folder to browse or a fax file to read).
    pub(crate) fn new(
        paths: AppPaths,
        initial: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = Settings::load(&paths.settings).unwrap_or_else(|error| {
            tracing::warn!(%error, "settings unreadable; starting with defaults");
            Settings::default()
        });
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search your tabs…"));
        let thumb_slider = cx.new(|_| {
            SliderState::new()
                .min(as_f32(Settings::MIN_THUMBNAIL))
                .max(as_f32(Settings::MAX_THUMBNAIL))
                .step(10.0)
                .default_value(as_f32(settings.thumbnail_size))
        });
        let subscriptions = vec![
            cx.subscribe_in(&search_input, window, Self::on_search_event),
            cx.subscribe(&thumb_slider, |this, _, event: &SliderEvent, cx| {
                let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                this.set_thumbnail_size(value.start(), cx);
            }),
        ];
        let thumbs = ThumbStore::new(
            ThumbnailCache::new(paths.thumbnails.clone()),
            settings.preparation(),
        );
        let mut workspace = Self {
            focus: cx.focus_handle(),
            paths,
            settings,
            history: History::new(Route::Home),
            palette: Palette::sonic_blue(),
            listing: None,
            listing_error: None,
            loading: false,
            listing_task: None,
            summaries: HashMap::new(),
            summaries_pending: HashSet::new(),
            children: HashMap::new(),
            children_pending: HashSet::new(),
            library_stats: HashMap::new(),
            stats_pending: HashSet::new(),
            resolved: HashMap::new(),
            resolve_pending: HashSet::new(),
            grid_scroll: ScrollHandle::new(),
            last_columns: 1,
            search_input,
            search_results: Vec::new(),
            searching: false,
            search_cancel: Arc::new(AtomicBool::new(false)),
            search_task: None,
            thumb_slider,
            reader: None,
            thumbs,
            page_sizes: HashMap::new(),
            quick_look: false,
            shortcuts_open: false,
            printing: false,
            tour: None,
            update: crate::views::update::UpdateState::default(),
            update_dialog: false,
            print_dialog: None,
            _subscriptions: subscriptions,
        };
        if !workspace.settings.tour_seen {
            workspace.tour = Some(crate::tour::TourStep::Welcome);
        }
        workspace.apply_theme(window, cx);
        if let Some(path) = initial {
            workspace.open_path(&path, window, cx);
        }
        if let Ok(spec) = std::env::var("RIFFLE_OPEN") {
            workspace.open_spec(&spec, window, cx);
        } else if workspace.settings.check_updates {
            // Scripted launches (screenshots, demos) skip the network check.
            workspace.check_for_updates(false, cx);
        }
        workspace
    }

    /// Opens a screen named by `spec`, used by `RIFFLE_OPEN` for scripted
    /// launches (demos, screenshots, "open Riffle at Settings" shortcuts):
    /// `home`, `recent`, `favorites`, `settings`, `search:<query>`,
    /// `shortcuts`, `quicklook`, `list`, `page:<n>`, `zoom:<percent>`,
    /// `tour:<step>` (welcome, folder, browse, read, finish), `notour`, `print` and
    /// `layout:<single|spread|vertical|horizontal>`.
    /// Several specs can be joined with `,`.
    fn open_spec(&mut self, spec: &str, window: &mut Window, cx: &mut Context<Self>) {
        for part in spec.split(',').map(str::trim) {
            let (name, argument) = part.split_once(':').unwrap_or((part, ""));
            match name {
                "home" => self.navigate(Route::Home, window, cx),
                "recent" => self.navigate(Route::Recent, window, cx),
                "favorites" => self.navigate(Route::Favorites, window, cx),
                "settings" => self.navigate(Route::Settings, window, cx),
                "search" => {
                    let query = argument.to_owned();
                    self.search_input
                        .update(cx, |input, cx| input.set_value(query, window, cx));
                }
                "shortcuts" => self.shortcuts_open = true,
                "tour" => self.tour = crate::tour::TourStep::from_name(argument),
                "notour" => self.tour = None,
                "print" => self.open_print_dialog(window, cx),
                "layout" => {
                    self.settings.reader_layout = match argument {
                        "spread" => ReaderLayout::Spread,
                        "vertical" => ReaderLayout::Vertical,
                        "horizontal" => ReaderLayout::Horizontal,
                        _ => ReaderLayout::Single,
                    };
                }
                "quicklook" => self.quick_look = true,
                "list" => self.settings.view_mode = ViewMode::List,
                "page" => {
                    let page = argument.parse::<usize>().unwrap_or(1).saturating_sub(1);
                    if let Some(reader) = &mut self.reader {
                        reader.go_to_on_load(page);
                    }
                }
                "zoom" => {
                    if let (Some(reader), Ok(percent)) = (&mut self.reader, argument.parse::<f32>())
                    {
                        reader.zoom = crate::reader::Zoom::Scale(percent / 100.0);
                    }
                }
                other => tracing::warn!(spec = other, "unknown RIFFLE_OPEN entry"),
            }
        }
        cx.notify();
    }

    // ----- Theme ---------------------------------------------------------

    /// Applies the Sonic Blue palette and matching GPUI Kit colours.
    /// Riffle is light-only by design.
    pub(crate) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = Palette::sonic_blue();
        Theme::change(ThemeMode::Light, Some(window), cx);
        crate::theme::apply_to_components(&self.palette, cx);
        cx.notify();
    }

    /// Sets the two scan cleanup switches (trim borders, turn upside-down
    /// pages upright) and redraws every page and thumbnail to match.
    pub(crate) fn set_preparation(
        &mut self,
        preparation: Preparation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if preparation == self.settings.preparation() {
            return;
        }
        self.settings.crop_pages = preparation.crop;
        self.settings.fix_orientation = preparation.upright;
        self.save_settings();
        self.thumbs.set_preparation(self.settings.preparation());
        self.thumbs.clear(window, cx);
        self.page_sizes.clear();
        if let Some(reader) = &mut self.reader {
            reader.forget_rendering();
        }
        cx.notify();
    }

    // ----- Settings ------------------------------------------------------

    pub(crate) fn save_settings(&self) {
        if let Err(error) = self.settings.save(&self.paths.settings) {
            tracing::error!(%error, "could not save settings");
        }
    }

    fn set_thumbnail_size(&mut self, value: f32, cx: &mut Context<Self>) {
        let size = to_u32(value).clamp(Settings::MIN_THUMBNAIL, Settings::MAX_THUMBNAIL);
        if size != self.settings.thumbnail_size {
            self.settings.thumbnail_size = size;
            self.save_settings();
            cx.notify();
        }
    }

    pub(crate) fn step_thumbnail_size(
        &mut self,
        larger: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let step: u32 = 40;
        let current = self.settings.thumbnail_size;
        let next = if larger {
            current.saturating_add(step)
        } else {
            current.saturating_sub(step)
        }
        .clamp(Settings::MIN_THUMBNAIL, Settings::MAX_THUMBNAIL);
        self.thumb_slider
            .update(cx, |slider, cx| slider.set_value(as_f32(next), window, cx));
        self.set_thumbnail_size(as_f32(next), cx);
    }

    pub(crate) fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.settings.view_mode = mode;
        self.save_settings();
        cx.notify();
    }

    // ----- Navigation ----------------------------------------------------

    /// Goes to `route`, creating a history entry, then loads its data.
    pub(crate) fn navigate(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(route, Route::Reader { .. }) {
            self.tour_event(crate::tour::TourEvent::DocumentOpened, cx);
        }
        self.remember_view_state();
        self.history.push(route);
        self.enter_current_route(window, cx);
    }

    pub(crate) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dismiss_overlay(cx) {
            return;
        }
        self.remember_view_state();
        if self.history.back().is_some() {
            self.enter_current_route(window, cx);
        }
    }

    pub(crate) fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_view_state();
        if self.history.forward().is_some() {
            self.enter_current_route(window, cx);
        }
    }

    /// Up to the parent folder (within the libraries), or Home.
    pub(crate) fn go_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = self.history.route().folder().map(Path::to_path_buf) else {
            return;
        };
        let target = if matches!(self.history.route(), Route::Reader { .. }) {
            Some(folder)
        } else if self.settings.libraries.contains(&folder) {
            None
        } else {
            folder.parent().map(Path::to_path_buf)
        };
        // The parent opens with whatever was left behind selected.
        let selected = match self.history.route() {
            Route::Reader { document } => Some(document.clone()),
            route => route.folder().map(Path::to_path_buf),
        };
        match target {
            Some(parent) => self.navigate(Route::Folder { path: parent }, window, cx),
            None => self.navigate(Route::Home, window, cx),
        }
        if let Some(selected) = selected {
            self.history.state_mut().selected = Some(selected);
        }
    }

    /// Saves scroll and reader position into the current history entry.
    fn remember_view_state(&mut self) {
        let offset = self.grid_scroll.offset().y;
        self.history.state_mut().scroll_top = -f32::from(offset);
        if let Some(reader) = &self.reader {
            self.history.state_mut().page = reader.page;
            self.settings
                .record_reading(reader.document.path(), reader.page, reader.pages.len());
            self.save_settings();
        }
    }

    /// Loads whatever the current route needs and restores its view state.
    fn enter_current_route(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quick_look = false;
        let Entry { route, state } = self.history.current().clone();
        match &route {
            Route::Folder { path } => {
                self.reader = None;
                self.load_folder(path.clone(), cx);
            }
            Route::Reader { document } => {
                self.open_reader_for(document, Some(state.page), window, cx);
            }
            Route::Search { query } => {
                self.reader = None;
                let current = self.search_input.read(cx).value();
                if current.as_ref() != query.as_str() {
                    let query = query.clone();
                    self.search_input
                        .update(cx, |input, cx| input.set_value(query, window, cx));
                }
                self.run_search(cx);
            }
            Route::Home | Route::Recent | Route::Favorites | Route::Settings => {
                self.reader = None;
            }
        }
        let scroll_top = state.scroll_top;
        self.grid_scroll
            .set_offset(gpui::point(px(0.0), px(-scroll_top)));
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Opens a folder for browsing or a fax file for reading.
    pub(crate) fn open_path(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if path.is_dir() {
            self.navigate(
                Route::Folder {
                    path: path.to_path_buf(),
                },
                window,
                cx,
            );
        } else if let Some(document) = resolve_document(path) {
            self.open_document(&document, window, cx);
        } else {
            window.push_notification(
                Notification::warning(format!(
                    "{} is not a fax page Riffle can read.",
                    path.display()
                )),
                cx,
            );
        }
    }

    /// Activates an item: folders open, documents open in the reader.
    pub(crate) fn activate(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.history.state_mut().selected = Some(path.to_path_buf());
        if path.is_dir() {
            self.navigate(
                Route::Folder {
                    path: path.to_path_buf(),
                },
                window,
                cx,
            );
        } else if let Some(document) = self.find_document(path) {
            self.open_document(&document, window, cx);
        } else {
            self.open_path(path, window, cx);
        }
    }

    pub(crate) fn open_document(
        &mut self,
        document: &Document,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.navigate(
            Route::Reader {
                document: document.path().to_path_buf(),
            },
            window,
            cx,
        );
    }

    /// Opens Quick Look on the selected document, if there is one.
    pub(crate) fn show_quick_look(&mut self, cx: &mut Context<Self>) {
        self.quick_look = self.selected_document().is_some();
        cx.notify();
    }

    /// Changes the folder sort and re-sorts the current listing.
    pub(crate) fn set_sort(&mut self, key: SortKey, order: SortOrder, cx: &mut Context<Self>) {
        self.settings.sort_key = key;
        self.settings.sort_order = order;
        self.save_settings();
        if let Some(listing) = &mut self.listing {
            listing.sort(key, order);
        }
        cx.notify();
    }

    /// Sets the reader zoom to a fixed percentage of the scan's pixels.
    pub(crate) fn set_zoom_percent(&mut self, percent: f32, cx: &mut Context<Self>) {
        if let Some(reader) = &mut self.reader {
            reader.zoom = crate::reader::Zoom::Scale(percent / 100.0);
            cx.notify();
        }
    }

    /// Closes Quick Look or the shortcuts sheet; returns whether one was open.
    pub(crate) fn dismiss_overlay(&mut self, cx: &mut Context<Self>) -> bool {
        if self.update_dialog
            && !matches!(
                self.update,
                crate::views::update::UpdateState::Downloading(..)
            )
        {
            self.update_dialog = false;
            cx.notify();
            return true;
        }
        if self.print_dialog.is_some() {
            self.close_print_dialog(cx);
            return true;
        }
        if self.quick_look || self.shortcuts_open {
            self.quick_look = false;
            self.shortcuts_open = false;
            cx.notify();
            return true;
        }
        false
    }

    // ----- Folder data ---------------------------------------------------

    fn load_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self
            .listing
            .as_ref()
            .is_some_and(|listing| listing.path == path)
            && !self.loading
        {
            return;
        }
        self.loading = true;
        self.listing_error = None;
        let (key, order) = (self.settings.sort_key, self.settings.sort_order);
        let work = cx.background_executor().spawn(async move {
            list_folder(&path).map(|mut listing| {
                listing.sort(key, order);
                listing
            })
        });
        self.listing_task = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(listing) => {
                        this.listing = Some(listing);
                        this.ensure_selection();
                    }
                    Err(error) => {
                        this.listing = None;
                        this.listing_error = Some(error.to_string().into());
                    }
                }
                cx.notify();
            })
            .if_alive();
        }));
    }

    /// Re-reads the current folder from disk.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.summaries.clear();
        self.children.clear();
        self.library_stats.clear();
        self.resolved.clear();
        if let Route::Folder { path } = self.history.route().clone() {
            self.listing = None;
            self.load_folder(path, cx);
        }
        cx.notify();
    }

    /// Items of the current folder in display order.
    pub(crate) fn items(&self) -> Vec<Item<'_>> {
        self.listing.as_ref().map_or_else(Vec::new, |listing| {
            listing
                .folders
                .iter()
                .map(Item::Folder)
                .chain(listing.documents.iter().map(Item::Document))
                .collect()
        })
    }

    fn ensure_selection(&mut self) {
        let selected = self.history.current().state.selected.clone();
        let items = self.items();
        let valid = selected
            .as_ref()
            .is_some_and(|path| items.iter().any(|item| item.path() == path));
        if !valid {
            let first = items.first().map(|item| item.path().to_path_buf());
            self.history.state_mut().selected = first;
        }
    }

    pub(crate) fn selected_path(&self) -> Option<&Path> {
        self.history.current().state.selected.as_deref()
    }

    pub(crate) fn select(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.history.state_mut().selected = Some(path.to_path_buf());
        cx.notify();
    }

    /// Moves the selection by `delta` items (± columns for vertical moves).
    pub(crate) fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let items = self.items();
        if items.is_empty() {
            return;
        }
        let current = self
            .selected_path()
            .and_then(|path| items.iter().position(|item| item.path() == path))
            .unwrap_or(0);
        let last = items.len().saturating_sub(1);
        let next = current.saturating_add_signed(delta).min(last);
        let target = items.get(next).map(|item| item.path().to_path_buf());
        if let Some(target) = target {
            self.history.state_mut().selected = Some(target);
            cx.notify();
        }
    }

    /// The selected document, if the selection is one.
    pub(crate) fn selected_document(&self) -> Option<Document> {
        let path = self.selected_path()?;
        self.find_document(path)
    }

    fn find_document(&self, path: &Path) -> Option<Document> {
        self.listing
            .as_ref()
            .and_then(|listing| {
                listing
                    .documents
                    .iter()
                    .find(|document| document.path() == path)
            })
            .cloned()
            .or_else(|| {
                self.search_results
                    .iter()
                    .map(|hit| &hit.document)
                    .find(|d| d.path() == path)
                    .cloned()
            })
            .or_else(|| self.resolved.get(path).cloned().flatten())
    }

    /// Requests a shallow folder summary (for cards), loading it once.
    pub(crate) fn summary(
        &mut self,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Option<FolderSummary> {
        if let Some(summary) = self.summaries.get(folder) {
            return Some(summary.clone());
        }
        if self.summaries_pending.insert(folder.to_path_buf()) {
            let path = folder.to_path_buf();
            let work = cx
                .background_executor()
                .spawn(async move { summarize_folder(&path, 3) });
            let key = folder.to_path_buf();
            cx.spawn(async move |this, cx| {
                let summary = work.await;
                this.update(cx, |this, cx| {
                    this.summaries_pending.remove(&key);
                    this.summaries.insert(key, summary);
                    cx.notify();
                })
                .if_alive();
            })
            .detach();
        }
        None
    }

    /// Requests the subfolders of `folder` for the sidebar tree.
    pub(crate) fn subfolders(
        &mut self,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Option<Vec<FolderEntry>> {
        if let Some(children) = self.children.get(folder) {
            return Some(children.clone());
        }
        if self.children_pending.insert(folder.to_path_buf()) {
            let path = folder.to_path_buf();
            let work = cx
                .background_executor()
                .spawn(async move { list_folder(&path).map_or_default(|listing| listing.folders) });
            let key = folder.to_path_buf();
            cx.spawn(async move |this, cx| {
                let folders = work.await;
                this.update(cx, |this, cx| {
                    this.children_pending.remove(&key);
                    this.children.insert(key, folders);
                    cx.notify();
                })
                .if_alive();
            })
            .detach();
        }
        None
    }

    /// Requests recursive document/page counts for a library root.
    pub(crate) fn stats(&mut self, root: &Path, cx: &mut Context<Self>) -> Option<LibraryStats> {
        if let Some(stats) = self.library_stats.get(root) {
            return Some(*stats);
        }
        if self.stats_pending.insert(root.to_path_buf()) {
            let roots = vec![root.to_path_buf()];
            let work = cx.background_executor().spawn(async move {
                let hits = search(&roots, "", 200_000, &AtomicBool::new(false));
                LibraryStats {
                    documents: hits.len(),
                    pages: hits
                        .iter()
                        .filter_map(|hit| hit.document.known_page_count())
                        .sum(),
                }
            });
            let key = root.to_path_buf();
            cx.spawn(async move |this, cx| {
                let stats = work.await;
                this.update(cx, |this, cx| {
                    this.stats_pending.remove(&key);
                    this.library_stats.insert(key, stats);
                    cx.notify();
                })
                .if_alive();
            })
            .detach();
        }
        None
    }

    /// Resolves a remembered document path (recents, favourites).
    pub(crate) fn resolved_document(
        &mut self,
        path: &Path,
        cx: &mut Context<Self>,
    ) -> Option<Document> {
        if let Some(document) = self.resolved.get(path) {
            return document.clone();
        }
        if self.resolve_pending.insert(path.to_path_buf()) {
            let target = path.to_path_buf();
            let work = cx
                .background_executor()
                .spawn(async move { resolve_document(&target) });
            let key = path.to_path_buf();
            cx.spawn(async move |this, cx| {
                let document = work.await;
                this.update(cx, |this, cx| {
                    this.resolve_pending.remove(&key);
                    this.resolved.insert(key, document);
                    cx.notify();
                })
                .if_alive();
            })
            .detach();
        }
        None
    }

    // ----- Libraries -----------------------------------------------------

    #[expect(
        clippy::unused_self,
        reason = "invoked like every other workspace command"
    )]
    pub(crate) fn add_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add tab folder".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = choice.await
                && let Some(folder) = paths.into_iter().next()
            {
                this.update_in(cx, |this, window, cx| {
                    this.add_library_folder(folder, window, cx);
                })
                .if_alive();
            }
        })
        .detach();
    }

    pub(crate) fn add_library_folder(
        &mut self,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.add_library(folder.clone()) {
            self.save_settings();
            self.tour_event(crate::tour::TourEvent::LibraryAdded, cx);
            window.push_notification(
                Notification::success(format!(
                    "Added {} to your libraries.",
                    display_name(&folder)
                )),
                cx,
            );
        }
        self.navigate(Route::Folder { path: folder }, window, cx);
    }

    pub(crate) fn remove_library(&mut self, folder: &Path, cx: &mut Context<Self>) {
        self.settings.remove_library(folder);
        self.history.forget(folder);
        self.library_stats.remove(folder);
        self.save_settings();
        cx.notify();
    }

    pub(crate) fn toggle_pinned(&mut self, folder: &Path, cx: &mut Context<Self>) {
        self.settings.toggle_pinned(folder);
        self.save_settings();
        cx.notify();
    }

    pub(crate) fn toggle_favorite(
        &mut self,
        document: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let starred = self.settings.toggle_favorite(document);
        self.save_settings();
        let message = if starred {
            "Added to Favorites."
        } else {
            "Removed from Favorites."
        };
        window.push_notification(Notification::info(message), cx);
        cx.notify();
    }

    /// The library root containing `path`, if any.
    pub(crate) fn library_of(&self, path: &Path) -> Option<&Path> {
        self.settings
            .libraries
            .iter()
            .filter(|root| path.starts_with(root))
            .max_by_key(|root| root.components().count())
            .map(PathBuf::as_path)
    }

    /// Breadcrumb segments for a folder: (label, folder path).
    pub(crate) fn breadcrumb(&self, folder: &Path) -> Vec<(SharedString, PathBuf)> {
        let root = self.library_of(folder).map(Path::to_path_buf).or_else(|| {
            let depth = folder.components().count();
            folder
                .ancestors()
                .nth(depth.saturating_sub(1).min(3))
                .map(Path::to_path_buf)
        });
        let Some(root) = root else { return Vec::new() };
        let mut segments = vec![(display_name(&root).into(), root.clone())];
        let mut current = root.clone();
        if let Ok(relative) = folder.strip_prefix(&root) {
            for component in relative.components() {
                current.push(component);
                segments.push((
                    component.as_os_str().to_string_lossy().into_owned().into(),
                    current.clone(),
                ));
            }
        }
        segments
    }

    // ----- Search --------------------------------------------------------

    fn on_search_event(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let query = input.read(cx).value().trim().to_owned();
                if query.is_empty() {
                    if matches!(self.history.route(), Route::Search { .. }) {
                        self.go_back(window, cx);
                    }
                    return;
                }
                if matches!(self.history.route(), Route::Search { .. }) {
                    self.history.replace(Route::Search { query });
                } else {
                    self.remember_view_state();
                    self.history.push(Route::Search { query });
                    self.reader = None;
                }
                self.run_search(cx);
            }
            InputEvent::PressEnter { .. } => {
                if let Some(first) = self.search_results.first().map(|hit| hit.document.clone()) {
                    self.open_document(&first, window, cx);
                }
            }
            InputEvent::Focus | InputEvent::Blur => {}
        }
    }

    /// Runs the current search query after a short debounce, cancelling any
    /// search still running.
    fn run_search(&mut self, cx: &mut Context<Self>) {
        let Route::Search { query } = self.history.route().clone() else {
            return;
        };
        self.search_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.search_cancel = Arc::clone(&cancel);
        self.searching = true;
        let roots = self.search_roots();
        let executor = cx.background_executor().clone();
        self.search_task = Some(cx.spawn(async move |this, cx| {
            executor.timer(Duration::from_millis(140)).await;
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let worker_cancel = Arc::clone(&cancel);
            let hits = executor
                .spawn(async move { search(&roots, &query, 200, &worker_cancel) })
                .await;
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            this.update(cx, |this, cx| {
                this.search_results = hits;
                this.searching = false;
                cx.notify();
            })
            .if_alive();
        }));
        cx.notify();
    }

    fn search_roots(&self) -> Vec<PathBuf> {
        if !self.settings.libraries.is_empty() {
            return self.settings.libraries.clone();
        }
        self.listing
            .as_ref()
            .map_or_default(|listing| vec![listing.path.clone()])
    }

    pub(crate) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |input, cx| input.focus(window, cx));
    }

    // ----- Reader --------------------------------------------------------

    fn open_reader_for(
        &mut self,
        path: &Path,
        page: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .reader
            .as_ref()
            .is_some_and(|reader| reader.document.path() == path)
        {
            return;
        }
        let document = self.find_document(path).or_else(|| resolve_document(path));
        let Some(document) = document else {
            window.push_notification(
                Notification::error(format!("{} is no longer available.", path.display())),
                cx,
            );
            return;
        };
        let start = page
            .filter(|&page| page > 0)
            .or_else(|| self.settings.last_page(path))
            .unwrap_or(0);
        let fit = self.settings.fit;
        self.reader = Some(ReaderState::new(document, start, fit));
        self.load_reader_pages(cx);
    }

    fn load_reader_pages(&mut self, cx: &mut Context<Self>) {
        let Some(reader) = &self.reader else { return };
        let document = reader.document.clone();
        let work = cx
            .background_executor()
            .spawn(async move { document.pages() });
        cx.spawn(async move |this, cx| {
            let pages = work.await;
            this.update(cx, |this, cx| {
                if let Some(reader) = &mut this.reader {
                    match pages {
                        Ok(pages) => reader.set_pages(pages),
                        Err(error) => reader.error = Some(error.to_string().into()),
                    }
                }
                if let Some(reader) = &this.reader {
                    let (path, page, count) = (
                        reader.document.path().to_path_buf(),
                        reader.page,
                        reader.pages.len(),
                    );
                    this.settings.record_reading(&path, page, count);
                    this.save_settings();
                }
                cx.notify();
            })
            .if_alive();
        })
        .detach();
    }

    pub(crate) fn turn_page(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(reader) = &mut self.reader
            && reader.turn(delta, self.settings.reader_layout)
        {
            self.history.state_mut().page = reader.page;
            cx.notify();
        }
    }

    /// Jumps to `page`, clamped to the last page.
    pub(crate) fn go_to_page(&mut self, page: usize, cx: &mut Context<Self>) {
        if let Some(reader) = &mut self.reader
            && reader.go_to(page.min(reader.pages.len().saturating_sub(1)))
        {
            self.history.state_mut().page = reader.page;
            cx.notify();
        }
    }

    pub(crate) fn rotate(&mut self, quarter_turns: i8, cx: &mut Context<Self>) {
        let Some(reader) = &self.reader else { return };
        let path = reader.document.path().to_path_buf();
        self.settings.rotate(&path, quarter_turns);
        self.save_settings();
        cx.notify();
    }

    pub(crate) fn toggle_invert(&mut self, cx: &mut Context<Self>) {
        self.settings.invert = !self.settings.invert;
        self.save_settings();
        cx.notify();
    }

    pub(crate) fn set_fit(&mut self, fit: FitMode, cx: &mut Context<Self>) {
        if let Some(reader) = &mut self.reader {
            reader.zoom = crate::reader::Zoom::from(fit);
        }
        self.settings.fit = fit;
        self.save_settings();
        cx.notify();
    }

    // ----- Printing ------------------------------------------------------

    /// The document a print or export command applies to.
    pub(crate) fn print_target(&self) -> Option<Document> {
        self.reader
            .as_ref()
            .map(|reader| reader.document.clone())
            .or_else(|| self.selected_document())
    }

    /// Print, Save as PDF and Save as images all start from the dialog,
    /// where the title, cleanup, pages and paper are chosen.
    pub(crate) fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_print_dialog(window, cx);
    }

    // ----- Misc ----------------------------------------------------------

    pub(crate) const fn palette(&self) -> &Palette {
        &self.palette
    }

    pub(crate) const fn is_reader(&self) -> bool {
        matches!(self.history.route(), Route::Reader { .. })
    }

    pub(crate) fn clear_thumbnail_cache(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let freed = self.thumbs.cache().clear().unwrap_or(0);
        self.thumbs.clear(window, cx);
        window.push_notification(
            Notification::success(format!("Freed {}.", human_size(freed))),
            cx,
        );
        cx.notify();
    }
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Background work may finish after its view is gone (the window closed);
/// that is expected, so the error is logged at debug level and dropped.
pub(crate) trait IfAlive {
    /// Consumes the result of updating a possibly released view.
    fn if_alive(self);
}

impl<T> IfAlive for anyhow::Result<T> {
    fn if_alive(self) {
        if let Err(error) = self {
            tracing::debug!(%error, "view released before background work finished");
        }
    }
}

/// The last path component, for display.
#[must_use]
pub(crate) fn display_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// A path for display, with the home directory shortened to `~`.
#[must_use]
pub(crate) fn short_path(path: &Path) -> String {
    let home = directories::UserDirs::new().map(|dirs| dirs.home_dir().to_path_buf());
    match home
        .as_deref()
        .and_then(|home| path.strip_prefix(home).ok())
    {
        Some(relative) => format!("~{}{}", std::path::MAIN_SEPARATOR, relative.display()),
        None => path.display().to_string(),
    }
}

/// A filesystem-safe file stem.
#[must_use]
pub(crate) fn sanitize(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_.()".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.trim().is_empty() {
        "tab".to_owned()
    } else {
        cleaned
    }
}

/// "1.4 MB"-style sizes.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "display rounding only")]
pub(crate) fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    let mut value = bytes as f64 / 1024.0;
    let mut unit = "KB";
    for next in UNITS.iter().skip(1) {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    if bytes < 1024 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {unit}")
    }
}

#[expect(clippy::cast_precision_loss, reason = "UI sizes are small integers")]
pub(crate) const fn as_f32(value: u32) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "slider values are small and clamped by the caller"
)]
pub(crate) const fn to_u32(value: f32) -> u32 {
    value.round().max(0.0) as u32
}

/// Logical pixels as `f32`.
pub(crate) fn pixels(value: Pixels) -> f32 {
    f32::from(value)
}

#[cfg(test)]
mod tests {
    use super::{human_size, sanitize};

    #[test]
    fn formats_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(3 * 1024 * 1024), "3.0 MB");
    }

    #[test]
    fn sanitizes_titles() {
        assert_eq!(sanitize("Hell's Bells / p.19"), "Hell_s Bells _ p.19");
        assert_eq!(sanitize("  "), "tab");
    }
}
