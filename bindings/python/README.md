# penshape

Shapes for pen plotters, and how they combine: the Python face of the Rust library [penshape](https://github.com/piLeoni/penshape). MIT.

```sh
pip install penshape
```

```python
import penshape as ps

square = [[[(0, 0), (40, 0), (40, 40), (0, 40)]]]
moon = ps.difference(ps.disc(20, 20, 15), ps.disc(27, 16, 12))
hatch = [[(0, y), (40, y)] for y in range(0, 40, 2)]
strokes = ps.clip_lines(hatch, moon) + ps.rings(ps.difference(square, moon))
```

A point is `(x, y)`, a line a list of points, and a shape a list of polygons, each a list of rings: its outline first, then its holes. Any unit; whichever way the rings go round.

| | |
|---|---|
| `union(*shapes)`, `difference(a, b)`, `intersection(a, b)` | shapes combined |
| `buffer(shape, distance)` | grown all around, or shrunk below zero |
| `buffer_line(line, radius, round=True)` | what lies within `radius` of a line |
| `disc(x, y, radius)` | a round shape |
| `clip_lines(lines, shape, outside=False)` | the parts of lines inside a shape, or outside it |
| `rings(shape)`, `exterior_rings(shape)` | outlines as closed lines, with or without those of holes |
| `fill_holes(shape)` | the shape without its holes |
| `linemerge(lines)` | lines joined end to end |
| `dedupe_segments(lines)` | what is there twice kept once |
| `substring(line, start, end)`, `dash_line(line, dash, gap)`, `line_length(line)` | a piece of a line, dashes, its length |

To fill a shape with a pattern see its sibling [penfill](https://pypi.org/project/penfill/), and for pictures [pentrace](https://pypi.org/project/pentrace/).
