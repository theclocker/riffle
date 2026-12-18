//! Browser-style navigation history for the single-window shell.
//!
//! Only deliberate navigation (opening a folder or document, a committed
//! search, a sidebar jump) creates an entry. Changes within a screen, such
//! as turning pages, zooming or selecting, update the current entry, so Back
//! always means "the previous place", never "the previous page turn".

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Entries kept behind the current one; older ones are dropped.
const MAX_BACK_ENTRIES: usize = 100;

/// A screen of the app.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Route {
    /// Continue-reading, pinned folders and libraries.
    Home,
    /// Recently opened documents.
    Recent,
    /// Starred documents and folders.
    Favorites,
    /// Preferences.
    Settings,
    /// A folder's contents.
    Folder {
        /// The folder shown.
        path: PathBuf,
    },
    /// Search results.
    Search {
        /// The committed query.
        query: String,
    },
    /// A document open in the reader.
    Reader {
        /// The document's identity (its first file).
        document: PathBuf,
    },
}

impl Route {
    /// The folder this route lives in, used by "Up" and the breadcrumb.
    #[must_use]
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Self::Folder { path } => Some(path),
            Self::Reader { document } => document.parent(),
            Self::Home | Self::Recent | Self::Favorites | Self::Settings | Self::Search { .. } => {
                None
            }
        }
    }
}

/// Per-entry view state restored when navigating back or forward.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewState {
    /// The selected item (document or folder path), if any.
    pub selected: Option<PathBuf>,
    /// Vertical scroll offset in logical pixels.
    pub scroll_top: f32,
    /// Zero-based page shown in the reader.
    pub page: usize,
}

/// A visited place and how the user left it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Where.
    pub route: Route,
    /// How it looked.
    pub state: ViewState,
}

impl Entry {
    fn new(route: Route) -> Self {
        Self {
            route,
            state: ViewState::default(),
        }
    }
}

/// Back/forward stacks around the current entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct History {
    back: Vec<Entry>,
    current: Entry,
    forward: Vec<Entry>,
}

impl History {
    /// Starts at `route` with nothing behind or ahead.
    #[must_use]
    pub fn new(route: Route) -> Self {
        Self {
            back: Vec::new(),
            current: Entry::new(route),
            forward: Vec::new(),
        }
    }

    /// The current entry.
    #[must_use]
    pub const fn current(&self) -> &Entry {
        &self.current
    }

    /// The current route.
    #[must_use]
    pub const fn route(&self) -> &Route {
        &self.current.route
    }

    /// Mutable view state of the current entry (selection, scroll, page).
    pub const fn state_mut(&mut self) -> &mut ViewState {
        &mut self.current.state
    }

    /// Navigates to `route`, creating a history entry and discarding the
    /// forward stack. Navigating to the current route does nothing.
    pub fn push(&mut self, route: Route) {
        if route == self.current.route {
            return;
        }
        let previous = std::mem::replace(&mut self.current, Entry::new(route));
        self.back.push(previous);
        if self.back.len() > MAX_BACK_ENTRIES {
            self.back.remove(0);
        }
        self.forward.clear();
    }

    /// Replaces the current route without creating an entry (e.g. a search
    /// query being refined).
    pub fn replace(&mut self, route: Route) {
        self.current.route = route;
    }

    /// Whether [`History::back`] would move.
    #[must_use]
    pub const fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// Whether [`History::forward`] would move.
    #[must_use]
    pub const fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// Steps back, returning the restored entry.
    pub fn back(&mut self) -> Option<&Entry> {
        let previous = self.back.pop()?;
        let current = std::mem::replace(&mut self.current, previous);
        self.forward.push(current);
        Some(&self.current)
    }

    /// Steps forward, returning the restored entry.
    pub fn forward(&mut self) -> Option<&Entry> {
        let next = self.forward.pop()?;
        let current = std::mem::replace(&mut self.current, next);
        self.back.push(current);
        Some(&self.current)
    }

    /// Removes every entry pointing into `path` (e.g. a library that was
    /// removed), keeping the current entry valid by falling back to Home.
    pub fn forget(&mut self, path: &Path) {
        let inside = |entry: &Entry| {
            entry
                .route
                .folder()
                .is_some_and(|folder| folder.starts_with(path))
        };
        self.back.retain(|entry| !inside(entry));
        self.forward.retain(|entry| !inside(entry));
        if inside(&self.current) {
            self.current = Entry::new(Route::Home);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{History, Route};
    use std::path::PathBuf;

    fn folder(name: &str) -> Route {
        Route::Folder {
            path: PathBuf::from(name),
        }
    }

    #[test]
    fn back_and_forward_restore_state() {
        let mut history = History::new(Route::Home);
        history.push(folder("lib"));
        history.state_mut().selected = Some(PathBuf::from("lib/song.001"));
        history.state_mut().scroll_top = 120.0;
        history.push(Route::Reader {
            document: PathBuf::from("lib/song.001"),
        });
        history.state_mut().page = 3;

        let restored = history.back().unwrap();
        assert_eq!(restored.route, folder("lib"));
        assert_eq!(restored.state.selected, Some(PathBuf::from("lib/song.001")));
        assert!((restored.state.scroll_top - 120.0).abs() < f32::EPSILON);

        let ahead = history.forward().unwrap();
        assert_eq!(ahead.state.page, 3);
        assert!(history.forward().is_none());
    }

    #[test]
    fn pushing_clears_forward_and_ignores_duplicates() {
        let mut history = History::new(Route::Home);
        history.push(folder("a"));
        history.push(folder("a"));
        assert!(history.back().is_some());
        assert!(!history.can_go_back());
        history.push(folder("b"));
        assert!(!history.can_go_forward());
    }

    #[test]
    fn back_stack_is_bounded() {
        let mut history = History::new(Route::Home);
        for index in 0..150 {
            history.push(folder(&index.to_string()));
        }
        let mut steps = 0;
        while history.back().is_some() {
            steps += 1;
        }
        assert_eq!(steps, 100);
    }

    #[test]
    fn forgetting_a_library_drops_its_entries() {
        let mut history = History::new(Route::Home);
        history.push(folder("lib/a"));
        history.push(Route::Recent);
        history.push(Route::Reader {
            document: PathBuf::from("lib/a/x.001"),
        });
        history.forget(&PathBuf::from("lib"));
        assert_eq!(history.route(), &Route::Home);
        assert_eq!(
            history.back().map(|entry| entry.route.clone()),
            Some(Route::Recent)
        );
        assert_eq!(
            history.back().map(|entry| entry.route.clone()),
            Some(Route::Home)
        );
        assert!(!history.can_go_back(), "the folder entry was removed");
    }
}
