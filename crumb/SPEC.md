# The `.crumb` file format

**Status:** draft. Nothing here is frozen yet: any part of it may change before version 1, and no
program writes it yet.

## 1. Introduction

A `.crumb` file holds triangle meshes for 3D printing, and their supports, rounded to a grid. It is a sibling of
[`.bread`](../SPEC.md), made from the same parts, for when the exact file is not needed, only the
shape that gets printed.

`.bread` keeps everything: every vertex bit for bit, every triangle in its order and from its first
corner. `.crumb` gives two of those up, on purpose, and is several times smaller for it
([appendix A](#appendix-a-how-small)):

- **Vertices are rounded to a grid** whose step is a power of two in millimetres. The file says
  which step it used. With the recommended step, 2⁻⁷ mm (about 7.8 µm), no vertex moves by more than
  6.8 µm, less than a third of the smallest detail a printer makes.
- **The order of the triangles and of the vertices is not kept, nor each triangle's first corner.**
  A printer does not use them, and they cost more to store than the coordinates' rounding saves.

`.crumb` is a separate format, with its own magic, so that a rounded file is never taken for a
lossless one. Where the exact file matters, `.bread` is the format to use, and it stays the default.

### 1.1 What is kept

A mesh read back from a `.crumb` file is the mesh that was written, after rounding:

- each vertex at the grid point nearest to it, so each coordinate moves by at most half a step;
- vertices of one shell that round to the same grid point, merged into one; vertices of different
  shells are never merged, so bodies that touch, such as a model and its supports, stay apart;
- every triangle, with its winding, except those that rounding left with two corners on the same
  point, which have no area, and those on the same three vertices, wound the same way, as another,
  which add nothing: both are dropped;
- each part's name;
- which parts are supports, and the documents that keep them editable ([6](#6-supports-supp)).

Not kept: the order of the triangles and vertices, each triangle's first corner, the exact bits of
the source's coordinates, and anything a source format stores beside the geometry, such as an STL
header or facet normals.

A `.crumb` file holds geometry only: no colours, textures, UV coordinates, materials or animation.

### 1.2 Terms

As in `.bread` ([1.2](../SPEC.md#12-terms)): a **writer** creates `.crumb` files, a **reader**
opens them, and a **payload** is the bytes of a chunk once decompressed.

A **shell** is a set of triangles joined through shared vertices: two triangles are in the same
shell when a chain of triangles, each sharing a vertex with the next, links them. A model printed
with its supports in one mesh is often many shells: the model, and each support that only touches
it.

## 2. Conformance

As in `.bread` ([2](../SPEC.md#2-conformance)): the key words "MUST", "MUST NOT", "SHOULD",
"SHOULD NOT", "MAY" and the others in BCP 14 are to be interpreted as described in
[RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)
when, and only when, they appear in all capitals.

## 3. Conventions

Byte order, counts, strings, malformed payloads, versions, units and axes are those of `.bread`
([3.1](../SPEC.md#31-byte-order-and-types) to [3.5](../SPEC.md#35-units-and-axes)): little-endian,
no padding; lengths in millimetres, right-handed with Z up; triangles wound counterclockwise seen
from outside. This document also uses:

| Type | Size | Meaning |
|---|---|---|
| `i8` | 1 byte | signed integer, two's complement |

## 4. Container

The container is that of `.bread` ([4](../SPEC.md#4-container)): chunks with a tag, a version, a
Zstandard frame and a CRC-32, read and checked the same way, with the same size limits. Only the
header differs:

| Offset | Field | Type | Value |
|---|---|---|---|
| 0 | magic | 8 bytes | `43 52 55 4D 42 00 0D 0A`: `CRUMB`, NUL, CR, LF |
| 8 | container version | `u16` | `1` |

So every file starts with these ten bytes: `43 52 55 4D 42 00 0D 0A 01 00`. A `.bread` reader
refuses a `.crumb` file at its magic, and a `.crumb` reader a `.bread` file.

Tags follow the rules of `.bread` ([7](../SPEC.md#7-chunk-registry)): uppercase tags are official
and listed below, lowercase tags are private to a program, and a reader skips every tag it does not
know.

| Tag | Version | Per file | Holds | Section |
|---|---|---|---|---|
| `PART` | 1 | any number | one part: a rounded mesh and its name | [5](#5-part-part) |
| `THMB` | 1 | at most one | a small picture of the file, as a PNG | [`.bread` 8](../SPEC.md#8-thumbnail-thmb) |
| `META` | 1 | at most one | who made the file, its license, and lasting ids for its parts | [`.bread` 12](../SPEC.md#12-metadata-meta) |
| `SUPP` | 1 | at most one | editable supports, as a program's documents | [6](#6-supports-supp) |

`THMB` and `META` are read and written as in `.bread`, with one change: a `META` subject other than
`FFFFFFFF` is a part index, the parts being the `PART` chunks numbered from 0 in file order.

There is no scene. The parts share one space, and each is shown where its coordinates put it.

## 5. Part (`PART`)

A `PART` chunk holds one mesh: its triangles, its vertices on the grid, and its name. This section
describes chunk version 1.

### 5.1 Layout

| Field | Type | Meaning |
|---|---|---|
| name | optional string | the part's name, such as the file it was made from |
| step | `i8` | the grid step is 2^*step* millimetres; from −16 to 0 |
| vertex count | `u32` | how many vertices the part has |
| triangle count | `u32` | how many triangles the part has |
| index buffer | byte string | the triangles ([5.2](#52-triangles)) |
| tables | byte string | the residuals' rANS tables ([5.4](#54-residuals)) |
| stream | byte string | the residuals' rANS stream ([5.4](#54-residuals)) |
| raw bits | byte string | the residuals' raw bits ([5.4](#54-residuals)) |

A reader MUST refuse as malformed a step below −16 or above 0.

**Coordinates.** A vertex is three integers, X, Y and Z, each from −2²⁴ to 2²⁴. Its position in
millimetres is (X × 2^*step*, Y × 2^*step*, Z × 2^*step*). Every such position is an `f32` exactly,
so a reader that keeps positions as `f32` loses nothing.

With step −7, coordinates reach ±131 m; with step −16, ±256 mm. A writer picks a step whose range
holds the part.

### 5.2 Triangles

The index buffer holds the triangles, in the order the writer picked, encoded with version 1 of
the triangle codec and read and checked as in `.bread` ([6.4](../SPEC.md#64-triangles)). Each
triangle's first corner is the one the codec returns: nothing turns it back.

Every vertex is a corner of at least one triangle, so a part has at most three times as many
vertices as triangles. A reader MUST refuse as malformed:

- a vertex count more than three times the triangle count, before allocating for it;
- a vertex that no triangle names;
- a triangle with two corners on the same vertex.

The numbering of the vertices is the writer's. Vertices are predicted from the ones numbered before
them ([5.3](#53-prediction)), so a writer SHOULD number them in the order the triangles first use
them, as it gives them to the codec.

A writer MUST NOT store two vertices of one shell at the same grid point, nor two triangles on the
same three vertices wound the same way, whatever their first corners. A reader need not check
either. Vertices of different shells MAY share a grid point: that is how two bodies touch without
becoming one. Two
triangles on the same three vertices wound opposite ways are allowed: they can be the faces of two
solids that touch.

### 5.3 Prediction

Each vertex is stored as its difference from a **prediction** made from the vertices before it.
Vertices are decoded in increasing number, so vertex *v* is predicted from vertices 0 to *v* − 1
and from the triangles.

The prediction is the one of `.bread` ([6.8](../SPEC.md#68-version-2-vertex-prediction)), done on
integers. Every value below is a 64-bit signed integer. Three sums of 3 components start at 0, each
with a count: *para*, *mid* and *near*. Then, for each triangle that has *v* as a corner, once each,
in order:

1. Let *k* be the first corner of the triangle that is *v*, and *a* and *b* the corners after it:
   corners *k* + 1 and *k* + 2, modulo 3. Let **A** and **B** be their coordinates.
2. If *a* < *v*, add **A** to *near*, and count 1. Then, if *b* < *v*, add **B** to *near*, and
   count 1.
3. If both *a* < *v* and *b* < *v*:
   - add **A** + **B** to *mid*, and count 2;
   - find the first triangle, among all of them but this one, that has an edge between *a* and
     *b*. A triangle's edges are its corner pairs (1st, 2nd), (2nd, 3rd) and (3rd, 1st), in either
     direction. If there is one, let *c* be its first corner that is neither *a* nor *b*. If there
     is such a *c* and *c* < *v*, add (**A** + **B**) − **C** to *para*, and count 1.

The prediction is the first of these with a count above 0: *para*, *mid*, *near*. Each component,
for a sum *s* and a count *n*, is ⌊(2*s* + *n*) / (2*n*)⌋: the quotient rounded to the nearest
integer, halves up. If all three counts are 0, the prediction is vertex *v* − 1, or (0, 0, 0) for
vertex 0.

No sum can overflow: a part has fewer than 2³² triangles, and each adds at most 3 × 2²⁴ to a
component.

**The residual.** For each component, the residual is zigzag(*x* − *p*) for coordinate *x* and
prediction *p*: 2*d* for *d* ≥ 0 and −2*d* − 1 for *d* < 0, with *d* = *x* − *p*. A reader undoes
it, *x* = *p* + *d*, and MUST refuse as malformed a residual that gives a coordinate outside −2²⁴
to 2²⁴.

### 5.4 Residuals

The residuals, vertex by vertex, x, y then z, are coded with static rANS exactly as coding `1` of
`.bread` codes them ([6.9](../SPEC.md#69-version-2-vertex-codings)): the same symbols and raw bits,
the same contexts, and the same tables, stream and raw bits parts, each a byte string here.

## 6. Supports (`SUPP`)

Supports are printed like any part, so in a `.crumb` file they are a part: a reader that knows
nothing about supports shows them and prints them. The `SUPP` chunk says which parts are supports,
and keeps each one's document, so that the program that made them can still edit them. This section
describes chunk version 1.

The payload is the envelope of `.bread`'s `SUPP` ([`.bread` 7.3](../SPEC.md#supp-and-holw-the-envelope)),
with part indices for node indices:

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| model | `u32` | the part index of the model the supports stand on |
| supports | `u32` | the part index of the supports |
| generator | byte string | the name of what wrote the document, as UTF-8 text, such as `df` |
| document version | `u32` | the generator's own version of the document |
| document | byte string | the document |

The last five fields repeat for every entry, so each entry takes at least 20 bytes. The supports'
part holds their mesh, rounded like any part, as the program that wrote the document builds it from
the document. A reader that reads `SUPP`:

- MUST refuse the chunk as malformed if a generator name is not valid UTF-8;
- MUST refuse the file if a model or a supports part names no part;
- MUST refuse the file if two entries name the same model, or the same supports part, or if a
  supports part is also the model of an entry;
- SHOULD treat an entry whose generator it does not know, or whose document version is newer than
  the ones it supports, as if the entry were absent: its supports stay a part like any other.

What a document holds, and in which space, is up to its generator. The parts of a `.crumb` file are
in world space, so a writer that converts a `.bread` file SHOULD copy a `SUPP` entry only when the
world transform of both its leaves is the identity, unless it is the generator and can rewrite the
document. It then writes the support preview's mesh ([`.bread` 9](../SPEC.md#9-support-preview-sprv)),
or the mesh it rebuilds from the document, as the supports' part.

A program that changes the supports writes their part again from the new document. A program that
changes the model they stand on and cannot rebuild the supports drops the entry, and keeps or
drops the supports' part as its user chooses.

## 7. Writing a `.crumb` file

A writer:

- SHOULD use step −7 (about 7.8 µm), and MAY use another when asked to: −8 (about 3.9 µm) or −10
  (about 1 µm) for a mesh that should stay closer to what it was, or a coarser step for a large
  part;
- rounds each coordinate to the nearest grid point, a half either way;
- finds the shells of the source mesh, before rounding;
- merges the vertices of each shell that round to the same point, and never merges vertices of
  different shells, even at the same point; then drops the triangles left with two corners
  on one vertex, and every triangle on the same three vertices, wound the same way, as one before
  it;
- SHOULD order the triangles for the codec, for example with meshoptimizer's vertex cache optimizer,
  then number the vertices by first use in that order ([5.2](#52-triangles));
- MAY build the rANS tables any way that fits the rules of `.bread`, such as from how often each
  symbol comes in each context.

From a `.bread` file, a writer places each leaf's mesh with its world transform
([`.bread` 5.4](../SPEC.md#54-placing-the-meshes)), in `f64`, before rounding, and writes each leaf
as a part.

A `.crumb` file converts to `.bread` with nothing lost: each part becomes a `MESH` chunk shown by
one leaf, its positions the `f32` values of [5.1](#51-layout). The way back rounds again, to the
same points if the step is the same.

## Appendix A. How small

A prototype measured 229 miniature models: one in ten of a corpus of 2,288, 15 GB of binary STL.
It used the vertex prediction of `.bread` on the grid coordinates, the way this format does. Every
file was read back and checked against the rounded mesh, and the distance from the original surface
was measured on up to 40,000 points of each model.

| | max. distance from the original | smaller than lossless `.bread` | smaller than STL |
|---|---|---|---|
| lossless `.bread` | 0 | 1× | 14× |
| step −10 (~1 µm) | 0.8 µm | 3.0× | 42× |
| step −8 (~3.9 µm) | 3.3 µm | 3.7× | 52× |
| step −7 (~7.8 µm), recommended | 6.1 µm for half the models, up to 37 µm on one | 3.9× | 56× |
| fewer triangles (simplified) | 30–400 µm | 2.6–3.7× | 37–53× |

Most of the gain comes from not keeping the order. Past step −7 there is little left to gain, and
rounding merges more and more of the finest details: at step −7, 2.9% of the vertices merge with a
neighbour, and on one model of the 229 a detail finer than the grid closed up by 37 µm. Simplifying the mesh does not pay: the files are no
smaller, because what remains costs more per triangle, and the surface moves by far more than the
grid moves it.

## Appendix B. Media type

The media type proposed for `.crumb` files is `model/vnd.crumb`, with the file extension `.crumb`.
It will be registered once the format is frozen.

What `.bread` carries beyond meshes and supports, such as hollowed models, paint, volumes and
program data, is not part of `.crumb`: a writer that converts a `.bread` file leaves it out.
