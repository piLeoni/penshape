//! WebAssembly bindings: the npm package `penshape`. Shapes and lines cross
//! as JSON text, which `index.js` hides.

use geo::{Coord, LineString, MultiPolygon, Polygon};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

type Line = Vec<[f64; 2]>;
type Shape = Vec<Vec<Line>>;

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
    penshape::union_all(&polygons.collect::<Vec<_>>())
}

fn line_out(line: &LineString<f64>) -> Value {
    line.0.iter().map(|c| json!([c.x, c.y])).collect()
}

fn lines_out(all: Vec<LineString<f64>>) -> Value {
    all.iter().map(line_out).collect()
}

fn shape_out(shape: MultiPolygon<f64>) -> Value {
    let rings = |p: &Polygon<f64>| std::iter::once(p.exterior()).chain(p.interiors()).map(line_out).collect::<Value>();
    shape.0.iter().map(rings).collect()
}

/// The arguments one after the other, each as what the function takes.
struct Given(std::vec::IntoIter<Value>);

impl Given {
    fn next<T: DeserializeOwned>(&mut self, what: &str) -> Result<T, JsError> {
        let value = self.0.next().ok_or_else(|| JsError::new(&format!("{what} is missing")))?;
        serde_json::from_value(value).map_err(|e| JsError::new(&format!("{what}: {e}")))
    }

    fn shape(&mut self, what: &str) -> Result<MultiPolygon<f64>, JsError> {
        self.next(what).map(shape)
    }
}

/// `function` with `given`, a JSON list of its arguments; the answer is JSON.
#[wasm_bindgen]
pub fn call(function: &str, given: &str) -> Result<String, JsError> {
    let list: Vec<Value> = serde_json::from_str(given).map_err(|e| JsError::new(&e.to_string()))?;
    let mut given = Given(list.into_iter());
    let answer = match function {
        "union" => shape_out(shape(given.next::<Vec<Shape>>("shapes")?.into_iter().flatten().collect())),
        "difference" => shape_out(penshape::difference(&given.shape("a")?, &given.shape("b")?)),
        "intersection" => shape_out(penshape::intersection(&given.shape("a")?, &given.shape("b")?)),
        "buffer" => shape_out(penshape::buffer(&given.shape("shape")?, given.next("distance")?)),
        "bufferLine" => {
            let (of, radius, round): (_, f64, bool) = (line(given.next("line")?), given.next("radius")?, given.next("round")?);
            shape_out(if round { penshape::buffer_line_round(&of, radius) } else { penshape::buffer_line_flat(&of, radius) })
        }
        "disc" => shape_out(penshape::disc(Coord { x: given.next("x")?, y: given.next("y")? }, given.next("radius")?)),
        "clipLines" => {
            let (of, to) = (lines(given.next("lines")?), given.shape("shape")?);
            lines_out(penshape::clip_lines(&of, &to, given.next("outside")?))
        }
        "rings" => lines_out(penshape::rings(&given.shape("shape")?)),
        "exteriorRings" => lines_out(penshape::exterior_rings(&given.shape("shape")?)),
        "fillHoles" => shape_out(penshape::fill_holes(&given.shape("shape")?)),
        "linemerge" => lines_out(penshape::linemerge(&lines(given.next("lines")?))),
        "dedupeSegments" => lines_out(penshape::dedupe_segments(&lines(given.next("lines")?))),
        "substring" => {
            let of = line(given.next("line")?);
            penshape::substring(&of, given.next("start")?, given.next("end")?).as_ref().map_or(Value::Null, line_out)
        }
        "dashLine" => lines_out(penshape::dash_line(&line(given.next("line")?), given.next("dash")?, given.next("gap")?)),
        "lineLength" => json!(penshape::line_length(&line(given.next("line")?))),
        other => return Err(JsError::new(&format!("no function {other}"))),
    };
    Ok(answer.to_string())
}
