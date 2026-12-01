# Changelog

What changes in each release of the `bread-format` crate. The format itself is described in
[SPEC.md](SPEC.md): version 1 since the tag `spec-v1`, version 2 since `spec-v2`, version 3
since `spec-v3`. Files valid by
version 1 open in every later release. Before the freeze, a release could read files of an older release differently,
and each release said how.

## Unreleased

- **The JavaScript package 0.3.0** (`bindings/js`, on npm as `bread-format`), built from crate
  0.6.0. It opens files of the specification's version 3. The surface paint chunk is read at
  versions 1 and 2, and `readChunks` returns the program data and volume chunks among the chunks
  it knows. The JavaScript package 0.2.0 refused every file whose paint was written by 0.6.0, since
  it knew the surface paint chunk only at version 1. The crate does not change.

## 0.6.0 (2026-12-01)

Version 3 of the format adds chunks and a paint document to version 2, so that several programs,
such as a resin slicer, a filament slicer and a measuring tool, can share one file, and no program
changes another's data. Files valid by version 2 open as in 0.5.0.

- **Program data** (`PROG`, `SPEC.md` section 13): each program's own settings and documents, about
  the whole file or one node. `BreadFile::program_data` lists `ProgramEntry` values: the program's
  name, such as `nudl`, the node (`None` for the whole file), the document's version, and the
  document, carried without being read. The reader refuses an entry about a node the scene does not
  have, two entries of one program about the same subject, and a program name that breaks the
  rules. New conformance files: `valid/program-data` and three in `invalid/` named `program-*`.
- **Chunks this build does not know** are now kept: `BreadFile::other_chunks` holds them, official
  or private, as they were read, and `write_file` writes them back last, so a program that edits a
  file does not drop another program's data. A program keeps them, and may clear them only when it
  removes or renumbers nodes or meshes, since they may name them by an old index (`SPEC.md`
  section 7.4). `write_file` refuses one whose tag this build
  writes itself, or that is not a tag.
- **Surface paint that splits triangles** (`SPEC.md` section 10): document version 2 holds, for
  each painted triangle, a tree that splits it into pieces, each with its own value, the layout the
  support brushes of filament slicers use. Kind 3, `PAINT_SUPPORTS_BOTH_WAYS`, holds in one mask
  where supports must touch and where they must not. `decode_paint` and `encode_paint` read and
  write documents of versions 1 and 2 (`PaintDocument`, `PaintRuns`, `PaintTrees`, `PaintNode`),
  `PaintNode::from_3mf` and `to_3mf` convert a tree to and from the hex digits of a 3MF file,
  `PaintNode::pieces` gives the pieces' corners, and `SurfaceEntry::paint(mesh)` gives the document
  a reader keeps for a mesh, or `None` when it treats the entry as absent. `mesh_fingerprint`
  computes a mesh's SHA-384 fingerprint. New conformance files: `valid/surface-tree` and
  `valid/surface-tree-ignored`; the JSON of every valid file now says, for each surface paint
  entry, what a reader finds in it (`paint`).
- **A new dependency**, `sha2`, for the fingerprint, behind the feature `fingerprint`, on by
  default. Without it, `mesh_fingerprint` and `SurfaceEntry::paint` are left out; reading and
  writing documents still work.
- `SPEC.md`, section 7.4, several programs, one file: what is shared and what belongs to one
  program. The scene, the meshes that leaves show, the metadata, the roles and the thumbnail are
  shared. The application chunks and the support preview belong to Breadslicer, each program data
  entry to its program, each surface paint and volume entry to the program it names, a mesh no
  leaf shows to the owner of the entry that names it, and a private chunk to its writer. A program
  that writes a file back MUST NOT change or drop data it does not own, except the entries about a
  node it removes, and indices it updates; it may drop a chunk it does not know only when it
  removes or renumbers nodes or meshes. A program that only repairs meshes changes only the meshes
  that leaves show, and may redraw the thumbnail. Data that depends on a mesh's shape should keep
  the mesh's fingerprint, so that its owner can tell when the mesh changed. Before, a program could
  drop the chunks it did not know, and only should keep other programs' entries in `PROG`; sections
  7.2, 9.2, 10.2, 13.2 and 14.2 now point to 7.4.
- **A check that a program changed only its own data** (`SPEC.md` section 7.4, the module
  `ownership`): `check_edit(original, edited, editor)` compares the file as it was read with the
  file about to be written, and returns every `Violation`: data another program owns that was
  changed, dropped or added, or for `Editor::MeshRepair` anything but the vertices and triangles
  of the meshes leaves show, and the thumbnail. `check_edit_remapped` takes a `Remap`, where each
  node and mesh went, for an edit that removes or reorders them: entries about a removed node may
  go, and an entry must name its part's new index. `BREADSLICER` names the program that owns the
  application chunks and the support preview. Paint read from surface chunk version 1 belongs to
  no program. The `bread` command line gets `bread check-edit <original> <edited> --as <program>`
  or `--mesh-repair`. New conformance files: `conformance/edits/`, 13 edits of one file, each with
  who made it, whether section 7.4 allows it, and the rule it breaks.
