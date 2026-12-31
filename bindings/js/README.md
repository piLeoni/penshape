# penshape

Shapes for pen plotters, and how they combine: the Rust library [penshape](https://github.com/piLeoni/penshape) as WebAssembly, for Node and the browser. MIT.

```sh
npm install penshape
```

```js
import { clipLines, difference, disc, rings } from 'penshape'

const square = [[[[0, 0], [40, 0], [40, 40], [0, 40]]]]
const moon = difference(disc(20, 20, 15), disc(27, 16, 12))
const hatch = Array.from({ length: 20 }, (_, i) => [[0, i * 2], [40, i * 2]])
const strokes = [...clipLines(hatch, moon), ...rings(difference(square, moon))]
```

A point is `[x, y]`, a line a list of points, and a shape a list of polygons, each a list of rings: its outline first, then its holes. Any unit; whichever way the rings go round. It is an ES module, and nothing has to be fetched or set up.

| | |
|---|---|
| `union(...shapes)`, `difference(a, b)`, `intersection(a, b)` | shapes combined |
| `buffer(shape, distance)` | grown all around, or shrunk below zero |
| `bufferLine(line, radius, round = true)` | what lies within `radius` of a line |
| `disc(x, y, radius)` | a round shape |
| `clipLines(lines, shape, outside = false)` | the parts of lines inside a shape, or outside it |
| `rings(shape)`, `exteriorRings(shape)` | outlines as closed lines, with or without those of holes |
| `fillHoles(shape)` | the shape without its holes |
| `linemerge(lines)` | lines joined end to end |
| `dedupeSegments(lines)` | what is there twice kept once |
| `substring(line, start, end)`, `dashLine(line, dash, gap)`, `lineLength(line)` | a piece of a line, dashes, its length |

To fill a shape with a pattern see its sibling [penfill](https://www.npmjs.com/package/penfill), and for pictures [pentrace](https://www.npmjs.com/package/pentrace).
