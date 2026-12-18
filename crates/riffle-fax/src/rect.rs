//! Axis-aligned pixel rectangles.

/// A pixel rectangle covering `[x, x + width) x [y, y + height)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rect {
    /// Left edge (first column inside the rectangle).
    pub x: u32,
    /// Top edge (first row inside the rectangle).
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl Rect {
    /// Creates a rectangle from its top-left corner and size.
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// One past the rightmost column (`x + width`, saturating).
    #[must_use]
    pub const fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// One past the bottom row (`y + height`, saturating).
    #[must_use]
    pub const fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    /// Whether the rectangle covers no pixel.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// The part of `self` that also lies inside `other` (empty when they
    /// do not overlap; an empty result keeps a position inside `other`).
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self.right().min(other.right()).max(left);
        let bottom = self.bottom().min(other.bottom()).max(top);
        Self {
            x: left,
            y: top,
            width: right.saturating_sub(left),
            height: bottom.saturating_sub(top),
        }
    }

    /// Whether the pixel (`x`, `y`) lies inside the rectangle.
    #[must_use]
    pub const fn contains(self, x: u32, y: u32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// Whether `other` lies entirely inside `self` (an empty `other` is
    /// contained when its corner is).
    #[must_use]
    pub const fn contains_rect(self, other: Self) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.right() <= self.right()
            && other.bottom() <= self.bottom()
    }
}

#[cfg(test)]
mod tests {
    use super::Rect;

    #[test]
    fn edges_saturate() {
        let rect = Rect::new(10, 20, 30, 40);
        assert_eq!((rect.right(), rect.bottom()), (40, 60), "edges");
        let huge = Rect::new(4_294_967_290, 0, 10, 1);
        assert_eq!(huge.right(), u32::MAX, "saturating right edge");
    }

    #[test]
    fn intersection_clamps_and_empties() {
        let page = Rect::new(0, 0, 100, 50);
        let partly = Rect::new(90, 40, 20, 20);
        assert_eq!(
            partly.intersection(page),
            Rect::new(90, 40, 10, 10),
            "overlap"
        );
        let outside = Rect::new(200, 10, 5, 5);
        assert!(outside.intersection(page).is_empty(), "disjoint is empty");
        assert!(page.contains_rect(Rect::new(10, 10, 90, 40)), "inner rect");
        assert!(!page.contains_rect(partly), "overhanging rect");
        assert!(
            page.contains(99, 49) && !page.contains(100, 0),
            "pixel containment"
        );
    }
}
