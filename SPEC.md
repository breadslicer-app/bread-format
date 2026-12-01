# The `.bread` file format

**Status:** version 3, frozen (tag `spec-v3`). It adds to version 2 (tag `spec-v2`) the program
data and volume chunks, a second version of the surface paint chunk and of its document, and the
rules by which several programs share one file. A file valid by version 2 stays valid and means
the same; version 1 is the tag `spec-v1`. From here on, what this document describes
changes only through new versions ([3.6](#36-stability)).

## 1. Introduction

A `.bread` file holds triangle meshes, and a scene that places them, as small as they can be
stored without losing anything. It is meant to replace STL wherever a model goes from one program
or person to another, and it has room for data that only some applications use, such as a slicer's
editable supports.

Lossless means that a mesh read back from a `.bread` file is the mesh that was written:

- every vertex coordinate, bit for bit;
- every triangle, in the same order, starting at the same corner.

A `.bread` file holds geometry only: no colours, textures, UV coordinates, materials or animation.

### 1.1 Overview

A file is a short header followed by chunks. Each chunk has a four-byte tag that says what it
holds, a version of its own, and a payload that is compressed and guarded by a checksum. The
[container](#4-container) section describes this layer; the sections after it describe what the
payloads hold.

### 1.2 Terms

- **Writer:** a program that creates `.bread` files.
- **Reader:** a program that opens them.
- **Payload:** the bytes of a chunk once decompressed. The chunk layouts in this document describe
  payloads.

## 2. Conformance

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT",
"RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as
described in BCP 14 ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)) when, and only when, they appear in all
capitals, as shown here.

Requirements on writers say what a valid file is. Requirements on readers say how to treat any
file, valid or not.

## 3. Conventions

### 3.1 Byte order and types

All multi-byte values are little-endian. Fields follow one another with no padding or alignment.

| Type | Size | Meaning |
|---|---|---|
| `u8`, `u16`, `u32`, `u64` | 1, 2, 4, 8 bytes | unsigned integer |
| `f32` | 4 bytes | IEEE 754 binary32 floating-point number |
| `f64` | 8 bytes | IEEE 754 binary64 floating-point number |

Floating-point values are kept bit for bit. Readers and writers MUST NOT change their bits, for
example by flushing subnormals to zero, turning negative zero into zero, or rewriting NaNs.

### 3.2 Counts and strings

- **Count:** a `u32` giving how many items follow. A list is stored as its count followed by its
  items, unless its section says otherwise, so a list holds at most 2³² − 1 items.
- **Byte string:** a `u32` length, then that many bytes.
- **Optional string:** a `u8` presence flag. `0` means the string is absent, and nothing follows.
  `1` means it is present, and a byte string follows that holds UTF-8 text. An empty string
  (present, length 0) and an absent one are different values.

### 3.3 Malformed payloads

A payload is malformed when:

- it ends before its last field;
- bytes remain after its last field;
- a field holds a value this document does not allow, such as a presence flag other than `0` or
  `1`, or a string that is not valid UTF-8.

A reader MUST report a malformed payload as an error and MUST NOT guess at what it meant.

A reader MUST NOT allocate memory for a count or a length before checking it against the bytes left
in the payload: items that take at least *k* bytes each cannot number more than the bytes left
divided by *k*. This way a damaged count cannot make a reader ask for more memory than the file
holds.

Some rules below say that a reader MUST refuse the file because of what a chunk names or holds, such
as a scene whose mesh count does not match the file, or a supports entry that names no leaf. That
chunk is malformed too: a reader that says why it refuses a file ([4.4](#44-reading-a-file))
reports a malformed payload of the chunk whose section states the rule.

### 3.4 Versions

Versions are `u16` numbers that start at 1 and only go up, so 0 is no version. They live in two
places:

- **The container version**, in the file header, covers the header and the chunk layout. A reader
  MUST refuse a file whose container version is newer than the ones it supports.
- **The chunk version**, in each chunk's header, covers that chunk's payload. It goes up when the
  payload layout changes, independently of every other chunk.

A reader MUST skip a chunk whose tag it does not know and go on reading the file. This is how new
kinds of chunks are added without breaking existing readers.

A reader MUST refuse a file that holds a chunk it knows at a version newer than the ones it
supports. Skipping such a chunk could lose data the rest of the file depends on.

A reader MUST refuse a file whose container version is 0, or that holds a chunk it knows at
version 0, as it refuses a newer one.

### 3.5 Units and axes

The format has no unit field: like STL, it fixes one.

- **Lengths are millimetres.** Every coordinate and every translation is in millimetres. A writer
  that converts from another unit, such as inches or metres, scales the coordinates on the way in.
- **Axes are right-handed, with Z up.** The XY plane is the build plate, the plane a printer builds
  on, and +Z points away from it.
- **Triangles face outward when wound counterclockwise.** Seen from outside the solid, a
  triangle's corners SHOULD go counterclockwise, so the right-hand rule gives its outward normal,
  as in STL. Readers keep the winding as it is stored ([6.1](#61-what-is-kept)).

Nothing in a file says where the build plate is: a mesh may sit anywhere, and placing it on the
plate is up to the program that prints it.

### 3.6 Stability

This is version 3 of this document. Version 1, frozen at the tag `spec-v1`, describes the container
and the chunks up to `SURF`. Version 2, frozen at `spec-v2`, adds the role chunk
([11](#11-roles-role)) and the metadata chunk ([12](#12-metadata-meta)). Version 3 adds the program
data chunk ([13](#13-program-data-prog)), the volume chunk ([14](#14-volumes-volm)), version 2 of the
surface paint chunk, whose entries name their program, and version 2 of its document, with its
kind 3 ([10.1](#101-layout)). It says what each program owns in a file it shares with others, and
that a program that writes a file back changes only its own data
([7.4](#74-several-programs-one-file)): version 2 let it drop the chunks it did not know. It also
says where a hollowed model's original is placed ([7.3](#holw-hollowed-models)), which version 2
left unsaid, and asks programs to keep their own settings in the program data chunk rather than in
a private chunk ([7.2](#72-private-chunks)). It changes nothing else. Every layout described here is fixed: the
container's, and each chunk version's in the [chunk registry](#71-official-chunks). A change to one
is made as a new version of it ([Versions](#34-versions)), or as a new chunk, never by editing the
version described here. A new version of this document may add chunks and versions, and may say more
where this text is unclear, but a file that is valid by an earlier version stays valid, and means
the same.

A reader that supports a later version of the container or of a chunk SHOULD keep reading the
versions described here, so that a file written today keeps opening. For `MESH` this is a
requirement: a reader that reads it MUST read versions 1 and 2 ([6.6](#66-version-2)). The one
exception is version 1 of `SUPP` and `HOLW`, written only while this document was a draft, which a
reader MAY skip ([7.3](#73-application-chunks)).

The conformance files in `conformance/` belong to this version: a reader of version 3 reads each
valid file as its description says, and refuses each invalid one for its reason. A reader of an
earlier version skips the chunks a later version adds, and treats as absent the paint a later
version adds, so the invalid files that are invalid only because of one of them are not invalid to
it. A reader of an earlier version that reads `SURF` refuses a file with the surface paint chunk at
version 2, as it refuses any chunk it knows at a newer version ([3.4](#34-versions)). The edits in
`conformance/edits/` belong to this version too: each says whether
[7.4](#74-several-programs-one-file) lets a program make it.

## 4. Container

A file is a header followed by chunks, one after another, until the end of the file. There is no
index, no end marker and no padding between chunks.

```text
header   magic, container version
chunk    tag, chunk version, raw length, stored length, CRC-32, stored bytes
chunk    ...
```

### 4.1 Header

| Offset | Field | Type | Value |
|---|---|---|---|
| 0 | magic | 8 bytes | `42 52 45 41 44 00 0D 0A`: `BREAD`, NUL, CR, LF |
| 8 | container version | `u16` | `1` |

The magic is built the way PNG's is:

- `BREAD` names the format to anyone looking at the bytes;
- the NUL byte makes tools that guess whether a file is text treat it as binary;
- CR LF catches a file that went through a text-mode transfer: turning line endings from CR LF
  into LF, or from LF into CR LF, changes the magic. A transfer that leaves the magic alone but
  changes bytes further on is caught by the chunk checksums.

This document describes container version 1, so every file starts with these ten bytes:
`42 52 45 41 44 00 0D 0A 01 00`.

### 4.2 Chunks

| Offset | Field | Type | Meaning |
|---|---|---|---|
| 0 | tag | 4 bytes | what the chunk holds |
| 4 | chunk version | `u16` | the layout of this chunk's payload |
| 6 | raw length | `u64` | the length of the payload, in bytes |
| 14 | stored length | `u64` | the length of the stored bytes |
| 22 | CRC | `u32` | the CRC-32 of the stored bytes |
| 26 | stored bytes | stored length | the payload, compressed |

Offsets count from the start of the chunk, and the next chunk starts right after the stored bytes.

- **Tag:** four bytes, compared byte for byte. The official tags are four ASCII letters, listed in
  the [chunk registry](#7-chunk-registry), which also says how other programs name chunks of their
  own.
- **Chunk version:** see [Versions](#34-versions).
- The container does not limit how many chunks of a tag a file holds, or their order. Each chunk's
  section does.

### 4.3 Stored bytes and checksum

The stored bytes are one Zstandard frame ([RFC 8878](https://www.rfc-editor.org/rfc/rfc8878)) that
decompresses to the payload, and nothing else: not several frames in a row, not a skippable frame,
and no bytes after the frame. So the stored bytes start with the frame magic `28 B5 2F FD`.

- A writer MUST NOT write a frame that needs a dictionary.
- A writer SHOULD NOT write a frame whose window is larger than 8 MB. RFC 8878 recommends that
  limit so that every decoder can read the frame.
- The compression level is the writer's choice. A reader does not need to know it, and two writers
  may store the same payload as different bytes.

The CRC is the CRC-32 used by zlib, gzip and PNG: polynomial `0x04C11DB7`, input and output
reflected, initial value `0xFFFFFFFF`, final XOR `0xFFFFFFFF`. As a check, the CRC-32 of the nine
ASCII bytes `123456789` is `0xCBF43926`. It covers the stored bytes only, not the chunk header, and
unlike PNG's it is stored little-endian, like every other field.

### 4.4 Reading a file

A reader checks the header, then reads chunks until the file ends right after a chunk's stored
bytes. For each chunk it reads the 26-byte chunk header and the stored bytes, checks the CRC, and
then skips the chunk, refuses the file, or decompresses the payload, as the table says.

| What the reader finds | What it MUST do |
|---|---|
| fewer than 8 bytes, or 8 bytes that are not the magic | refuse the input: it is not a `.bread` file |
| a container version newer than the ones it supports | refuse the file |
| the file ends inside the container version, a chunk header or the stored bytes | refuse the file: it is cut short |
| a CRC that does not match the stored bytes, in any chunk | refuse the file: it is damaged |
| a tag it does not know | skip the chunk and go on |
| a tag it knows, at a chunk version newer than the ones it supports | refuse the file |
| stored bytes of a chunk it reads that are not exactly one valid frame ([4.3](#43-stored-bytes-and-checksum)), or that do not decompress to exactly the raw length | refuse the file: it is damaged |

A reader need not decompress a chunk it skips. If it does, and the stored bytes fail as in the last
row, it MAY refuse the file, since no writer writes such a chunk.

When a reader refuses a file it SHOULD say why, naming the chunk's tag when one chunk is at fault.

### 4.5 Size limits

Lengths come from the file, so a damaged one can be enormous: one flipped bit in a raw length can
ask for 2⁶³ bytes. A reader MUST NOT allocate memory for a recorded length before it holds the bytes
that back it:

- **Stored bytes:** read them as they arrive, stopping at the end of the file, or first check that
  the stored length fits in what is left of the file.
- **Payload:** decompress as a stream and stop as soon as the output goes past the raw length,
  instead of allocating the raw length up front. A content size recorded in the Zstandard frame is
  just as untrusted.

Memory then grows with what the file really holds once decompressed, never with what a damaged
length claims. The same rule applies to the counts inside payloads ([Malformed
payloads](#33-malformed-payloads)).

A reader MAY also set maximums of its own, such as the largest payload or the largest total it
decompresses, or the largest Zstandard window, and refuse a file that goes past them. Such a refusal
SHOULD say that the file is too large for the reader, not that it is damaged. This document sets no
maximum beyond the `u64` lengths.

## 5. Scene (`SCNE`)

The scene chunk places the meshes: a tree of groups and leaves, each node with a transform, where a
leaf shows one mesh. A mesh several leaves show is stored once, and a whole subtree can be shared
too: each reference node places one more copy of it. Every reader can draw all of it. The result of
an operation on several meshes, such as a boolean difference, is stored as a leaf that shows the
resulting mesh.

A file holds exactly one scene chunk. This section describes chunk version 1.

### 5.1 Layout

| Field | Type | Meaning |
|---|---|---|
| has metadata | `u8` | `0`: no name or comment follow. `1`: they do. |
| name | optional string | the scene's name; present only when *has metadata* is `1` |
| comment | optional string | free text about the scene; present only when *has metadata* is `1` |
| mesh count | `u32` | how many `MESH` chunks the file holds |
| mesh resources | count, then a `u32` mesh index each | the meshes the scene keeps as shared ([5.2](#52-records)) |
| records | count, then the records | the nodes and the subtrees, children first ([5.2](#52-records)) |
| roots | count, then a `u32` node index each | the scene's top-level nodes, in order |

The scene names everything by index, each kind of thing numbered from 0 in its own order:

- **meshes:** the `MESH` chunks, in file order. The mesh count MUST equal the number of `MESH`
  chunks in the file, and a reader MUST refuse the file when it does not;
- **mesh resources:** the entries of the mesh resources list, in order;
- **nodes:** the node records, in order. Subtree records do not count;
- **subtrees:** the subtree records, in order.

### 5.2 Records

Each record starts with a `u8` kind:

| Kind | Record | Fields after the kind |
|---|---|---|
| `0` | group | node fields; then a count, and a `u32` node index for each child, in order |
| `1` | leaf | node fields; then a `u32` mesh index |
| `2` | leaf with a shared mesh | node fields; then a `u32` mesh resource index |
| `4` | reference | node fields; then a `u32` subtree index |
| `5` | subtree | a `u32` node index: that node is the root of a new subtree, numbered after the ones before it |

Any other kind, `3` included, makes the payload malformed.

Records of kinds 0, 1, 2 and 4 are nodes, and start with the same node fields:

| Field | Type | Meaning |
|---|---|---|
| has metadata | `u8` | `0`: no name or comment follow. `1`: they do. |
| name | optional string | the node's name; present only when *has metadata* is `1` |
| comment | optional string | free text about the node; present only when *has metadata* is `1` |
| has transform | `u8` | `0`: the identity, and nothing follows. `1`: twelve `f64` follow. |
| linear part | 9 `f64` | the 3 × 3 matrix *M*, row by row; present only when *has transform* is `1` |
| translation | 3 `f64` | the vector *t*; present only when *has transform* is `1` |

A node's transform takes a point *p* in the node's own space to its parent's space:
*p*′ = *M* *p* + *t*. That is, x′ = m₀₀ x + m₀₁ y + m₀₂ z + tₓ, and likewise for y′ and z′ with the
second and third rows.

Both kinds of leaf show one mesh. A kind 2 leaf names it through the mesh resources list: a mesh the
scene keeps as shared on purpose, so that a program editing it changes every leaf that shows it. A
mesh that several kind 1 leaves show is also stored only once.

### 5.3 What a reader checks

Records are listed children first: every record names only nodes, mesh resources and subtrees
listed before it. So no node can contain itself, and no subtree can reach itself through references,
without any further check.

Each node has at most one place in the scene: one group's child, a root, or a subtree's root. A
reader MUST refuse the payload as malformed when:

- a mesh resource, a record or a root names a mesh, mesh resource, node or subtree that does not
  exist at that point of the payload;
- a node is given a second place: listed as a child twice, in the same group or in two, or as a
  child and a root, a root twice, or a subtree's root and anything else.

A node that has no place is not part of the scene: a writer SHOULD NOT list one, and a reader
ignores it.

### 5.4 Placing the meshes

To place the meshes, walk down from each root, in order, starting with the identity transform. Each
node's world transform is its parent's world transform composed with its own:
*W*(node) = *W*(parent) ∘ *T*(node), where (*A* ∘ *B*)(*p*) = *A*(*B*(*p*)).

- A **group** passes its world transform on to each of its children.
- A **leaf** shows its mesh with its world transform: each vertex *v* goes to *W*(leaf)(*v*).
- A **reference** shows one more copy of its subtree: the walk goes on into the subtree's root as
  if it were the reference's only child. A subtree that no reference names is not shown.

A mesh that no leaf shows, such as a mesh resource that no leaf names, is kept in the file but not
shown.

Transforms are `f64` and vertices `f32`. A reader SHOULD compute world positions in `f64`, and
round to `f32`, if it needs to, only at the end.

## 6. Mesh (`MESH`)

A `MESH` chunk holds one triangle mesh: its vertex positions, and triangles that name them. The
scene names meshes by the order of their `MESH` chunks. Sections 6.2 to 6.5 describe chunk
version 1, and sections 6.6 to 6.9 version 2.

### 6.1 What is kept

A mesh read back is the mesh that was written:

- the same vertices, in the same order, every coordinate bit for bit;
- the same triangles, in the same order, each starting at the same corner, so winding and first
  corner are both kept;
- its name and comment, when it has them.

A writer MUST store vertices and triangles in the mesh's own order, and MUST NOT reorder them to
compress better.

Facet normals that a source file declares, such as the one STL stores with every triangle, are not
kept: they are file data, not geometry. A program that needs them computes them from the triangle's
corners.

### 6.2 Layout

| Field | Type | Meaning |
|---|---|---|
| has metadata | `u8` | `0`: no name or comment follow. `1`: they do. |
| name | optional string | the mesh's name; present only when *has metadata* is `1` |
| comment | optional string | free text that came with the mesh, such as an STL header; present only when *has metadata* is `1` |
| vertex count | `u32` | how many vertices the mesh has |
| vertex buffer | byte string | the vertices, encoded ([6.3](#63-vertices)) |
| triangle count | `u32` | how many triangles the mesh has |
| index buffer | byte string | the triangles, encoded ([6.4](#64-triangles)) |
| rotations | count, then 5 bytes each | the triangles to turn back ([6.5](#65-rotations)) |

A *has metadata* flag other than `0` or `1` makes the payload malformed. A mesh with metadata whose
name and comment are both absent is a different value from a mesh with no metadata.

### 6.3 Vertices

A vertex is three `f32`, x then y then z: 12 bytes, little-endian like every value in this
document. The vertex buffer holds all of them, in order,
encoded with **version 1 of the attribute codec**: the bitstream "Mode 0: attributes" in Appendix A
of the glTF extension `KHR_meshopt_compression`, as published at
[commit `3e9dfff`](https://github.com/KhronosGroup/glTF/blob/3e9dfff91d52cd79fa0169e8453b7fdaca663fd8/extensions/2.0/Khronos/KHR_meshopt_compression/README.md#mode-0-attributes)
of the Khronos glTF repository, with:

- a byte stride of 12, and as many elements as the vertex count;
- no filter: the decoded bytes are the vertices themselves.

The codec works on bytes and keeps every one of them, so it keeps every bit of every coordinate.

- The buffer's first byte MUST be `0xA1`. A reader MUST refuse any other first byte as malformed,
  including `0xA0`: version 0 of the codec is published too, but this chunk version does not use
  it. A writer MUST write version 1, whatever its encoder's default.
- Every block of up to 256 vertices starts with a 3-byte control header, so a buffer of *L* bytes
  holds fewer than 256 × *L* / 3 vertices. A larger vertex count is malformed, and a reader MUST
  refuse it before allocating for it ([Malformed payloads](#33-malformed-payloads)).
- A buffer that ends before every vertex is decoded, or that has bytes left over before its tail,
  is malformed.

The published text leaves three details of the bitstream to its reference implementation. With a
byte stride of 12, they are:

- **The tail** is the last 24 bytes of the buffer: 9 bytes of zero padding, the 12-byte baseline
  element, then the 3 channel mode bytes. The attribute blocks end where the tail starts.
- **Control mode 3**, literal, stores one delta byte per element of its attribute block: as many
  bytes as the block has elements, not rounded up to a whole group of 16. They are deltas, turned
  back into values by the channel mode like any others.
- **Channel mode 2**, XOR, stores the XOR of each 4-byte value with the previous element's,
  rotated left by *r* bits, where *r* is the high 4 bits of the channel mode byte. A reader rotates
  the stored value right by *r* bits and XORs it with the previous element's value.

### 6.4 Triangles

A triangle is three `u32` indices into the vertices, starting at 0. The index buffer holds the
indices of all triangles, in order, encoded with **version 1 of the triangle codec**: the bitstream
"Mode 1: triangles" in Appendix A of the glTF extension `EXT_meshopt_compression`, as published at
[commit `5ccac1c`](https://github.com/KhronosGroup/glTF/blob/5ccac1cb0f85197c4f78c3ddff0b12cdccd79da3/extensions/2.0/Vendor/EXT_meshopt_compression/README.md#mode-1-triangles)
of the Khronos glTF repository (`KHR_meshopt_compression` defines the same bitstream), with:

- a byte stride of 4, and three times the triangle count as the element count.

Then:

- The buffer's first byte MUST be `0xE1`. A reader MUST refuse any other first byte as malformed.
- Every triangle takes at least one byte, besides the first byte and a 16-byte tail block, so a
  buffer of *L* bytes holds at most *L* − 17 triangles. A larger triangle count is malformed, and a
  reader MUST refuse it before allocating for it.
- A buffer that does not decode to exactly the triangle count is malformed.
- Every index MUST be less than the vertex count. A reader MUST refuse a triangle that names a
  vertex the mesh does not have.

### 6.5 Rotations

The triangle codec may store a triangle starting at another of its corners: a triangle (a, b, c)
can come back from the index buffer as (b, c, a) or (c, a, b), with the same winding. The rotation
list names those triangles and turns each one back.

| Field | Type | Meaning |
|---|---|---|
| gap | `u32` | for the first rotation, the triangle's index; for each later one, how far past the previous rotation's triangle it is |
| corner | `u8` | `1` or `2`: which corner of the decoded triangle is the first one |

A decoded triangle (s₀, s₁, s₂) with corner *c* becomes (s*c*, s*c*+1, s*c*+2), indices taken
modulo 3. So corner 1 turns (c, a, b) back into (a, b, c), and corner 2 does the same for
(b, c, a).

- A writer lists every triangle that came back rotated, and only those, in increasing order. So
  every gap after the first is at least 1.
- A reader MUST refuse as malformed a rotation that names a triangle past the last one, a corner
  other than `1` or `2`, or a gap of 0 after the first rotation.

### 6.6 Version 2

Version 2 keeps the same mesh as version 1 ([6.1](#61-what-is-kept)), in fewer bytes. Triangles
can be stored in an order the triangle codec compresses better, with the way back to their own
order. Vertices can be predicted from the triangles around them, so that only the difference is
stored. Writers SHOULD write version 2. A reader that reads `MESH` MUST read both versions.

| Field | Type | Meaning |
|---|---|---|
| has metadata, name, comment | `u8`, optional strings | the mesh's name and comment: the first three fields of version 1, read the same way ([6.2](#62-layout)) |
| vertex count | `u32` | how many vertices the mesh has |
| triangle count | `u32` | how many triangles the mesh has |
| connectivity | `u8` | how the triangles are stored: `0` A, in their own order; `1` B, reordered ([6.7](#67-version-2-triangles)) |
| vertex coding | `u8` | how the vertices are stored: `0` meshopt, `1` prediction + rANS, `2` prediction + byte planes ([6.9](#69-version-2-vertex-codings)) |
| parts | byte strings | the parts the connectivity and the coding name, in this order |

The parts are:

1. the **index buffer** ([6.7](#67-version-2-triangles));
2. with connectivity B only, the **permutation**;
3. the **corners**;
4. the vertex parts: one for codings `0` and `2`, three for coding `1` (tables, stream, raw bits)
   ([6.9](#69-version-2-vertex-codings)).

Nothing follows the last part. A reader MUST refuse as malformed a connectivity other than `0` or
`1`, and a vertex coding other than `0`, `1` or `2`.

Some parts are **bit streams**: values packed least significant bit first, each value's bits going
to the lowest bits not yet used, filling one byte before the next. A bit stream is exactly as long
as its bits need, and the unused bits of its last byte are 0. A reader MUST refuse as malformed a
bit stream of any other length, or whose unused bits are not 0.

### 6.7 Version 2 triangles

The **decoding order** is the order the triangles are stored in: their own order with
connectivity A, the codec's order with connectivity B. Vertices are numbered for decoding as the
connectivity says, and the vertex parts store them in that numbering.

- **Index buffer:** the triangles in decoding order, encoded with version 1 of the triangle codec,
  read and checked as in version 1 ([6.4](#64-triangles)). The codec may return a triangle starting
  at another of its corners.
- **Corners:** a bit stream of 2 bits per triangle, in decoding order. A value *r* turns the
  decoded triangle (s₀, s₁, s₂) into (s*r*, s*r*+1, s*r*+2), indices taken modulo 3, so 0 keeps
  it. A reader MUST refuse as malformed the value 3.

These triangles, turned by their corners, are the ones the vertex prediction uses
([6.8](#68-version-2-vertex-prediction)).

**Connectivity A.** The triangles are in their own order, and the vertices are numbered as the
mesh numbers them.

**Connectivity B.** The triangles are in the order the writer picked for the codec, usually the one
meshoptimizer's vertex cache optimizer gives, and the vertices are numbered as the writer picked,
usually by first use in that order. The **permutation** is a bit stream of *w* bits per triangle,
in decoding order, where *w* is the bit length of *m* − 1, with *m* = max(*t*, 2) for *t*
triangles: 1 bit for up to 2 triangles, 2 bits for up to 4, and so on. The value for
the decoded triangle *j* is *p*ⱼ, the triangle's index in its own order. To read the mesh:

1. Put each decoded triangle *j*, turned by its corner, at index *p*ⱼ.
2. Number the vertices by first use: walk the triangles in their own order, and each one's corners
   in order; the first vertex met becomes vertex 0, the next new one vertex 1, and so on.
3. Give each vertex that number, keeping its coordinates, and rename the triangles' corners the
   same way.

A reader MUST refuse as malformed a permutation value that is not less than *t*, a value that comes
twice, and a mesh in which the walk does not meet every vertex.

So connectivity B keeps a mesh only if its vertices were numbered by first use, every vertex used.
A writer MUST NOT use it for any other mesh. Meshes welded from an STL file are numbered that
way.

### 6.8 Version 2 vertex prediction

Codings `1` and `2` store, for each vertex, the difference between it and a **prediction** made
from vertices decoded before it. Vertices are decoded in increasing number, in the decoding
numbering ([6.7](#67-version-2-triangles)), so vertex *v* is predicted from vertices 0 to *v* − 1
and the triangles in decoding order, turned by their corners.

**The prediction of vertex *v*.** Every value below is an IEEE 754 binary64 (`f64`), every
coordinate is converted to it exactly, and every operation is rounded to nearest, ties to even, in
the order written, with no fused multiply-add. Three sums of 3 components start at 0, each with a
count: *para*, *mid* and *near*. Then, for each triangle that has *v* as a corner, once each, in
decoding order:

1. Let *k* be the first corner of the triangle that is *v*, and *a* and *b* the corners after it:
   corners *k* + 1 and *k* + 2, modulo 3. Let **A** and **B** be their coordinates.
2. If *a* < *v*, add **A** to *near*, and count 1. Then, if *b* < *v*, add **B** to *near*, and
   count 1.
3. If both *a* < *v* and *b* < *v*:
   - add 0.5 × (**A** + **B**) to *mid*, and count 1;
   - find the first triangle in decoding order, among all of them but this one, that has an edge
     between *a* and *b*. A triangle's edges are its corner pairs (1st, 2nd), (2nd, 3rd) and (3rd, 1st),
     in either direction. If there is one, let *c* be its first corner that is neither *a* nor *b*.
     If there is such a *c* and *c* < *v*, add (**A** + **B**) − **C** to *para*, and count 1.

The prediction is the first of these with a count above 0: *para*, *mid*, *near*. Each component is
the sum divided by its count. If all three counts are 0, the prediction is vertex *v* − 1, or
(0, 0, 0) for vertex 0. Each component is then rounded to `f32` (to nearest, ties to even), and a
component that is not finite becomes +0.0.

**The residual.** Let ord(*x*) map the bits *u* of an `f32` to a `u32` that orders as the values
do: the bitwise complement of *u* if its sign bit is set, otherwise *u* with its sign bit set. For
each component, the residual is zigzag((ord(*x*) − ord(*p*)) mod 2³²) for coordinate *x* and
prediction *p*, where zigzag maps the `u32` *d*, read as a two's complement `i32`, to 2*d* for
*d* ≥ 0 and −2*d* − 1 for *d* < 0. A reader undoes both steps: *x* is the `f32` whose ord is
(ord(*p*) + *d*) mod 2³². Any residual gives back some `f32`, NaN payloads and −0.0 included, so
the coordinates come back bit for bit.

### 6.9 Version 2 vertex codings

**Coding `0`, meshopt.** One part: a vertex buffer of the vertices in decoding numbering, encoded
and checked as in version 1 ([6.3](#63-vertices)).

**Coding `2`, byte planes.** One part of exactly 12 bytes per vertex, holding 12 planes of one byte
per vertex. Plane 4*c* + *i* holds byte *i* (0 is the least significant) of the residual of
component *c* (0 is x, 1 y, 2 z), vertex by vertex. A reader MUST refuse as malformed a part of
any other length. The chunk's zstd compresses the planes.

**Coding `1`, rANS.** The residuals are coded with static rANS, in three parts: tables, stream and
raw bits. The vertex count MUST NOT be more than 3 times the triangle count, so that a small
payload cannot ask for a large mesh, and a reader MUST refuse as malformed a mesh that breaks this.

Each residual *r* becomes a **symbol** from 0 to 131 and some **raw bits**. Let *L* be its bit
length (0 for 0). If *L* ≤ 1, the symbol is 4*L* and there are no raw bits. Otherwise, let
*n* = *L* − 1, *h* = min(*n*, 2) and *m* = *n* − *h*: the symbol is
4*L* + (((*r* >> *m*) mod 2*ʰ*) << (2 − *h*)), and the raw bits are the *m* lowest bits of *r*:
the symbol holds the bit length and the *h* bits below the highest set bit.

A reader takes *L* = ⌊*s* / 4⌋ from a symbol *s*. If *L* ≤ 1, the residual is *L*. Otherwise, with
*n*, *h* and *m* as above, it reads *m* raw bits as the value *q*, and the residual is
*r* = 2*ⁿ* + (((*s* mod 4) >> (2 − *h*)) << *m*) + *q*. It MUST refuse as malformed a symbol no
residual gives: one with *L* ≤ 1 and *s* mod 4 ≠ 0, or one whose lowest 2 − *h* bits are not 0.

The residuals are coded vertex by vertex, x, y then z, each in a **context**, from 0 to 101:
34*c* plus, for component *c*:

- x: the largest bit length among the three residuals of the vertex before, in decoding numbering
  (0 for vertex 0);
- y: *L*ₓ, the bit length of this vertex's x residual;
- z: ⌈(*L*ₓ + *L*ᵧ) / 2⌉, with *L*ᵧ the bit length of its y residual.

The **tables** part is a bit stream. For each context, in order: 1 bit, set if the context has a
table. A table is, for each of the 132 symbols in order: 1 bit, set if the symbol has a frequency,
then that frequency minus 1 in 12 bits. A symbol without the bit has frequency 0. The frequencies of
each table MUST add up to 4096. A table shares the 4096 slots, 0 to 4095, among its symbols in
order: a symbol of frequency *f* gets *f* slots in a row, starting at *start*, the sum of the
frequencies of the symbols before it.

The **stream** part is the rANS state and its bytes. A reader starts with *x*, the first 4 bytes
as a big-endian `u32`, and reads the next bytes in order. For each residual's symbol, with the
table of its context:

1. *slot* = *x* mod 4096; the symbol *s* is the one whose slots hold *slot*, with frequency *f*
   and first slot *start*;
2. *x* = *f* × (*x* >> 12) + *slot* − *start*;
3. while *x* < 2²³: *x* = *x* × 256 + the next byte.

A reader MUST refuse as malformed a residual whose context has no table, a stream that runs out of
bytes, and a stream that ends with bytes left or with *x* other than 2²³.

The **raw bits** part is a bit stream of every residual's raw bits, in the same order.

A writer codes the symbols with the matching rANS encoder, from the last to the first. It starts
with *x* = 2²³. For each symbol, with frequency *f* and first slot *start*, it writes out *x*'s
lowest byte and shifts *x* right by 8 bits while *x* ≥ 2¹⁹ × *f*, then sets
*x* = ⌊*x* / *f*⌋ × 4096 + (*x* mod *f*) + *start*. At the end it writes *x*'s 4 bytes, least
significant first, and reverses all the bytes it wrote, so that the stream starts with the last *x*,
big-endian. It MAY build the tables any way that fits the rules, such as from how often each
symbol comes in each context.

**Choosing.** A writer MAY use any coding the mesh meets the rules of, and SHOULD use the one that
stores it smallest. For example: connectivity B only when connectivity A's index buffer takes more
than 2 bytes per triangle and B stores the triangles smaller, then the vertex coding whose chunk,
compressed as the container compresses it, is smallest.

## 7. Chunk registry

Every tag a writer writes MUST be four ASCII letters or digits, the first of them a letter. The case
of that first letter says who the tag belongs to:

- **Uppercase (`A`–`Z`): official.** The tag is listed below, and this document describes it. A
  writer MUST NOT write an uppercase tag that is not listed.
- **Lowercase (`a`–`z`): private.** A program names chunks of its own this way, and no official
  chunk will ever use such a tag ([7.2](#72-private-chunks)).

A reader skips every tag it does not know, whatever its bytes ([Reading a
file](#44-reading-a-file)).

### 7.1 Official chunks

| Tag | Version | Per file | Holds | Section |
|---|---|---|---|---|
| `SCNE` | 1 | exactly one | the scene: its nodes, their transforms, and the meshes they use | [5](#5-scene-scne) |
| `MESH` | 2 | any number | one triangle mesh; version 1 is still read | [6](#6-mesh-mesh) |
| `THMB` | 1 | at most one | a small picture of the file, as a PNG | [8](#8-thumbnail-thmb) |
| `PROJ` | 1 | at most one | application data: project settings | [7.3](#73-application-chunks) |
| `SUPP` | 2 | at most one | application data: editable supports | [7.3](#73-application-chunks) |
| `HOLW` | 2 | at most one | application data: hollowed models | [7.3](#73-application-chunks) |
| `SPRV` | 1 | at most one | a preview of the supports, for readers that skip `SUPP` | [9](#9-support-preview-sprv) |
| `SURF` | 2 | at most one | paint on the faces of models; version 1 is still read | [10](#10-surface-paint-surf) |
| `ROLE` | 1 | at most one | what each leaf is: a model, supports or a raft | [11](#11-roles-role) |
| `META` | 1 | at most one | who made the file, its license, and lasting ids for its parts | [12](#12-metadata-meta) |
| `PROG` | 1 | at most one | program data: each program's own settings and documents | [13](#13-program-data-prog) |
| `VOLM` | 1 | at most one | volumes that act on a model without printing: support enforcers and blockers, modifiers and negative volumes | [14](#14-volumes-volm) |

*Version* is the chunk version this document describes. A reader that reads a tag MUST refuse a file
that holds a different number of chunks of that tag than *Per file* allows.

A new official chunk, or a new version of one, is added to this table by a change to this document.

### 7.2 Private chunks

A program can store data of its own in a private chunk, without an official tag. Most programs
need none: the program data chunk ([13](#13-program-data-prog)) keeps a document for each program
under an official tag, where program names never clash and readers check what the documents are
about. A private chunk follows these rules:

- A private chunk MUST NOT change what the official chunks mean. A reader that skips it MUST still
  read the rest of the file right: the same meshes, placed by the same scene.
- Two programs may choose the same private tag. A program that reads its own private chunks SHOULD
  make sure that a payload is its own, for example by starting it with the program's name, and skip
  the chunk when it is not.
- The chunk version of a private chunk belongs to the program that writes it.

A private chunk belongs to the program that wrote it, and a program that writes the file back keeps
it as [7.4](#74-several-programs-one-file) says.

### 7.3 Application chunks

Application chunks carry documents that belong to one program, such as a slicer's editable
supports. Their tags are official, so they never clash, but this document describes only their
envelope: which parts of the scene a document is about, the role each part plays, and who wrote the
document. What a document holds is up to the program that wrote it.

A reader that does not use them MAY skip them, and the file still reads right: the scene and the
meshes say everything such a reader shows. Below, each chunk says what that is. The three
application chunks so far come from Breadslicer, the slicer the format started in.

#### `PROJ`: project settings

The payload is Breadslicer's project settings document, with no envelope: a UTF-8 TOML document
that starts with its own version, holding the printer, the resin and the export format. Another
program SHOULD keep settings of its own in the program data chunk ([13](#13-program-data-prog)),
not in `PROJ`.

A reader that skips `PROJ` sees the same scene, without the settings it was prepared with.

#### `SUPP` and `HOLW`: the envelope

This section describes version 2 of both chunks. Version 1, used only while this document was a
draft, named a single leaf per entry. A reader that meets it MAY skip it, as it may skip any
application chunk.

Both chunks are a list of entries. Each entry is about one model, the leaf of the model as it
prints, and names one more part of the scene, whose role each chunk below gives:

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| model | `u32` | the node index of the model's leaf in the scene chunk ([5](#5-scene-scne)) |
| part | `u32` | in `SUPP`, the node index of the support leaf; in `HOLW`, the mesh index of the original ([5.1](#51-layout)) |
| generator | byte string | the name of what wrote the document, as UTF-8 text, such as `df` |
| document version | `u32` | the generator's own version of the document |
| document | byte string | the document |

The last five fields repeat for every entry, so each entry takes at least 20 bytes. A model can have
an entry in each chunk: a hollowed model with supports has one in `HOLW` and one in `SUPP`. A reader
that reads these chunks:

- MUST refuse a chunk as malformed if a generator name is not valid UTF-8;
- MUST refuse the file if a model or a support leaf names no node of the scene, or a node that is
  not a leaf, or if an original names no mesh;
- MUST refuse the file if two entries of one chunk name the same model;
- MUST refuse the file if two entries name the same support leaf, or if a support leaf is also the
  model of an entry in either chunk;
- SHOULD treat an entry whose generator it does not know, or whose document version is newer than
  the ones it supports, as if the entry were absent.

#### `SUPP`: supports

Each entry names the model the supports stand on and the leaf that shows them. Its document
describes the supports: tips, trunks, joints, rafts and the settings they were built with. The
support leaf is stored with an empty mesh, one with no vertices and no triangles, and the program
that wrote the document rebuilds the mesh from it, so the supports stay editable.

A reader that skips `SUPP` sees the support leaves with no mesh: it shows the models without their
supports, unless the file has a support preview ([9](#9-support-preview-sprv)).

#### `HOLW`: hollowed models

Each entry names a hollowed model and its original, the mesh the model was hollowed from. The
model's leaf shows the hollow, which is what prints. The document describes the rest of how it was
made, the hollowing settings and the drain holes, so the program that wrote it can hollow the
original again with new settings or drains.

The original is in the same space as the hollow: it is placed like the model's leaf, with the
leaf's world transform, wherever the leaf is shown ([5.4](#54-placing-the-meshes)). The original is
a mesh of the file like any other, but usually no leaf shows it: a reader that does not use `HOLW`
keeps it without drawing it, so it never appears on top of the hollow. A leaf may still show it, for example a solid copy of the same model, since a
mesh several leaves show is stored once.

A reader that skips `HOLW` sees the hollowed models, as they will print, without their originals.

### 7.4 Several programs, one file

One file can serve several programs, whichever program made it: a resin slicer, a filament slicer,
a program that repairs meshes. Each of them reads what it needs and changes only its own data, so
that saving a file in one program never breaks or loses what another program put there.

**What is shared.** The scene ([5](#5-scene-scne)), the meshes that leaves show, the metadata
([12](#12-metadata-meta)), the roles ([11](#11-roles-role)) and the thumbnail ([8](#8-thumbnail-thmb))
belong to every program. A mesh that a leaf shows is shared even when an entry of another chunk
also names it.

**What is owned.** Everything else belongs to one program:

- the application chunks `PROJ`, `SUPP` and `HOLW` ([7.3](#73-application-chunks)), and the
  support preview ([9](#9-support-preview-sprv)), belong to Breadslicer;
- each entry of the program data chunk belongs to its program ([13](#13-program-data-prog));
- each entry of the surface paint and volume chunks belongs to the program the entry names
  ([10.1](#101-layout), [14.1](#141-layout)). An entry of surface paint chunk version 1 names no
  program and belongs to none: a program that writes it back names its owner ([10.1](#101-layout));
- a mesh that no leaf shows, such as the original of a hollow or the mesh of a volume, belongs to
  the owner of the entry that names it;
- a private chunk belongs to the program that wrote it ([7.2](#72-private-chunks)).

These rules are about writing back a file that was read. A program that makes a new file, for
example from an STL file, owns nothing in it but what it writes.

A program that writes a file back:

- MUST NOT change or drop data it does not own, and MUST write that data back as it read it, with
  two exceptions. A program that removes a node drops every entry about that node, whoever owns
  it. A program that changes the index of a node or of a mesh gives the new index to every entry
  that names it, and changes nothing else in those entries.
- MAY drop a chunk whose tag it does not know, but only when it removes or renumbers nodes or
  meshes: it cannot give such a chunk the new indices, and an index that names the wrong part is
  worse than a lost chunk. Otherwise it keeps the chunk as it read it.

A program that only repairs meshes, such as one that closes holes or turns triangles that face the
wrong way, changes only the vertices and triangles of the meshes that leaves show. It MAY write a
new thumbnail. It keeps everything else as it read it: the scene, every other chunk, and the meshes
that no leaf shows. It repairs each mesh on its own, in the mesh's own space, once however many
leaves show it. It does not join, split, add or remove meshes: two meshes that cross each other
stay as they are, and the program MAY tell the person using it.

When a mesh changes, data about it may no longer fit: supports may stand where the surface no longer
is. A program whose data depends on the shape of a mesh SHOULD keep that mesh's fingerprint
([10.1](#101-layout)) in its document. When it opens the file and the fingerprint no longer
matches, the mesh changed under its data, and the program adapts its data, or tells the person
using it. The owner does this, not the program that changed the mesh.

Nothing in a file can stop a program that breaks these rules. A program that keeps them never
changes or loses another program's data.

## 8. Thumbnail (`THMB`)

A thumbnail is a small picture of what the file holds, for programs that show a file without opening
it, such as a file manager, a shop or a viewer's list of files. It is optional. This section
describes chunk version 1.

### 8.1 Layout

The payload is a whole PNG file ([PNG specification](https://www.w3.org/TR/png-3/)), with no
envelope: it starts with the PNG signature `89 50 4E 47 0D 0A 1A 0A`. The PNG header gives the
picture's width and height, so the chunk does not repeat them.

A writer:

- MUST write a PNG at most 512 pixels wide and 512 pixels high, and SHOULD write one of 256 × 256;
- SHOULD show the whole scene, as the writer would show it on opening the file, and MAY leave the
  background transparent;
- MUST give the colours in sRGB, and SHOULD NOT write PNG chunks that name another colour space;
- SHOULD write the `THMB` chunk first, right after the header ([4.1](#41-header)), so that a program
  that only wants the picture reads the first chunk and stops.

The chunk is compressed like any other, though a PNG is already compressed and shrinks little.

### 8.2 Reading it

The thumbnail is a picture of the file, not part of what it holds: the scene and the meshes say
everything, and a reader that skips `THMB` reads the same file.

- A reader MUST NOT refuse a file because of what its thumbnail holds. A reader that shows the
  thumbnail SHOULD treat one that is not a PNG it can decode, or that is larger than 512 × 512, as
  if the file had none.
- A reader SHOULD check the width and height in the PNG header before it decodes the picture: like a
  length in the container ([4.5](#45-size-limits)), they can be damaged or enormous.

The rules of the container still hold for the chunk: a reader refuses a file whose `THMB` chunk has
a CRC that does not match, for example, whether or not it shows the picture
([4.4](#44-reading-a-file)).

A program that changes the scene or the meshes and writes the file back SHOULD write a new thumbnail,
or none, so that the picture never shows something the file no longer holds.

## 9. Support preview (`SPRV`)

Supports are kept as data ([`SUPP`](#supp-supports)): their leaves are stored with an empty mesh,
and only the program that wrote the document can rebuild it. A support preview is the mesh of those
supports as they were when the file was written, so that any reader can show them, such as a viewer
or a shop. It is optional. This section describes chunk version 1.

The preview has a chunk of its own, rather than being a mesh of the scene, so that the scene and the
numbering of its meshes are the same with or without it, and a program that drops the chunk leaves
no mesh behind.

### 9.1 Layout

| Field | Type | Meaning |
|---|---|---|
| previews | count | how many previews follow |
| leaf | `u32` | the node index of the support leaf in the scene chunk ([5](#5-scene-scne)) |
| mesh | byte string | the mesh of the supports: the payload of a `MESH` chunk of version 1 ([6.2](#62-layout)) |

The last two fields repeat for every preview, so each preview takes at least 8 bytes. The mesh is in
the leaf's own space, like a mesh the leaf would show, and it is kept as exactly as any other mesh
([6.1](#61-what-is-kept)). A new version of the `MESH` layout will come with a new version of this
chunk.

A writer:

- MUST name, in each preview, the support leaf of an entry of the file's `SUPP` chunk, and MUST NOT
  write two previews of the same leaf. It MAY leave some support leaves without a preview.
- SHOULD write the mesh that the program that wrote the supports document rebuilds from it.

### 9.2 Reading it

A reader that shows the preview shows each preview's mesh where its leaf would show its own mesh:
with the leaf's world transform, every time the walk of [5.4](#54-placing-the-meshes) reaches the
leaf.

A reader that reads `SPRV`:

- MUST refuse the chunk as malformed if a mesh is not a valid `MESH` payload of version 1, checked
  as a `MESH` chunk is ([6](#6-mesh-mesh));
- MUST refuse the file if a preview names no node of the scene, a node that is not a leaf, or a leaf
  whose mesh has vertices or triangles, or if two previews name the same leaf;
- MUST refuse the file, if it also reads `SUPP`, when a preview names a leaf that is not the support
  leaf of an entry there.

The preview is for showing, not for editing. A program that rebuilds the supports from their
document MUST edit the rebuilt supports, never the preview, and SHOULD show them once they are
rebuilt. It MAY show the preview until then, for example to open a large file quickly.

A reader that skips `SPRV` reads the same file: the support leaves show no mesh, as
[`SUPP`](#supp-supports) says.

A program that changes the supports, or the models they stand on, and writes the file back SHOULD
write a new preview, or none, so that the preview never shows supports the file no longer holds.
The preview belongs to the owner of the supports ([7.4](#74-several-programs-one-file)): another
program that changes a model they stand on leaves both as they are. A program that drops the `SUPP`
chunk MUST drop the preview with it.

## 10. Surface paint (`SURF`)

Surface paint is what a person painted on the faces of a model: details to keep, or where supports
must or must not touch. Each entry is one mask over the triangles of one leaf's mesh: one value per
triangle (document version 1), or a tree per triangle that splits it into smaller pieces, each with
its own value (document version 2). It is optional, and nothing else in the file depends on it.

Paint belongs to the program that painted it. Several programs can paint the same leaf, each for
its own use, such as a resin slicer and a filament slicer that both mark where supports must not
touch, so each entry names its program, and a program uses and changes only its own entries.

This section describes chunk version 2. A reader that reads `SURF` MUST read versions 1 and 2.

### 10.1 Layout

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| program | byte string | the name of the program the paint belongs to, such as `nudl`, by the rules of a program name ([13.1](#131-layout)) |
| leaf | `u32` | the node index of the painted leaf in the scene chunk ([5](#5-scene-scne)) |
| kind | `u8` | what the paint means: `0` detail, `1` supports must touch, `2` supports must not touch, `3` supports, both ways |
| document version | `u32` | the version of the entry's document |
| document | byte string | the mask, as below |

The last five fields repeat for every entry, so each entry takes at least 18 bytes. Kinds 4 to 255
are reserved.

Chunk version 1 has the same layout without *program*: each entry starts with its leaf, and takes at
least 13 bytes. Its entries name no program. A program that writes them back writes chunk version 2,
and names in each entry the program that painted it if it knows it, and itself otherwise.

The kind says what a value means:

- In kinds 0, 1 and 2, a value is how strongly the paint holds: `0` bare, `255` fully painted, the
  values between a soft brush's.
- In kind 3, one mask says both where supports must touch and where they must not, as a support
  brush paints them together: `0` bare, `1` supports must touch, `2` supports must not touch. Other
  values are not allowed ([10.2](#102-reading-it)).

Either document version can hold any kind.

Document version 1:

| Field | Type | Meaning |
|---|---|---|
| triangle count | `u32` | how many triangles the painted mesh has |
| fingerprint | 48 bytes | the SHA-384 digest of the painted mesh, as below |
| runs | count | how many runs follow |
| length | `u32` | how many triangles the run covers |
| value | `u8` | their value, as the kind says |

The last two fields repeat for every run, so each run takes 5 bytes. The runs give the value of
every triangle in the mesh's order ([6.1](#61-what-is-kept)), the first run starting at the first
triangle, and their lengths add up to the triangle count.

The fingerprint names the mesh the paint was made on, so that paint never lands on a different
mesh. It is the SHA-384 digest of these bytes, all little-endian: the vertex count as a `u64`; for
each vertex in order, the bits of x, y and z as `u32`s; the triangle count as a `u64`; and for each
triangle in order, its three vertex indices as `u32`s, first corner first. The mesh's name and
comment are not part of it.

Document version 2:

| Field | Type | Meaning |
|---|---|---|
| triangle count | `u32` | how many triangles the painted mesh has |
| fingerprint | 48 bytes | the SHA-384 digest of the painted mesh, as in version 1 |
| painted | count | how many triangles have a tree |
| gap | `u32` | for the first painted triangle, its index; for each later one, how far past the previous painted triangle it is |
| trees | byte string | the tree of every painted triangle, in the same order, one after the other, as a bit stream ([6.6](#66-version-2)) |

The gap repeats for every painted triangle, so each takes 4 bytes. Nothing follows the trees. A
triangle that is not painted has the value `0` all over.

A **tree** says how a triangle is split into pieces, and the value of each piece. It is made of
**nodes**, read from the bit stream in groups of 4 bits. A group is a number from 0 to 15: its
first bit is the least significant. A node starts with one group *g*:

- If *g* mod 4 is 0, the node is a **leaf**, a piece of the triangle, and *g* div 4 is its value,
  0 to 2. When *g* div 4 is 3, the value goes on in the next groups: each group of 15 adds 15, and
  the first group that is not 15 ends it and adds its own number. The value is 3 plus what the
  groups add, so 3 to 17 takes one more group, 18 to 32 two, and so on. A value is at most 255.
- Otherwise the node is **split**. *g* mod 4, from 1 to 3, is how many sides of the triangle are
  split, and the node has one child more than that: 2, 3 or 4. *g* div 4 is the node's **special
  corner**, 0 to 2. The node's children follow it, each a whole node with its own children: the
  last child first, the first child last.

The root, the first node of a tree, is the whole triangle, with its corners *A*₀, *A*₁, *A*₂ as the
mesh stores them, first corner first ([6.1](#61-what-is-kept)). A split node with corners
(*C*₀, *C*₁, *C*₂) and special corner *s* names its corners from the special one:
*P*₀ = *C*ₛ, *P*₁ = *C*ₛ₊₁ and *P*₂ = *C*ₛ₊₂, indices taken modulo 3. *M*ᵢⱼ is the midpoint of
*P*ᵢ and *P*ⱼ. Its children, first to last, have these corners, in this order:

| Sides split | Children |
|---|---|
| 1 | (*P*₀, *P*₁, *M*₁₂), (*M*₁₂, *P*₂, *P*₀) |
| 2 | (*P*₀, *M*₀₁, *M*₂₀), (*M*₀₁, *P*₁, *M*₂₀), (*P*₁, *P*₂, *M*₂₀) |
| 3 | (*P*₀, *M*₀₁, *M*₂₀), (*M*₀₁, *P*₁, *M*₁₂), (*M*₁₂, *P*₂, *M*₂₀), (*M*₀₁, *M*₁₂, *M*₂₀) |

So one side split halves the side across from the special corner; two sides split halve the two
sides that meet at it; three sides split make four triangles. Every corner of every piece is a
mix of *A*₀, *A*₁ and *A*₂ whose weights are multiples of 2⁻ᵈ, *d* being the piece's depth: a
reader that keeps the weights, not the points, keeps the pieces exactly. Like the transforms
([5.4](#54-placing-the-meshes)), the points SHOULD be computed in `f64`.

The pieces depend on the tree alone: a split uses the midpoints of its own node's sides, whatever
the pieces around it do, so every tree this section allows has pieces, and they cover the triangle
exactly once, each wound like it. Where a split side borders a piece that does not split that side,
the midpoint is a corner of one piece and lies inside a side of the other, and both stay as they
are. A program that shares a midpoint between neighbouring pieces, as painters do, builds the same
pieces for the trees painters write. For a tree they never write, it may take a corner of a
neighbouring piece in place of a midpoint and build pieces that fold over each other; the pieces
above are still what the tree means.

A node's **depth** is 0 for the root and one more than its parent's for every other node. A node
deeper than 32 makes the document malformed. Real paint is far shallower: each level halves
sides, and 32 levels make pieces billions of times smaller than their triangle.

The document is malformed when:

- a gap after the first is 0, or a painted triangle's index is not less than the triangle count;
- a split node's special corner is 3, or a node is deeper than 32;
- a value is more than 255;
- the bit stream ends inside a tree, or goes on after the last tree, or the unused bits of its last
  byte are not 0.

Each node takes at least one group, so a tree stream of *L* bytes holds at most 2*L* nodes: a
reader can check what it allocates against that before reading the trees
([3.3](#33-malformed-payloads)).

*Informative.* The trees are the ones filament slicers write in 3MF files for each painted
triangle, as a string of hex digits, one digit per group, whose last digit holds the first group.
A program converts between the two without losing anything.

A writer:

- MUST name leaves only, and MUST NOT write two entries with the same program, leaf and kind;
- MUST NOT write a program name that breaks the rules of [13.1](#131-layout);
- SHOULD write the entries in increasing order of program name, bytewise, then of leaf, then of
  kind, and the chunk after the application chunks and before the `MESH` chunks;
- SHOULD write no entry for a support leaf ([`SUPP`](#supp-supports)), whose mesh is empty;
- SHOULD NOT write a kind 3 entry and a kind 1 or 2 entry of the same program for the same leaf;
- SHOULD list in a document of version 2 only triangles that have a value other than `0`
  somewhere.

### 10.2 Reading it

A reader that reads `SURF`:

- MUST refuse the chunk as malformed if a program name breaks the rules of [13.1](#131-layout).
- MUST refuse the file if an entry names no node of the scene or a node that is not a leaf, or if two
  entries have the same program, leaf and kind. In chunk version 1, which names no program, two
  entries MUST NOT have the same leaf and kind.
- MUST NOT refuse the file for what a document holds. It SHOULD treat each of these entries as
  absent: one of a reserved kind; one whose document version is newer than the ones it supports; one
  whose document is malformed; one whose triangle count or fingerprint does not match the leaf's mesh;
  one whose runs do not cover exactly that many triangles; and one of kind 3 with a value above `2`.
- SHOULD, when it uses kind 3 and finds a kind 3 entry and a kind 1 or 2 entry of one program for
  the same leaf, use the kind 3 entry.

When a leaf's mesh changes, the owner of each entry about that leaf SHOULD repaint it, or drop it
([7.4](#74-several-programs-one-file)). Another program leaves the entry as it is: since the
fingerprint no longer matches, no reader puts the paint on the new mesh.

A reader that skips `SURF` reads the same scene, without the paint.

## 11. Roles (`ROLE`)

A scene's leaves are not all models: some show supports, and some a raft that several models stand
on. A slicer treats them apart, for example when it makes models a little larger to make up for
shrinking and leaves supports as they are. The role chunk says which leaves are not models. It is
optional: a leaf it does not name is a model, so a file of models alone needs none. This section
describes chunk version 1.

A support leaf of a [`SUPP`](#supp-supports) entry is a support whether this chunk names it or not.
The role chunk is for the other leaves that are not models: supports kept as a mesh, such as ones
made by another program, and rafts.

### 11.1 Layout

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| leaf | `u32` | the node index of a leaf in the scene chunk ([5](#5-scene-scne)) |
| role | `u8` | what the leaf is: `1` supports, `2` a raft |

The last two fields repeat for every entry, so each entry takes 5 bytes. Roles 0 and 3 to 255 are
reserved.

A writer:

- MUST name leaves only, and MUST NOT write two entries with the same leaf;
- MUST NOT write a reserved role;
- MUST NOT give the role of a raft to a support leaf of a `SUPP` entry, and MUST NOT give a role to
  the model of a `SUPP` or [`HOLW`](#holw-hollowed-models) entry, which is a model;
- MAY name a support leaf of a `SUPP` entry with the role of supports, which it has anyway;
- SHOULD write the entries in increasing order of leaf, and the chunk after the surface paint chunk
  and before the `MESH` chunks.

### 11.2 Reading it

A reader that reads `ROLE`:

- MUST refuse the file if an entry names no node of the scene or a node that is not a leaf, or if two
  entries name the same leaf;
- MUST refuse the file if an entry gives the role of a raft to a support leaf of a `SUPP` entry, or
  gives the role of supports or of a raft to the model of a `SUPP` or `HOLW` entry;
- MUST NOT refuse the file for a reserved role. It SHOULD treat such an entry as absent, so the leaf
  is a model to it.

A reader that reads `SUPP` but not `ROLE` knows the support leaves of `SUPP` entries, and takes every
other leaf for a model. A reader that skips both takes every leaf for a model.

## 12. Metadata (`META`)

Metadata says who made a file and how it may be used, and gives its parts lasting ids: what a shop,
a designer or a print farm needs to travel with the model. It is optional, and nothing else in the
file depends on it. A reader may ignore all of it, and a program may strip it, for example to remove
a designer's name, without changing what the file shows. It is not the name and comment that the
scene, its nodes and its meshes carry ([5.1](#51-layout), [6.2](#62-layout)), which belong to what
they name. This section describes chunk version 1.

### 12.1 Layout

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| subject | `u32` | what the entry is about: a node index in the scene chunk ([5](#5-scene-scne)), or `FFFFFFFF` for the whole file |
| key | byte string | what the value is, as below |
| value | byte string | the value |

The last three fields repeat for every entry, so each entry takes at least 12 bytes.

A key is 1 to 64 bytes of lowercase ASCII letters, digits, `.`, `-` and `_`, the first of them a
letter. A key without a dot is registered: this document lists it, with its value, in the table
below. Keys without a dot that the table does not list are reserved. A key with a dot belongs to a
program, which starts it with its own name, such as `breadslicer.printer`; its value is whatever
that program makes of it.

| Key | Value |
|---|---|
| `title` | the title, as text |
| `description` | a description, as text |
| `designer` | who designed it, as text |
| `copyright` | a copyright notice, as text, such as `© 2026 A. Designer` |
| `license` | the license, as an [SPDX license expression](https://spdx.org/licenses/), such as `CC-BY-4.0` |
| `source` | where it comes from, as a URL |
| `created` | when it was made, as an [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) date and time, such as `2026-11-21T14:30:00Z` |
| `generator` | the program that wrote the file, as text, such as `Breadslicer 0.9` |
| `uuid` | a lasting id, as the 16 bytes of an [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562) UUID, in the order that RFC gives |

Text is UTF-8. Every registered key may be about the whole file or about a node: a kit can name a
designer for each part, and give each part its own id. A `uuid` stays with its node or file through
every copy and every program that keeps the chunk, so a print farm can follow a part. A program that
makes a new part, rather than changing one, gives it a new id.

A writer:

- MUST NOT write a reserved key, and MUST NOT write two entries with the same subject and key;
- MUST write each registered key's value as the table says: valid UTF-8 for text, and exactly 16
  bytes for `uuid`;
- MUST name nodes that exist;
- SHOULD write the entries about the file first, then those about nodes in increasing order of
  node, and the chunk right after the scene chunk, so that a program that only wants the metadata
  reads two chunks.

### 12.2 Reading it

A reader MUST NOT refuse a file for what its metadata holds. The rules of the container still hold
for the chunk ([4.4](#44-reading-a-file)), and so does its count: a file holds at most one `META`
chunk ([7.1](#71-official-chunks)). Then:

- A payload that is malformed ([3.3](#33-malformed-payloads)) is read as no metadata at all.
- Each entry that breaks a rule of 12.1 is read as absent: one whose subject is not a node and not
  `FFFFFFFF`, whose key is not a key or is reserved, or whose value is not what its registered key
  takes. Of two entries with the same subject and key, the second is read as absent.
- A reader SHOULD keep the entries of program keys it does not know when it writes the file back,
  with the rest of the chunk.

A program that changes a node keeps its metadata. A program that writes a file back without some of
its nodes drops the entries about them.

## 13. Program data (`PROG`)

Several programs can work on the same file: a resin slicer, a filament slicer, a measuring tool.
They share the scene and the meshes, and what means the same to all of them, such as the metadata.
The surface paint ([10](#10-surface-paint-surf)) and the volumes ([14](#14-volumes-volm)) name the
program each entry belongs to. What belongs to one program alone, such as its settings for the whole file or
for one object, it keeps in this chunk, as documents of its own. Each program reads its own entries
and leaves the others alone. The chunk is optional, and nothing else in the file depends on it.
This section describes chunk version 1.

### 13.1 Layout

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| program | byte string | the name of the program the entry belongs to, such as `nudl` |
| subject | `u32` | what the entry is about: a node index in the scene chunk ([5](#5-scene-scne)), or `FFFFFFFF` for the whole file |
| document version | `u32` | the program's own version of the document |
| document | byte string | the document: whatever the program makes of it |

The last four fields repeat for every entry, so each entry takes at least 17 bytes.

A program name is 1 to 64 bytes of lowercase ASCII letters, digits, `.`, `-` and `_`, the first of
them a letter, as a metadata key is ([12.1](#121-layout)). It names the program, not its version,
which goes in the document version or the document. Names are not registered: a program picks its
own name, and SHOULD pick one that another program is unlikely to use.

A subject that is a node can be any node: a leaf, or a group that stands for an object made of
several parts.

A writer:

- MUST NOT write two entries with the same program and subject;
- MUST NOT write a program name that breaks the rules above;
- SHOULD write the entries in increasing order of program name, bytewise, then of subject, and the
  chunk after the application chunks and before the surface paint chunk.

### 13.2 Reading it

A reader that reads `PROG`:

- MUST refuse the chunk as malformed if a program name breaks the rules of 13.1;
- MUST refuse the file if an entry's subject is neither a node of the scene nor `FFFFFFFF`, or if
  two entries have the same program and subject;
- MUST NOT refuse the file for what a document holds. A program SHOULD treat its own entries whose
  document version is newer than the ones it supports, or whose document it cannot read, as absent.
  It treats the entries of other programs as absent too.

A program that writes the file back MUST keep the entries of other programs as they are
([7.4](#74-several-programs-one-file)). A program that writes it back without some of its nodes
drops the entries about them, and one that changes which index a node has gives each entry the
node's new index.

A reader that skips `PROG` reads the same scene, without the programs' documents.

## 14. Volumes (`VOLM`)

A volume is a mesh that belongs to a model and acts on it without being printed: a region where
supports must go, where they must not touch, where the model prints with other settings, or that
was cut away from the model. Filament slicers keep such volumes with each object. The volume chunk
lists them. It is optional: a reader that skips it sees every model as it prints, and no volume
([14.2](#142-reading-it)). This section describes chunk version 1.

A volume's mesh is a mesh of the file that no leaf shows, so a reader that does not read this chunk
keeps it without drawing it ([5.4](#54-placing-the-meshes)). A volume belongs to one model, the leaf
it acts on, and is placed in that leaf's own space: it moves with the model, and with every copy of
it.

### 14.1 Layout

| Field | Type | Meaning |
|---|---|---|
| entries | count | how many entries follow |
| model | `u32` | the node index of the model's leaf in the scene chunk ([5](#5-scene-scne)) |
| kind | `u8` | what the entry is: `1` support enforcer, `2` support blocker, `3` modifier, `4` negative volume, `5` the model before it was cut |
| mesh | `u32` | the index of the entry's mesh ([5.1](#51-layout)) |
| name | optional string | the entry's name |
| has transform | `u8` | `0`: the identity, and nothing follows. `1`: twelve `f64` follow. |
| linear part | 9 `f64` | the 3 × 3 matrix *M*, row by row; present only when *has transform* is `1` |
| translation | 3 `f64` | the vector *t*; present only when *has transform* is `1` |
| program | byte string | the name of the program the entry belongs to, such as `nudl`, by the rules of a program name ([13.1](#131-layout)) |
| document version | `u32` | the program's own version of the document |
| document | byte string | the document |

The fields from *model* on repeat for every entry, so each entry takes at least 24 bytes. Kinds 0 and
6 to 255 are reserved.

The transform takes a point of the entry's mesh to the model leaf's own space, the space of the mesh
the leaf shows, the way a node's transform takes a point to its parent's space
([5.2](#52-records)). A program that shows a volume shows it with *W*(leaf) ∘ *T*(entry), for every
place the leaf is shown ([5.4](#54-placing-the-meshes)).

What each kind means:

- **Support enforcer (`1`).** Supports go where the model's surface inside the volume needs them,
  even where the program's settings would leave them out.
- **Support blocker (`2`).** No support touches the model's surface inside the volume. Kinds 1 and 2
  say for a region what surface paint of kinds 1 and 2 says for triangles ([10.1](#101-layout)).
- **Modifier (`3`).** Inside the volume, the model prints with other settings. The document holds
  them, in the program's own format.
- **Negative volume (`4`).** The volume was cut away from the model. The model's leaf shows the
  model already cut, which is what prints; the entry keeps the volume, so a program can move it or
  change it and cut again.
- **The model before it was cut (`5`).** The model's mesh before its negative volumes were cut
  away, in the leaf's own space, so it has no transform. A program that changes the negative
  volumes cuts them from this mesh again.

Every entry belongs to a program, even one with no document: the program that made the volume.
The document of a modifier holds its settings. For the other kinds it holds whatever the program
keeps about the entry, such as how a volume was made, and it is usually empty.

A writer:

- MUST name, as a model, a leaf that is a model: not the support leaf of a
  [`SUPP`](#supp-supports) entry, and not a leaf the role chunk names as supports or as a raft
  ([11](#11-roles-role));
- MUST NOT name, in an entry of kinds 1 to 4, a mesh that a leaf shows, directly or through a mesh
  resource: a volume never prints. The mesh of a kind 5 entry may be shown, for example by an uncut
  copy of the same model, as an original of `HOLW` may ([7.3](#holw-hollowed-models));
- MUST NOT write a program name that breaks the rules of [13.1](#131-layout);
- MUST write a kind 5 entry with no transform;
- MUST give a model that has a negative volume exactly one kind 5 entry, and MUST NOT give a kind 5
  entry to a model without one;
- MUST NOT give a negative volume to the model of a `HOLW` entry. Its leaf shows the hollow, and
  `HOLW` keeps the solid it was hollowed from: this version does not say whether a cut comes before
  or after the hollowing. A program that needs both cuts the model first, and keeps the cut solid as
  the original of the hollow, without the negative volumes;
- MUST NOT write a reserved kind;
- SHOULD write the entries in increasing order of model, then kind, and the chunk after the role
  chunk and before the `MESH` chunks.

Several entries may name the same mesh, such as one enforcer that several models share: a mesh is
stored once, however many entries name it.

### 14.2 Reading it

A reader that reads `VOLM`:

- MUST refuse the chunk as malformed if a program name breaks the rules of [13.1](#131-layout);
- MUST refuse the file if an entry's model names no node of the scene, or a node that is not a
  leaf, or if its mesh names no mesh;
- for the entries of kinds 1 to 5, MUST refuse the file if a model is the support leaf of a `SUPP`
  entry, or a leaf the role chunk names as supports or as a raft; if a leaf shows the mesh of an
  entry of kinds 1 to 4; if a kind 5 entry has a transform; if a model has a negative volume and no
  kind 5 entry, a kind 5 entry and no negative volume, or two kind 5 entries; or if the model of a
  `HOLW` entry has an entry of kind 4 or 5;
- SHOULD treat as absent an entry of a reserved kind, and a modifier whose program it does not
  know or whose document version is newer than the ones it supports: the model then prints with
  its own settings there.

A reader that skips `VOLM` sees each model as its leaf shows it: what prints, negative volumes
already cut. No leaf shows a volume, so it never shows one. It prints without the enforcers, the
blockers and the modifiers.

A program that writes a file back without a model drops the entries of that model. When a model's
mesh changes, the owner of each of its volumes SHOULD check that the volume still belongs where it
is; another program leaves it as it is ([7.4](#74-several-programs-one-file)). A program that
changes a model's negative volumes, which only their owner does, writes the cut model again.