- **Paint and volumes name their programs** (`SPEC.md` sections 10 and 14): no program changes
  another program's paint or volumes. The surface paint chunk is now version 2: each entry starts
  with the name of its program, by the rules of a program name in `PROG`, and two programs may
  paint the same leaf with the same kind. `SurfaceEntry::program` is that name, or `None` for an
  entry read from chunk version 1, which is still read (`decode_surface_v1`); `write_file`
  refuses an entry without one. In the volume chunk, `VolumeEntry::generator` becomes
  `VolumeEntry::program`, never empty. The reader refuses a program name that breaks the rules,
  and two paint entries of one program with the same leaf and kind. `is_program_name` checks a
  name. New conformance files: `valid/surface-programs`, and `invalid/surface-bad-name`,
  `invalid/surface-same-entry` and `invalid/volume-bad-name`; `valid/surface-paint` keeps its
  chunk at version 1.
- **Volumes** (`VOLM`, `SPEC.md` section 14): meshes that belong to a model and act on it without
  printing. `BreadFile::volumes` lists `VolumeEntry` values: the model's leaf, a kind
  (`VOLUME_SUPPORT_ENFORCER`, `VOLUME_SUPPORT_BLOCKER`, `VOLUME_MODIFIER`, `VOLUME_NEGATIVE`, and
  `VOLUME_UNCUT`, the model before its negative volumes were cut), a mesh no leaf shows, a name,
  a transform into the model leaf's own space, and the document of the program it belongs to, such as a modifier's
  settings. The model's leaf shows a cut model already cut, so a reader that skips the chunk
  prints the right shape. The reader refuses a volume that belongs to no leaf, to a support leaf
  or to a raft, a volume a leaf shows, a moved uncut model, negative volumes without exactly one
  uncut model (or the other way round), and negative volumes on a hollowed model; it carries a
  reserved kind as it is. New conformance files: `valid/volumes` and seven in `invalid/` named
  `volume-*`.
- `SPEC.md`, `HOLW`: the original is placed like the model's leaf. A clarification: nothing
  changes in the layout.
- `SPEC.md`, `PROJ` and private chunks: a program keeps settings of its own in the program data
  chunk rather than in a private chunk. A recommendation: nothing changes in the layout.
- `BreadFile` has three new fields, `program_data`, `volumes` and `other_chunks`: code that builds
  one field by field adds them as `Vec::new()`, or ends with `..BreadFile::default()`.
  `SurfaceEntry` has a new field, `program`, which `write_file` needs.

## 0.5.0 (2026-11-21)

Version 2 of the format adds chunks to version 1. Files valid by version 1 open and are written as
in 0.4.0.

- **Roles** (`ROLE`, `SPEC.md` section 11): which leaves are not models, but supports or a raft.
  `BreadFile::roles` lists them as `RoleEntry` values, a leaf and a role (`ROLE_SUPPORTS`,
  `ROLE_RAFT`); a leaf not listed is a model. A support leaf of a supports entry is supports
  anyway. The reader refuses a role that names no leaf, names a leaf twice, gives a raft's role to
  a support leaf, or gives a role to the model of a supports or hollows entry; it carries a
  reserved role as it is, which means a model. New conformance files: `valid/roles` and four in
  `invalid/` named `role-*`.
- **Metadata** (`META`, `SPEC.md` section 12): who made a file, how it may be used, and lasting
  ids for its parts. `BreadFile::metadata` lists `MetadataEntry` values: a subject (a node, or
  `None` for the whole file), a key and a value. The registered keys are `title`, `description`,
  `designer`, `copyright`, `license`, `source`, `created` and `generator`, as text, and `uuid`, as
  16 bytes (`MetadataEntry::text`, `MetadataEntry::uuid`, `as_text`, `as_uuid`); a program's own
  keys have a dot. Metadata never makes a file unreadable: the reader leaves out entries that
  break a rule, and a malformed payload is no metadata. The writer refuses what a writer must not
  write, and puts the chunk right after the scene chunk. New conformance files: `valid/metadata`,
  `valid/metadata-ignored`, `valid/metadata-malformed` and `invalid/two-metadata-chunks`.
- `BreadFile` has two new fields, `roles` and `metadata`: code that builds one field by field adds
  them as `Vec::new()`, or ends with `..BreadFile::default()`.

## 0.4.0 (2026-11-18)

The first release on crates.io. Files open and are written exactly as in 0.3.0, except for the
refusal below.

- **On crates.io**, as `bread-format`, with this README and the API docs on docs.rs. A git
  dependency by tag still works.
- **STL in:** `read_stl` reads binary and ASCII STL files into a mesh. Corners that are equal bit
  for bit become one vertex, numbered by first use, so every corner of every triangle comes back
  exactly, in the STL's order. Facet normals and attribute bytes are not kept. An ASCII STL's solid
  name becomes the mesh's name, and a binary header that holds text its comment.
- **Stored bytes must be exactly one Zstandard frame** (`SPEC.md`, section 4.3). The reader used to
  accept several frames in a row, or a frame followed by a skippable one, as long as they
  decompressed to the raw length; such a chunk is now refused as a bad payload, as the spec always
  said. No file written by this crate has one. New conformance file: `invalid/two-frames`.

