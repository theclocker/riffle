//! Pixel-snapped SVG rasterization for small artwork.
//!
//! Text looks crisp because the font engine moves stems and baselines onto
//! whole pixels before drawing (hinting). A plain SVG render leaves every edge
//! wherever it falls, so a 3.4 px stem gets a grey column on each side. This
//! module draws simple SVGs (solid fills and strokes) the hinted way: each
//! outline is first transformed to device pixels, then every on-curve point is
//! rounded to the nearest pixel corner and its neighbouring control points move
//! with it, so curves keep their shape while straight edges land on the grid.
//! No point moves more than half a pixel.
//!
//! Shapes thinner than [`MIN_SNAP_EXTENT`] would collapse if both edges were
//! rounded, so they are moved as a whole instead: centred on a pixel row (or
//! column) when about one pixel thick, aligned to the grid when thicker.

use resvg::tiny_skia::{
    self, Color, FillRule, Paint, PathBuilder, PathSegment, Pixmap, Point, Shader, Transform,
};
use resvg::usvg::{self, Group, Node, Path};
use thiserror::Error;

/// Shapes narrower than this, in device pixels, are shifted rather than snapped.
const MIN_SNAP_EXTENT: f32 = 2.0;
/// Up to this thickness a thin shape is centred on a pixel row or column.
const HAIRLINE: f32 = 1.25;

/// Why artwork could not be rasterized.
#[derive(Debug, Error)]
pub enum SnapError {
    /// The bytes are not a valid SVG.
    #[error("invalid SVG: {0}")]
    Parse(#[from] usvg::Error),
    /// The requested size is zero or too large for a pixmap.
    #[error("cannot rasterize at {width}x{height}")]
    Size {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
    },
}

/// Renders `svg` into exactly `width` x `height` pixels with snapped outlines.
///
/// The view box is stretched to the requested size. Gradients and patterns are
/// skipped: the brand artwork uses solid paint only.
///
/// # Errors
///
/// Returns [`SnapError`] if the SVG does not parse or the size is unusable.
pub fn rasterize(svg: &[u8], width: u32, height: u32) -> Result<Pixmap, SnapError> {
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default())?;
    let mut pixmap = Pixmap::new(width, height).ok_or(SnapError::Size { width, height })?;
    let size = tree.size();
    let fit = Transform::from_scale(
        lossless(width) / size.width(),
        lossless(height) / size.height(),
    );
    draw_group(tree.root(), fit, &mut pixmap);
    Ok(pixmap)
}

/// `u32` pixel counts used here are far below 2^24, so `f32` holds them exactly.
#[expect(clippy::cast_precision_loss, reason = "pixmap sizes are below 2^24")]
const fn lossless(value: u32) -> f32 {
    value as f32
}

fn draw_group(group: &Group, fit: Transform, pixmap: &mut Pixmap) {
    for node in group.children() {
        match node {
            Node::Group(child) => draw_group(child, fit, pixmap),
            Node::Path(path) if path.is_visible() => draw_path(path, fit, pixmap),
            _ => {}
        }
    }
}

fn draw_path(path: &Path, fit: Transform, pixmap: &mut Pixmap) {
    let to_device = fit.pre_concat(path.abs_transform());
    let Some(device) = path.data().clone().transform(to_device) else {
        return;
    };
    let outline = snap(&device).unwrap_or(device);
    if let Some(fill) = path.fill()
        && let Some(paint) = solid(fill.paint(), fill.opacity().get())
    {
        let rule = match fill.rule() {
            usvg::FillRule::NonZero => FillRule::Winding,
            usvg::FillRule::EvenOdd => FillRule::EvenOdd,
        };
        pixmap.fill_path(&outline, &paint, rule, Transform::identity(), None);
    }
    if let Some(stroke) = path.stroke()
        && let Some(paint) = solid(stroke.paint(), stroke.opacity().get())
    {
        let mut pen = stroke.to_tiny_skia();
        pen.width *= uniform_scale(to_device);
        pixmap.stroke_path(&outline, &paint, &pen, Transform::identity(), None);
    }
}

/// A solid paint, or `None` for gradients and patterns.
fn solid(paint: &usvg::Paint, opacity: f32) -> Option<Paint<'static>> {
    let usvg::Paint::Color(color) = paint else {
        return None;
    };
    let mut result = Paint {
        shader: Shader::SolidColor(Color::from_rgba8(color.red, color.green, color.blue, 255)),
        anti_alias: true,
        ..Paint::default()
    };
    result.shader.apply_opacity(opacity);
    Some(result)
}

/// How much a transform scales lengths, averaged over both axes.
fn uniform_scale(transform: Transform) -> f32 {
    transform
        .sx
        .mul_add(transform.sy, -(transform.kx * transform.ky))
        .abs()
        .sqrt()
}

