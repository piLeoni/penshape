import math

import pytest

import penshape as ps


def square(x, y, side):
    return [[[(x, y), (x + side, y), (x + side, y + side), (x, y + side)]]]


def area(shape):
    def ring(points):
        return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1]))) / 2

    return sum(ring(p[0]) - sum(ring(hole) for hole in p[1:]) for p in shape)


def test_shapes_combine():
    a, b = square(0, 0, 10), square(5, 5, 10)
    assert area(ps.union(a, b)) == pytest.approx(175)
    assert area(ps.difference(a, b)) == pytest.approx(75)
    assert area(ps.intersection(a, b)) == pytest.approx(25)
    assert area(ps.union(a, square(20, 0, 10), b)) == pytest.approx(275)
    # However its rings go round, and as lists too.
    backwards = [[[list(p) for p in reversed(a[0][0])]]]
    assert area(ps.intersection(backwards, b)) == pytest.approx(25)
    assert ps.union() == [] and ps.difference([], a) == []


def test_holes_and_outlines():
    ring = ps.difference(square(0, 0, 10), square(3, 3, 4))
    assert area(ring) == pytest.approx(84) and len(ring[0]) == 2
    assert len(ps.rings(ring)) == 2 and len(ps.exterior_rings(ring)) == 1
    assert area(ps.fill_holes(ring)) == pytest.approx(100)
    assert area(ps.buffer(square(0, 0, 10), 1)) == pytest.approx(140 + math.pi, rel=0.01)
    assert area(ps.buffer(square(0, 0, 10), -1)) == pytest.approx(64)
    assert area(ps.disc(5, 5, 10)) == pytest.approx(math.pi * 100, rel=0.02)
    assert area(ps.buffer_line([(0, 0), (10, 0)], 1, round=False)) == pytest.approx(20)
    assert area(ps.buffer_line([(0, 0), (10, 0)], 1)) == pytest.approx(20 + math.pi, rel=0.01)


def test_lines():
    line = [(-5, 5), (15, 5)]
    inside = ps.clip_lines([line], square(0, 0, 10))
    assert [ps.line_length(l) for l in inside] == pytest.approx([10])
    outside = ps.clip_lines([line], square(0, 0, 10), outside=True)
    assert sorted(ps.line_length(l) for l in outside) == pytest.approx([5, 5])
    assert ps.linemerge([[(0, 0), (1, 0)], [(1, 0), (2, 0)]]) == [[(0, 0), (1, 0), (2, 0)]]
    assert sum(map(ps.line_length, ps.dedupe_segments([[(0, 0), (1, 0)], [(1, 0), (0, 0)]]))) == pytest.approx(1)
    assert ps.substring([(0, 0), (10, 0)], 2, 5) == [(2, 0), (5, 0)]
    assert [ps.line_length(d) for d in ps.dash_line([(0, 0), (10, 0)], 2, 2)] == pytest.approx([2, 2, 2])
    with pytest.raises(TypeError):
        ps.line_length("line")