## 0.3.0 (2026-11-11)

For use as a git dependency by tag, like 0.2.0. Files open and are written exactly as in 0.2.0,
except that a file of container version 0 is now refused.

- **Container version 0 is refused** (`SPEC.md`, section 3.4), as a chunk at version 0 already was:
  versions start at 1. No file written by this crate has it.
- **Faster writing and reading, same bytes.** Meshes are encoded and decoded side by side on the
  machine's threads, and so are the independent steps inside one `MESH` v2 mesh: finding
  connectivity B's order, trying the three vertex codings, and decoding the triangles beside the
  vertex parts. `write_file` writes exactly the bytes it wrote before. A file refused by
  `read_file` is refused for the same reason as before: the first fault in file order. On 15 real
  Breadslicer projects, writing takes 18–58 % less time and reading up to 50 % less. A single
  scattered mesh of 1.9 M triangles writes in 1.12 s instead of 1.45 s. On WebAssembly everything
  stays on one thread, as before.

## 0.2.0 (2026-11-11)

For use as a git dependency by tag, like 0.1.0. **Reading files of 0.1.0:** they open as before,
their meshes are `MESH` version 1 and are still read. **Writing:** meshes are written as version 2,
which 0.1.0 refuses, so a file written by 0.2.0 does not open in 0.1.0.

- **Thumbnail** (`SPEC.md`, section 8): `BreadFile::thumbnail` carries the `THMB` chunk, a PNG,
  without decoding it. `write_file` writes it as the first chunk. A file with two thumbnail chunks
  is refused. `BreadFile` has a new field, so code that builds one with every field named needs
  `thumbnail: None`.
- **Support preview** (`SPEC.md`, section 9): `BreadFile::support_previews` carries the `SPRV`
  chunk, the mesh of each support leaf's supports for readers that do not rebuild them, as
  `SupportPreview { leaf, mesh }`. `write_file` writes it after the mesh chunks. Each preview must
  name the support leaf of a supports entry, a leaf with an empty mesh, and no leaf twice; this is
  checked when reading and when writing. A file whose supports chunk is a draft (version 1) opens
  without its previews. `BreadFile` has a new field, so code that builds one with every field named
  needs `support_previews: Vec::new()`.
- **Mesh chunk version 2** (`SPEC.md`, sections 6.6 to 6.9): `decode_mesh_v2` and
  `encode_mesh_v2_with` (with `MeshCoding`, `Connectivity` and `VertexCoding`), and `read_file`
  reads `MESH` chunks of versions 1 and 2. `MESH_VERSION` is now 2, the newest version read.
  `EncodeMeshError` has a new variant, `Unsupported`, for a mesh a chosen coding cannot store.
- **`write_file` writes `MESH` version 2**, through `encode_mesh_v2`, which picks the codings that
  store each mesh smallest. Meshes come back bit for bit, in the same order, but a file read and
  written back no longer has the same bytes when its meshes were version 1. On Breadslicer's own
  files, about 12–15% smaller; saving a mesh of 2 million triangles takes about half a second.
- **Surface paint** (`SPEC.md`, section 10): `BreadFile::surface` carries the `SURF` chunk, paint on
  the faces of leaves, as `SurfaceEntry { leaf, kind, version, document }`. Only the envelope is
  checked (each entry names a leaf, no two share a leaf and a kind); documents are carried without
  being read. `write_file` writes it after the hollows and before the mesh chunks. `BreadFile` has a
  new field, so code that builds one with every field named needs `surface: Vec::new()`.
- **`supported_version(tag)`**: the newest version of a chunk this build reads, or `None` for a tag
  it does not know and skips. `read_file` uses it, so other readers built on `BreadReader`, such as
  the JavaScript binding, check chunk versions the same way.

## 0.1.0 (2026-10-30)

The first release, for use as a git dependency by tag. It is not on crates.io yet.

- **Container** (`SPEC.md`, section 4): reads and writes the header and the chunks, each with its
  tag, version, zstd-compressed payload and CRC-32. A damaged file is refused, and a damaged count
  cannot make a reader reserve more memory than the file could fill.
- **Meshes** (section 6): `Mesh`, `encode_mesh` and `decode_mesh`. Vertices come back bit for bit,
  and triangles in their order, each with its first corner.
- **Scene** (section 5): `Scene`, `Node`, `NodeKind` and `Transform`, with groups, leaves, shared
  meshes and references to subtrees. Everything is kept by index, in the order of the file.
- **Application chunks** (section 7.3): the project settings (`PROJ`, carried as it is), and the
  supports (`SUPP`) and hollows (`HOLW`) at version 2. Each supports entry names its model and the
  leaf that shows the supports; each hollows entry names its model and the original mesh. The
  rules of section 7.3 are checked when reading and when writing.
- **Whole files:** `BreadFile`, `read_file` and `write_file`. Reading skips chunks it does not
  know, and the supports and hollows chunks of version 1, which only drafts of the format wrote.