/// Moves `path` onto the pixel grid; `None` if the result is degenerate.
fn snap(path: &tiny_skia::Path) -> Option<tiny_skia::Path> {
    let bounds = path.bounds();
    if bounds.width() < MIN_SNAP_EXTENT || bounds.height() < MIN_SNAP_EXTENT {
        let dx = shift_thin(bounds.left(), bounds.width());
        let dy = shift_thin(bounds.top(), bounds.height());
        return path.clone().transform(Transform::from_translate(dx, dy));
    }
    let mut builder = PathBuilder::with_capacity(path.len(), path.points().len());
    // Offset applied to the previous on-curve point; its outgoing control
    // point travels with it.
    let mut previous = Point::zero();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(point) => {
                let (to, offset) = snap_point(point);
                builder.move_to(to.x, to.y);
                previous = offset;
            }
            PathSegment::LineTo(point) => {
                let (to, offset) = snap_point(point);
                builder.line_to(to.x, to.y);
                previous = offset;
            }
            PathSegment::QuadTo(control, point) => {
                let (to, offset) = snap_point(point);
                let shift = Point::from_xy(
                    f32::midpoint(previous.x, offset.x),
                    f32::midpoint(previous.y, offset.y),
                );
                builder.quad_to(control.x + shift.x, control.y + shift.y, to.x, to.y);
                previous = offset;
            }
            PathSegment::CubicTo(first, second, point) => {
                let (to, offset) = snap_point(point);
                builder.cubic_to(
                    first.x + previous.x,
                    first.y + previous.y,
                    second.x + offset.x,
                    second.y + offset.y,
                    to.x,
                    to.y,
                );
                previous = offset;
            }
            PathSegment::Close => builder.close(),
        }
    }
    builder.finish()
}

/// The nearest pixel corner and the offset taken to reach it.
fn snap_point(point: Point) -> (Point, Point) {
    let snapped = Point::from_xy(point.x.round(), point.y.round());
    (
        snapped,
        Point::from_xy(snapped.x - point.x, snapped.y - point.y),
    )
}

/// Offset that puts a thin span (`start`, `extent`) crisply on the grid.
fn shift_thin(start: f32, extent: f32) -> f32 {
    if extent >= MIN_SNAP_EXTENT {
        return 0.0;
    }
    if extent <= HAIRLINE {
        let centre = start + extent / 2.0;
        return (centre - 0.5).round() + 0.5 - centre;
    }
    start.round() - start
}

#[cfg(test)]
mod tests {
    use super::{rasterize, shift_thin};

    /// Alpha values that are neither empty nor full.
    fn partial_pixels(svg: &str, width: u32, height: u32) -> usize {
        let pixmap = rasterize(svg.as_bytes(), width, height).unwrap();
        pixmap
            .pixels()
            .iter()
            .filter(|pixel| !matches!(pixel.alpha(), 0 | 255))
            .count()
    }

    #[test]
    fn straight_edges_land_on_whole_pixels() {
        let rect = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
            <path d="M 2.3 1.6 L 9.6 1.6 L 9.6 10.4 L 2.3 10.4 Z"/></svg>"#;
        assert_eq!(partial_pixels(rect, 12, 12), 0);
    }

    #[test]
    fn scaled_artwork_snaps_after_scaling() {
        // 0.37 view-box units become 3.7 device pixels: snapping must happen in
        // device space, not in the view box.
        let rect = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2">
            <path d="M 0.21 0.37 L 1.58 0.37 L 1.58 1.61 L 0.21 1.61 Z"/></svg>"#;
        assert_eq!(partial_pixels(rect, 20, 20), 0);
    }

    #[test]
    fn hairlines_survive_and_stay_sharp() {
        let line = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
            <path d="M 1 4.2 L 9 4.2 L 9 5.2 L 1 5.2 Z"/></svg>"#;
        let pixmap = rasterize(line.as_bytes(), 10, 10).unwrap();
        let full = pixmap.pixels().iter().filter(|p| p.alpha() == 255).count();
        assert_eq!(full, 8, "one solid row eight pixels long");
        assert_eq!(partial_pixels(line, 10, 10), 0);
    }

    #[test]
    fn thin_spans_move_by_at_most_half_a_pixel() {
        for start in [0.0_f32, 0.2, 0.49, 0.5, 0.8, 3.3] {
            for extent in [0.5_f32, 1.0, 1.25, 1.6] {
                assert!(shift_thin(start, extent).abs() <= 0.5 + f32::EPSILON);
            }
        }
        assert!(shift_thin(1.3, 4.0).abs() < f32::EPSILON);
    }

    #[test]
    fn brand_artwork_renders() {
        for (svg, width, height) in [
            (
                include_bytes!("../assets/brand/symbol.svg").as_slice(),
                32,
                32,
            ),
            (
                include_bytes!("../assets/brand/wordmark.svg").as_slice(),
                69,
                24,
            ),
        ] {
            let pixmap = rasterize(svg, width, height).unwrap();
            let inked = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
            assert!(inked > 100, "artwork should cover pixels, got {inked}");
        }
    }

    #[test]
    fn rejects_bad_input() {
        assert!(rasterize(b"not svg", 8, 8).is_err());
        let ok = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>"#;
        assert!(rasterize(ok.as_bytes(), 0, 8).is_err());
    }
}
