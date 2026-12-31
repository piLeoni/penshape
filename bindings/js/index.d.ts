export type Point = [number, number]
export type Line = Point[]
/** Polygons, each a list of rings: its outline first, then its holes. Whichever way they go round. */
export type Shape = Line[][]

/** What any of the shapes covers. */
export function union(...shapes: Shape[]): Shape
/** `a` without what `b` covers. */
export function difference(a: Shape, b: Shape): Shape
/** What both cover. */
export function intersection(a: Shape, b: Shape): Shape
/** The shape grown by `distance` all around, with round corners; below zero it shrinks. */
export function buffer(shape: Shape, distance: number): Shape
/** What lies within `radius` of a line. Without `round` its ends are cut straight. */
export function bufferLine(line: Line, radius: number, round?: boolean): Shape
/** A round shape of `radius` around `x`, `y`. */
export function disc(x: number, y: number, radius: number): Shape
/** The parts of the lines inside the shape, or with `outside` those that are not. */
export function clipLines(lines: Line[], shape: Shape, outside?: boolean): Line[]
/** The outlines of a shape and of its holes, as closed lines. */
export function rings(shape: Shape): Line[]
/** Only the outlines, without those of holes. */
export function exteriorRings(shape: Shape): Line[]
/** The shape without its holes. */
export function fillHoles(shape: Shape): Shape
/** Lines joined end to end where exactly two ends meet. */
export function linemerge(lines: Line[]): Line[]
/** Pieces that are there more than once kept once, then joined. */
export function dedupeSegments(lines: Line[]): Line[]
/** The part of a line between two distances along it, or null. */
export function substring(line: Line, start: number, end: number): Line | null
/** A line cut into pieces `dash` long with `gap` between them. */
export function dashLine(line: Line, dash: number, gap: number): Line[]
export function lineLength(line: Line): number
