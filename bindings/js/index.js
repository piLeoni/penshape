import init, { call } from './pkg/penshape_js.js'
import text from './pkg/wasm.js'

const bytes = Uint8Array.from(atob(text), (c) => c.charCodeAt(0))
await init({ module_or_path: bytes })

const ask = (name, ...given) => JSON.parse(call(name, JSON.stringify(given)))

/** What any of the shapes covers. */
export const union = (...shapes) => ask('union', shapes)
/** `a` without what `b` covers. */
export const difference = (a, b) => ask('difference', a, b)
/** What both cover. */
export const intersection = (a, b) => ask('intersection', a, b)
/** The shape grown by `distance` all around, with round corners; below zero it shrinks. */
export const buffer = (shape, distance) => ask('buffer', shape, distance)
/** What lies within `radius` of a line. Without `round` its ends are cut straight. */
export const bufferLine = (line, radius, round = true) => ask('bufferLine', line, radius, round)
/** A round shape of `radius` around `x`, `y`. */
export const disc = (x, y, radius) => ask('disc', x, y, radius)
/** The parts of the lines inside the shape, or with `outside` those that are not. */
export const clipLines = (lines, shape, outside = false) => ask('clipLines', lines, shape, outside)
/** The outlines of a shape and of its holes, as closed lines. */
export const rings = (shape) => ask('rings', shape)
/** Only the outlines, without those of holes. */
export const exteriorRings = (shape) => ask('exteriorRings', shape)
/** The shape without its holes. */
export const fillHoles = (shape) => ask('fillHoles', shape)
/** Lines joined end to end where exactly two ends meet. */
export const linemerge = (lines) => ask('linemerge', lines)
/** Pieces that are there more than once kept once, then joined. */
export const dedupeSegments = (lines) => ask('dedupeSegments', lines)
/** The part of a line between two distances along it, or null. */
export const substring = (line, start, end) => ask('substring', line, start, end)
/** A line cut into pieces `dash` long with `gap` between them. */
export const dashLine = (line, dash, gap) => ask('dashLine', line, dash, gap)
export const lineLength = (line) => ask('lineLength', line)
