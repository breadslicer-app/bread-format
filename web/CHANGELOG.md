# Changelog of the corpus

Newest first.

## 2026-12-01, the JavaScript package 0.3.0

- `[project] js_package_version` is 0.3.0, on npm since 2026-12-01 (#200). It opens files of the
  specification's version 3: 0.2.0 refused those with surface paint.

## 2026-12-01, saving a file another program made

- `notes/implementers.md`: a program that saves a file another program made changes only its own
  data (`SPEC.md` section 7.4), with `other_chunks`, `check_edit` and `bread check-edit`, and the
  cases in `conformance/edits/` (#198). A program keeps data of its own in the program data chunk,
  `PROG`; a private chunk is still allowed.

## 2026-12-01, published: crate 0.6.0, JavaScript package 0.2.0 and the Python package 0.2.0

- `[project] crate_version` is 0.6.0, the specification's version 3, on crates.io since
  2026-12-01; 0.5.0 went there on 2026-11-24.
- `[project] js_package_version` is 0.2.0, on npm since 2026-11-24. Release 0.6.0 left it as it was.
- `[project] python_package` is the Python reader on PyPI, `bread-format`, and the new
  `python_package_version` is 0.2.0, published on 2026-12-01; 0.1.0 went there on 2026-11-24
  (#162).
- `README.md` and `notes/implementers.md`: the Cargo.toml snippet asks for `"0.6"`.

## 2026-12-01, release 0.6.0 and the specification's version 3

- `[project]`: the reference implementation is 0.6.0 (tag `v0.6.0`), with 0.5.0 among the earlier
  versions. The crate on crates.io stays at its published version until 0.6.0 is published there.
  The specification is version 3, frozen at the tag `spec-v3`.
- `rules.md`, rule 5: the page quotes the specification as of `spec-v3`.
- `rules.md`, rule 3: nudl, the author's filament slicer, is named with Breadslicer and Caliper.
  Rule 6 holds for it: the page says it reads or writes `.bread` once a release of it does.
- `notes/faq.md` and `notes/implementers.md`: the specification is version 3.
## 2026-12-01, paint and volumes name their programs

- `chunk_versions` has `SURF` at version 2: each surface paint entry names the program it belongs to,
  so that no program changes another's paint (#193). Version 1 is still read.
- `conformance_valid` is 27 and `conformance_invalid` 37: `valid/surface-programs`, two programs'
  paint on the same leaf, and the invalid `surface-bad-name`, `surface-same-entry` and
  `volume-bad-name`. `valid/surface-paint` keeps its chunk at version 1.

## 2026-11-29, paint that splits triangles

- `conformance_valid` is 26: `valid/surface-tree` holds surface paint of document version 2, whose
  trees split triangles into pieces, and the new kind 3, supports both ways; `valid/surface-tree-ignored`
  holds nine paint entries a reader treats as absent (#182).
- The JSON of every valid file now says, for each surface paint entry, what a reader finds in it
  (`paint`): `null` when it treats the entry as absent, or the painted triangles and their pieces.

## 2026-11-29, the volume chunk

- `chunk_versions` gains `VOLM`, version 1: meshes that act on a model without printing, such as
  support enforcers and blockers, modifiers and negative volumes (#183).
- `conformance_valid` is 24 and `conformance_invalid` 34: `valid/volumes` and seven invalid
  `volume-*` files.

## 2026-11-29, the program data chunk

- `chunk_versions` gains `PROG`, version 1: each program's own settings and documents, about the
  whole file or one node, so that several programs (Breadslicer, Caliper, nudl) share a file and
  each reads its own entries (#184).
- `conformance_valid` is 23 and `conformance_invalid` 27: `valid/program-data`, and
  `invalid/program-no-such-node`, `program-same-subject` and `program-bad-name`.

## 2026-11-23, the Python reader from Python 3.10

- `second_reader_dependencies` stays 0, now counted on Python 3.14 or later: the reader runs on
  Python 3.10 and later, and before 3.14 it also needs the `zstandard` package, which pip installs
  with it. `notes/second-reader.md` says so. It is still not on PyPI (#162).

## 2026-11-21, the crate's version on crates.io

- New fact, `[project] crate_version`: 0.4.0, the newest release of the crate on crates.io, for
  the Cargo.toml snippet and the packages row. `version` stays the newest tag, 0.5.0.

## 2026-11-21, release 0.5.0 and the specification's version 2

- `[project]`: the reference implementation is 0.5.0 (tag `v0.5.0`), with 0.4.0 among the earlier
  versions. The crate on crates.io and the package on npm stay 0.4.0 and 0.1.0 until they are
  published again. `chunk_versions` gains `ROLE` and `META`, version 1 each, and the
  specification is version 2, frozen at the tag `spec-v2`.
- `rules.md`, rule 5: the page quotes the specification as of `spec-v2`.
- `notes/faq.md` and `notes/implementers.md`: the specification is version 2.

## 2026-11-21, conformance files for roles and metadata

- `conformance_valid` is 22 and `conformance_invalid` 24: version 2 of the spec adds the role
  chunk, with `valid/roles` and four invalid `role-*` files, and the metadata chunk, with
  `valid/metadata`, `valid/metadata-ignored`, `valid/metadata-malformed` and
  `invalid/two-metadata-chunks`.

## 2026-11-18, on crates.io and npm

- The reference implementation is 0.4.0, the first release on crates.io. The JavaScript package is
  on npm as `bread-format` 0.1.0. `[project]` in `facts.toml` has both versions and links; the
  Python reader is still not on PyPI.
- `notes/implementers.md`: the crate comes from crates.io and the package from npm.
- `rules.md`, rule 6: the page may name and link the two releases. The measurements made with
  0.3.0 stay as they were measured.

## 2026-11-13, the top of the page is approved

- `notes/launch.md` is `stable`: Damian approved the top of the page as drafted, with one change:
  "14 times smaller on 2,288 public miniatures" links to the corpus section. The two counts are
  named by their facts now, `mz4250_models` and `v2_corpus_meshes`. Funding and counting visits
  stay out (issues #126 and #127).

## 2026-11-13, the viewer compares side by side

- `notes/viewer.md`: after converting a binary STL, the viewer shows the STL and the `.bread` file
  side by side, with a loupe and the bits of the triangle under the pointer. The page serves it as
  before, from `viewer/` built on main.
- New fact, `viewer_compare_max_triangles`: 8,000,000, the most it compares.

## 2026-11-13, notes for the launch

- New notes: `faq.md` (zip, 3MF, how to check lossless, what is left out, the license, stability),
  `implementers.md` (how to read and write, what exists, how to help) and `launch.md` (the top of
  the page, who it is for, the license box, the measurements page; a draft).
- `[machine]`: the PC the corpus and the native times were measured on. `measurements.md` names it.

## 2026-11-13, against zip, Zstandard, OBJ and 3MF

- New note, `notes/formats.md`: 229 MZ4250 models, every tenth, stored nine lossless ways. `.bread`
  is the smallest for every one of them and the fastest to read; the nearest, OBJ with Zstandard
  at level 19, is 2.3 times larger.
- New data, `data/mz4250-formats.json` (with its header: credit, machine, command, what each format
  is) and `data/mz4250-formats.csv`, one line per model and format.
- 40 new facts, `formats_*`, all with `derive`: 74 facts are checked now.
- `check_facts.py`: an expression inside another one, like `min` inside a `sum`, now sees the
  helpers too.

## 2026-11-13, the numbers are checked against their data

- 34 facts have `derive`: how each is computed from `data/figure-sizes.json`,
  `data/mz4250-corpus.json`, the conformance files or `python/pyproject.toml`.
  `check_facts.py` computes them in CI and fails if a value written is not its data rounded; all 34
  are right. It also lists the 39 facts measured once, with their sources.
- New field, `derive`, on facts. The page can ignore it, or show which numbers anyone can check.

## 2026-11-13, the repository is public

- `project.repository` is https://github.com/breadslicer-app/bread-format, public since
  `project.repository_public_on`, 2026-11-13. The page can link to it.
- `rules.md`, rule 4: links to the repository are allowed now, to `main` or a tag. The viewer is
  still served as a copy of `viewer/dist`.

## 2026-11-12, the viewer is online

- `[tools.viewer]`: `released = true`, `released_on = 2026-11-12`: the page serves it at `/viewer/`.
- `viewer_reader_kb` is 77 (was 73) and `web_reader_kb` 77 (was 71): the reading module grew with
  the scene and the support previews. `viewer_writer_kb` stays 171. Sources give the bytes of main
  `6e3cd2f`. Sizes are decimal: 76,846 bytes is 77 KB (75.0 KiB).
- The viewer links back to the page from its title.

## 2026-11-12, the viewer and converter

- **The viewer**: a page that opens `.bread` and turns STL into `.bread`, in the browser. It is
  described in `notes/viewer.md`, with `[tools.viewer]` (`released = false` until the page serves
  it at `/viewer/`) and the facts `viewer_*`.
- `rules.md`, rule 4: the page serves the viewer as a copy of `viewer/dist`, not as a link.

## 2026-11-12, Caliper 0.9.6

- `[implementations.caliper]`: `released = true`, `version = "0.9.6"`, `released_on = 2026-11-11`.
  Caliper 0.9.6 is the first release that opens and saves `.bread`.

## 2026-11-12, a third implementation

- **Caliper** opens and saves `.bread`: a C++ implementation written from the specification alone.
  It is in `notes/caliper.md`, in `[implementations.caliper]` and in the facts `caliper_*`. It is
  not in a release of Caliper yet (`released = false`).
- `rules.md`, rule 3: the author's own programs, Breadslicer and Caliper, are named.

## 2026-11-11, version 1 is frozen

- `spec_status` is `"frozen"`: the tag `spec-v1` exists.
- `rules.md`, rule 5: the page may now quote `SPEC.md` as of `spec-v1`, show its layouts and offer
  the conformance files, hosted on the page. Nothing newer than the tag.
- `notes/status.md`: the read-through is done.
- `[project] version` is `0.3.0`, the release of the reference implementation, with `0.2.0`
  moved to `earlier_versions`. It had stayed at `0.2.0`.

## 2026-11-11, one Zstandard frame

- `conformance_invalid` is 19: a reader now also refuses a chunk stored as two Zstandard frames in
  a row (`invalid/two-frames`).

## 2026-11-11, a public corpus

- **MZ4250's miniatures:** 2,288 models under CC BY 4.0, all measured with the reference
  implementation 0.3.0. They are in `data/mz4250-corpus.json`, with one row per model, in
  `notes/mz4250-corpus.md`, and in the facts `mz4250_*`, with the credit in `[credit.mz4250]`.
- `rules.md`: these models are named, always with that credit. It is the one exception to "no
  model names".

## 2026-11-11, a key for the 1.97 M mesh

- New fact `js_mesh_triangles` (1,967,357): the mesh the JavaScript times and the second reader's
  time use. Until now it only lived in the `what` of `open_js_v2_ms` and `second_reader_open_v2_s`.

## 2026-11-11, later

- `conformance_invalid` is 18: a reader now also refuses container version 0.
- **The second reader is done:** `notes/second-reader.md`, and the facts `second_reader_spec_gaps`,
  `second_reader_open_v2_s` and `second_reader_dependencies`. `notes/status.md` ticks it off.
- `notes/status.md`: the freeze does not wait for Breadslicer.

## 2026-11-11

The first corpus, for the page at bread.synrgs.tech.

- `facts.toml`: every number on the page, with its source and date.
- **The figure's sizes, measured again** (`data/figure-sizes.json`, `notes/measurements.md`). The
  page's earlier numbers came from older measurements, done in different ways. These are the ones
  to use:

  | Key | Was on the page | Now |
  |---|---|---|
  | `figure_obj_mb` | 73.1 MB | 69.7 MB |
  | `figure_stl_zip_mb` | 41.2 MB | 39.3 MB |
  | `figure_stl_7z_mb` | 33.2 MB | 32.2 MB |
  | `figure_obj_zstd19_mb` | 15.8 MB | 12.4 MB |
  | `figure_bread_v1_mb` | 8.5 MB | 7.8 MB |
  | `figure_bread_v2_mb` | 7.6 MB | 6.6 MB |
  | `figure_stl_over_bread` | "a twelfth" | 14.4 × |

  The binary STL stays at 94.9 MB.
- **Real projects:** `real_projects_change_min` and `_max` are −8.8 and −36 %, not "10–35 %".
- **Times:** `open_native_v1_ms` is 39 ms, measured again, not "~50 ms". `save_v2_s` is 0.43 s.
  The JavaScript times stay as they are (`open_js_v2_ms`, `open_js_v2_first_ms`).
- **Gone:** "−1 to −8 % on CAD parts" has no measurement behind it in the corpus, so it is not a
  fact. `notes/measurements.md` says CAD parts gain the least, without a number.
- `notes/`: what it is, the container, the scene, the mesh, prediction, entropy coding, safety,
  slicer data, conformance, measurements and status.
- `rules.md`: what is not published until the tag `spec-v1`.
