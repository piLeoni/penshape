//! Python bindings: `import penshape`.
//!
//! A point is `(x, y)`, a line a list of points, and a shape a list of
//! polygons, each a list of rings: its outline first, then its holes. Any
//! sequences come in; lists of tuples go out.

use geo::{Coord, LineString, MultiPolygon, Polygon};
use penshape_core as core;
use pyo3::prelude::*;

type Line = Vec<[f64; 2]>;
type Shape = Vec<Vec<Line>>;
type LineOut = Vec<(f64, f64)>;
type ShapeOut = Vec<Vec<LineOut>>;

fn line(points: Line) -> LineString<f64> {
    points.into_iter().map(|[x, y]| Coord { x, y }).collect()
}

fn lines(all: Vec<Line>) -> Vec<LineString<f64>> {
    all.into_iter().map(line).collect()
}

/// Whatever way its rings go round, and where its polygons overlap, it is
/// what they cover.
fn shape(polygons: Shape) -> MultiPolygon<f64> {
    let polygons = polygons.into_iter().filter(|rings| !rings.is_empty()).map(|rings| {
        let mut rings = rings.into_iter().map(line);
        let outline = rings.next().unwrap_or_else(|| LineString::new(vec![]));
        Polygon::new(outline, rings.collect())
    });
    core::union_all(&polygons.collect::<Vec<_>>())
}

fn line_out(line: &LineString<f64>) -> LineOut {
    line.0.iter().map(|c| (c.x, c.y)).collect()
}

fn lines_out(all: Vec<LineString<f64>>) -> Vec<LineOut> {
    all.iter().map(line_out).collect()
}

fn shape_out(shape: MultiPolygon<f64>) -> ShapeOut {
    let rings = |p: &Polygon<f64>| std::iter::once(p.exterior()).chain(p.interiors()).map(line_out).collect();
    shape.0.iter().map(rings).collect()
}

/// What any of the shapes covers.
#[pyfunction]
#[pyo3(signature = (*shapes))]
fn union(shapes: Vec<Shape>) -> ShapeOut {
    shape_out(shape(shapes.into_iter().flatten().collect()))
}

/// `a` without what `b` covers.
#[pyfunction]
fn difference(a: Shape, b: Shape) -> ShapeOut {
    shape_out(core::difference(&shape(a), &shape(b)))
}

/// What both cover.
#[pyfunction]
fn intersection(a: Shape, b: Shape) -> ShapeOut {
    shape_out(core::intersection(&shape(a), &shape(b)))
}

/// The shape grown by `distance` all around, with round corners; below zero it shrinks.
#[pyfunction]
fn buffer(of: Shape, distance: f64) -> ShapeOut {
    shape_out(core::buffer(&shape(of), distance))
}

/// What lies within `radius` of a line. Without `round` its ends are cut straight.
#[pyfunction]
#[pyo3(signature = (of, radius, round=true))]
fn buffer_line(of: Line, radius: f64, round: bool) -> ShapeOut {
    let of = line(of);
    shape_out(if round { core::buffer_line_round(&of, radius) } else { core::buffer_line_flat(&of, radius) })
}

/// A round shape of `radius` around `x`, `y`.
#[pyfunction]
fn disc(x: f64, y: f64, radius: f64) -> ShapeOut {
    shape_out(core::disc(Coord { x, y }, radius))
}

/// The parts of the lines inside the shape, or with `outside` those that are not.
#[pyfunction]
#[pyo3(signature = (of, to, outside=false))]
fn clip_lines(of: Vec<Line>, to: Shape, outside: bool) -> Vec<LineOut> {
    lines_out(core::clip_lines(&lines(of), &shape(to), outside))
}

/// The outlines of a shape and of its holes, as closed lines.
#[pyfunction]
fn rings(of: Shape) -> Vec<LineOut> {
    lines_out(core::rings(&shape(of)))
}

/// Only the outlines, without those of holes.
#[pyfunction]
fn exterior_rings(of: Shape) -> Vec<LineOut> {
    lines_out(core::exterior_rings(&shape(of)))
}

/// The shape without its holes.
#[pyfunction]
fn fill_holes(of: Shape) -> ShapeOut {
    shape_out(core::fill_holes(&shape(of)))
}

/// Lines joined end to end where exactly two ends meet.
#[pyfunction]
fn linemerge(of: Vec<Line>) -> Vec<LineOut> {
    lines_out(core::linemerge(&lines(of)))
}

/// Pieces that are there more than once kept once, then joined.
#[pyfunction]
fn dedupe_segments(of: Vec<Line>) -> Vec<LineOut> {
    lines_out(core::dedupe_segments(&lines(of)))
}

/// The part of a line between two distances along it, if there is any.
#[pyfunction]
fn substring(of: Line, start: f64, end: f64) -> Option<LineOut> {
    core::substring(&line(of), start, end).as_ref().map(line_out)
}

/// A line cut into pieces `dash` long with `gap` between them.
#[pyfunction]
fn dash_line(of: Line, dash: f64, gap: f64) -> Vec<LineOut> {
    lines_out(core::dash_line(&line(of), dash, gap))
}

#[pyfunction]
fn line_length(of: Line) -> f64 {
    core::line_length(&line(of))
}

#[pymodule]
fn penshape(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(union, m)?)?;
    m.add_function(wrap_pyfunction!(difference, m)?)?;
    m.add_function(wrap_pyfunction!(intersection, m)?)?;
    m.add_function(wrap_pyfunction!(buffer, m)?)?;
    m.add_function(wrap_pyfunction!(buffer_line, m)?)?;
    m.add_function(wrap_pyfunction!(disc, m)?)?;
    m.add_function(wrap_pyfunction!(clip_lines, m)?)?;
    m.add_function(wrap_pyfunction!(rings, m)?)?;
    m.add_function(wrap_pyfunction!(exterior_rings, m)?)?;
    m.add_function(wrap_pyfunction!(fill_holes, m)?)?;
    m.add_function(wrap_pyfunction!(linemerge, m)?)?;
    m.add_function(wrap_pyfunction!(dedupe_segments, m)?)?;
    m.add_function(wrap_pyfunction!(substring, m)?)?;
    m.add_function(wrap_pyfunction!(dash_line, m)?)?;
    m.add_function(wrap_pyfunction!(line_length, m)?)?;
    Ok(())
}
