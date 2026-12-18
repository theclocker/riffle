//! The first-run tour: a welcome card, four short guided steps and a
//! closing card.
//!
//! Each guided step highlights the real control it talks about, and the user
//! can simply use it: adding a folder or opening a tab moves the tour on by
//! itself. Back, Next and Skip are always on screen, so the tour needs no
//! keyboard. This module holds the state machine; `views::tour` draws it.

/// Where the tour is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TourStep {
    /// What Riffle is, with Start and Skip.
    Welcome,
    /// Add a tab folder from the sidebar.
    AddFolder,
    /// Open folders, preview and open tabs.
    Browse,
    /// Turn pages, zoom, print, and go back.
    Read,
    /// Search, and where to find the tour again.
    Finish,
}

/// A control the tour can point at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TourTarget {
    /// The "Add tab folder…" button in the sidebar.
    AddFolder,
    /// The Back arrow in the top bar.
    Back,
    /// The ◀ n/m ▶ page control in the reader.
    PageControl,
    /// The search field.
    Search,
}

/// Something the user did that may complete the current step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TourEvent {
    /// A folder was added to the libraries.
    LibraryAdded,
    /// A document opened in the reader.
    DocumentOpened,
}

impl TourStep {
    /// The steps counted as "1 of 4" … "4 of 4".
    const GUIDED: [Self; 4] = [Self::AddFolder, Self::Browse, Self::Read, Self::Finish];

    /// The step after this one; `None` after the last.
    #[must_use]
    pub(crate) const fn next(self) -> Option<Self> {
        match self {
            Self::Welcome => Some(Self::AddFolder),
            Self::AddFolder => Some(Self::Browse),
            Self::Browse => Some(Self::Read),
            Self::Read => Some(Self::Finish),
            Self::Finish => None,
        }
    }

    /// The step before this one; `None` for the welcome card.
    #[must_use]
    pub(crate) const fn previous(self) -> Option<Self> {
        match self {
            Self::Welcome => None,
            Self::AddFolder => Some(Self::Welcome),
            Self::Browse => Some(Self::AddFolder),
            Self::Read => Some(Self::Browse),
            Self::Finish => Some(Self::Read),
        }
    }

    /// One-based position among the guided steps and their count, for the
    /// progress dots; `None` for the welcome card.
    #[must_use]
    pub(crate) fn progress(self) -> Option<(usize, usize)> {
        Self::GUIDED
            .iter()
            .position(|step| *step == self)
            .map(|index| (index.saturating_add(1), Self::GUIDED.len()))
    }

    /// The controls this step highlights.
    #[must_use]
    pub(crate) const fn targets(self) -> &'static [TourTarget] {
        match self {
            Self::Welcome | Self::Browse => &[],
            Self::AddFolder => &[TourTarget::AddFolder],
            Self::Read => &[TourTarget::PageControl, TourTarget::Back],
            Self::Finish => &[TourTarget::Search],
        }
    }

    /// Whether this step is a centred card over a dimmed window, rather than
    /// a floating card that leaves the app usable.
    #[must_use]
    pub(crate) const fn is_modal(self) -> bool {
        matches!(self, Self::Welcome | Self::Finish)
    }

    /// The step that `event` leads to, if it completes this one.
    #[must_use]
    pub(crate) const fn after(self, event: TourEvent) -> Option<Self> {
        match (self, event) {
            (Self::AddFolder, TourEvent::LibraryAdded) => Some(Self::Browse),
            (Self::AddFolder | Self::Browse, TourEvent::DocumentOpened) => Some(Self::Read),
            _ => None,
        }
    }

    /// Parses a step name for `RIFFLE_OPEN=tour:<name>` (scripted screenshots).
    #[must_use]
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "" | "welcome" => Some(Self::Welcome),
            "folder" => Some(Self::AddFolder),
            "browse" => Some(Self::Browse),
            "read" => Some(Self::Read),
            "finish" => Some(Self::Finish),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TourEvent, TourStep, TourTarget};

    #[test]
    fn steps_walk_forward_and_back() {
        let mut step = TourStep::Welcome;
        let mut seen = vec![step];
        while let Some(next) = step.next() {
            assert_eq!(next.previous(), Some(step));
            step = next;
            seen.push(step);
        }
        assert_eq!(seen.len(), 5);
        assert_eq!(step, TourStep::Finish);
        assert_eq!(TourStep::Welcome.previous(), None);
    }

    #[test]
    fn progress_counts_guided_steps_only() {
        assert_eq!(TourStep::Welcome.progress(), None);
        assert_eq!(TourStep::AddFolder.progress(), Some((1, 4)));
        assert_eq!(TourStep::Finish.progress(), Some((4, 4)));
    }

    #[test]
    fn doing_the_thing_moves_the_tour_on() {
        assert_eq!(
            TourStep::AddFolder.after(TourEvent::LibraryAdded),
            Some(TourStep::Browse)
        );
        assert_eq!(
            TourStep::Browse.after(TourEvent::DocumentOpened),
            Some(TourStep::Read)
        );
        // Opening a tab while still on "add a folder" skips ahead too.
        assert_eq!(
            TourStep::AddFolder.after(TourEvent::DocumentOpened),
            Some(TourStep::Read)
        );
        // Events never move the tour backwards or past a card.
        assert_eq!(TourStep::Read.after(TourEvent::LibraryAdded), None);
        assert_eq!(TourStep::Welcome.after(TourEvent::DocumentOpened), None);
    }

    #[test]
    fn guided_steps_point_at_controls() {
        assert_eq!(TourStep::AddFolder.targets(), &[TourTarget::AddFolder]);
        assert!(TourStep::Read.targets().contains(&TourTarget::Back));
        let none: &[TourTarget] = &[];
        assert_eq!(TourStep::Welcome.targets(), none);
        assert!(TourStep::Welcome.is_modal() && TourStep::Finish.is_modal());
        assert!(!TourStep::Browse.is_modal());
    }

    #[test]
    fn names_parse() {
        assert_eq!(TourStep::from_name("read"), Some(TourStep::Read));
        assert_eq!(TourStep::from_name(""), Some(TourStep::Welcome));
        assert_eq!(TourStep::from_name("nope"), None);
    }
}
