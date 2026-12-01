# What is never published

These rules come before everything else in `web/`. Each one says why.

1. **No model names or file names.** The models measured are third parties', or clients', and one
   is a 3D scan of a real person. Name them generically: "a figure of 1.9 M triangles", "a
   sculpture", "a CAD part", "the supports of a large model".

   **The one exception is MZ4250's corpus** (`notes/mz4250-corpus.md`, `data/mz4250-corpus.json`).
   Those models are shared under CC BY 4.0, so they are named, by their file names, and always with
   their credit: "Models by MZ4250", a link to https://www.printables.com/@MZ4250 and to
   https://mz4250.com/, and a link to the licence, https://creativecommons.org/licenses/by/4.0/.
   One credit for the whole corpus is enough; no link per model. The models themselves, their
   files, renders or pictures, are not shown.
2. **No paths and no private research.** Nothing from disk paths, private folders, prototypes or
   test benches beyond what `web/` says.
3. **No competing products.** Slicers and other products are not named. Other file formats are:
   STL, OBJ, 3MF, glTF. Libraries the format stands on are named with credit: Zstandard,
   meshoptimizer (by Arseny Kapoulkine). The author's own programs are named: Breadslicer,
   Caliper, a mesh repair program (`notes/caliper.md`), and nudl, a filament slicer. Rule 6 holds for them too: the page does
   not say a program supports `.bread` in a release until that release has happened.
4. **The repository is public** since 2026-11-13 (`project.repository` in `facts.toml`): the page
   links to it, to `SPEC.md`, the conformance files and the code. Links go to `main` or to a tag,
   never to a branch of work in progress. The viewer is still not a link but a copy: the page
   serves `viewer/dist`, built from `viewer/` on main, at `/viewer/` (`notes/viewer.md`), with the
   `NOTICE` and `LICENSE` that come in that folder.
5. **The specification as frozen, and nothing newer.** Version 3 is frozen (tag `spec-v3`), so the
   page may quote `SPEC.md` and show its layouts, such as tables of field offsets, and may offer the
   conformance files as downloads, hosted on the page or linked from the tag `spec-v3`.
   Only the text as of the tag `spec-v3`: a change made after it is shown once a new version of
   the specification is tagged. Wherever the page quotes it, it says which version it is.
6. **No release that has not happened.** The crate is on crates.io and the JavaScript package on
   npm (`[project]` in `facts.toml` has their versions and links); the Python reader is not on
   PyPI. The page names a release, or links to it, only once `facts.toml` lists it.
7. **No number without its source.** Every number on the page comes from `facts.toml`, by its key,
   never typed into the page. A fact that a file in the repository can give has `derive`, and CI
   checks it (`check_facts.py`). A fact measured once says where in its `source`.
