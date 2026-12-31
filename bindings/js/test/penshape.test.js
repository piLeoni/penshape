import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as ps from '../index.js'

const square = (x, y, side) => [[[[x, y], [x + side, y], [x + side, y + side], [x, y + side]]]]
const ring = (points) => Math.abs(points.reduce((sum, a, i) => { const b = points[(i + 1) % points.length]; return sum + a[0] * b[1] - b[0] * a[1] }, 0)) / 2
const area = (shape) => shape.reduce((sum, [outline, ...holes]) => sum + ring(outline) - holes.reduce((s, h) => s + ring(h), 0), 0)
const near = (a, b, by = 1e-9) => assert.ok(Math.abs(a - b) <= by * Math.max(1, Math.abs(b)), `${a} is not ${b}`)

test('shapes combine', () => {
  const [a, b] = [square(0, 0, 10), square(5, 5, 10)]
  near(area(ps.union(a, b)), 175)
  near(area(ps.difference(a, b)), 75)
  near(area(ps.intersection(a, b)), 25)
  near(area(ps.union(a, square(20, 0, 10), b)), 275)
  near(area(ps.intersection([[[...a[0][0]].reverse()]], b)), 25)
  assert.deepEqual([ps.union(), ps.difference([], a)], [[], []])
})

test('holes and outlines', () => {
  const holed = ps.difference(square(0, 0, 10), square(3, 3, 4))
  near(area(holed), 84)
  assert.deepEqual([holed[0].length, ps.rings(holed).length, ps.exteriorRings(holed).length], [2, 2, 1])
  near(area(ps.fillHoles(holed)), 100)
  near(area(ps.buffer(square(0, 0, 10), 1)), 140 + Math.PI, 0.01)
  near(area(ps.buffer(square(0, 0, 10), -1)), 64)
  near(area(ps.disc(5, 5, 10)), Math.PI * 100, 0.02)
  near(area(ps.bufferLine([[0, 0], [10, 0]], 1, false)), 20)
  near(area(ps.bufferLine([[0, 0], [10, 0]], 1)), 20 + Math.PI, 0.01)
})

test('lines', () => {
  const line = [[-5, 5], [15, 5]]
  assert.deepEqual(ps.clipLines([line], square(0, 0, 10)).map(ps.lineLength), [10])
  assert.deepEqual(ps.clipLines([line], square(0, 0, 10), true).map(ps.lineLength), [5, 5])
  assert.deepEqual(ps.linemerge([[[0, 0], [1, 0]], [[1, 0], [2, 0]]]), [[[0, 0], [1, 0], [2, 0]]])
  near(ps.dedupeSegments([[[0, 0], [1, 0]], [[1, 0], [0, 0]]]).map(ps.lineLength).reduce((a, b) => a + b), 1)
  assert.deepEqual(ps.substring([[0, 0], [10, 0]], 2, 5), [[2, 0], [5, 0]])
  assert.equal(ps.substring([[0, 0], [10, 0]], 20, 30), null)
  assert.deepEqual(ps.dashLine([[0, 0], [10, 0]], 2, 2).map(ps.lineLength), [2, 2, 2])
  assert.throws(() => ps.lineLength('line'), /line:/)
  assert.throws(() => ps.buffer(square(0, 0, 1)), /distance/)
})
