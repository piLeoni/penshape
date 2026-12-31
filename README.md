# penshape

Shapes for pen plotters, and how they combine. A Rust library, MIT.

- union, difference and intersection of shapes
- lines cut to a shape, inside or outside it
- outlines at a distance from a shape or a line
- strokes joined end to end, doubles left out, dashes, a piece of a line

Shapes are polygons and lines of the [`geo`](https://crates.io/crates/geo) crate, in any unit.

```rust
use penshape::{clip_lines, disc};
use geo::{coord, LineString};

let circle = disc(coord! { x: 0.0, y: 0.0 }, 10.0);
let line = LineString::from(vec![(-20.0, 0.0), (20.0, 0.0)]);
let inside = clip_lines(&[line], &circle, false);
```

It was taken out of [draw.land](https://draw.land), which uses it for its maps. Sibling of [penfill](https://github.com/piLeoni/penfill), which fills shapes with patterns.

Also for Python (`pip install penshape`, [how](bindings/python/README.md)) and, as WebAssembly, for Node and the browser (`npm install penshape`, [how](bindings/js/README.md)).

Its functions may still change.
