---
title: For implementers
status: stable
updated: 2026-12-01
---

Everything needed to read and write `.bread` is in the repository,
https://github.com/breadslicer-app/bread-format, under Apache-2.0:

- **the specification**, `SPEC.md`, version 3, frozen;
- **the conformance files**, `conformance/`: valid files with what a reader must make of each, and
  invalid ones with the reason a reader must give for refusing them ([conformance.md](conformance.md));
- **the reference implementation**, in Rust, also built to WebAssembly for JavaScript.

**Reading, in Rust**, with the crate `bread-format` from crates.io:

```toml
[dependencies]
bread-format = "0.6"
```

```rust
let file = bread_format::read_file(std::fs::File::open("model.bread")?)?;
for mesh in &file.scene.meshes {
    // vertices: [f32; 3] each; triangles: three vertex indices each.
    println!("{} vertices, {} triangles", mesh.vertices.len(), mesh.triangles.len());
}
```

`bread_format::read_stl` reads an STL into a mesh, and `write_file` writes a file.

**Reading, in JavaScript**, in the browser or Node, through the WebAssembly module (built from
`bindings/js`, on npm as `bread-format`: `npm install bread-format`):

```js
import { load, placeMeshes } from 'bread-format';

const bread = await load(fetch(new URL('bread.wasm', import.meta.url)));
const chunks = bread.readChunks(bytes);
const meshes = chunks.filter((c) => c.tag === 'MESH').map((c) => bread.decodeMesh(c));
for (const { mesh, matrix } of placeMeshes(bread.decodeScene(chunks))) {
	// meshes[mesh].vertices: Float32Array; .triangles: Uint32Array; matrix: 4 × 4, column-major.
}
```

The module that also writes, `bread-write.wasm`, turns STL files into a `.bread` file with
`fromStl`.

**Saving a file another program made.** One file can hold the data of several programs, such as a
resin slicer's supports and a filament slicer's paint and settings. A program that opens a file and
saves it again changes only what is shared and what it owns, and writes everything else back as it
read it (`SPEC.md`, section 7.4). In Rust, `read_file` keeps the chunks the crate does not know in
`other_chunks`, and `write_file` writes them back. Before saving, `check_edit` lists every change
the program may not make:

```rust
use bread_format::{check_edit, Editor};

let original = bread_format::read_file(std::fs::File::open("model.bread")?)?;
let mut edited = original.clone();
// ... change what is shared, and what belongs to your program ...
if let Err(violations) = check_edit(&original, &edited, Editor::Program("myslicer")) {
    for violation in &violations {
        eprintln!("{violation}");
    }
}
```

A program that removes or reorders nodes or meshes says where each one went, with
`check_edit_remapped`. A program that only repairs meshes passes `Editor::MeshRepair`. From the
command line, or from a program in another language, `bread check-edit model.bread edited.bread
--as myslicer` (or `--mesh-repair`) does the same check: it exits with 1 and prints one violation
per line. The edits in `conformance/edits/` show which changes the rules allow.

**What exists:**

| | Reads | Writes |
|---|---|---|
| Rust, the reference implementation | yes | yes |
| JavaScript, on WebAssembly | yes | yes |
| Python, written from the specification alone | yes | not yet |
| Caliper | yes | yes |
| A command-line converter | not yet | not yet |
| Reading OBJ into `.bread` | | not yet |

**How to help.** The issues marked *good first issue* and *help wanted* are open to anyone:
reading OBJ in the crate, a command-line converter, and writing from Python. A reader in another
language, written from `SPEC.md` and checked against `conformance/`, is welcome too; differences it
finds between the specification and the reference implementation are bugs in one of them, and
worth an issue.

**Data of your own.** A program keeps its own settings and documents in the program data chunk,
`PROG`, under its name, about the whole file or about one object (`SPEC.md`, section 13). Other
programs keep those entries as they are and never read them. A private chunk, with a lowercase tag,
is still allowed (`SPEC.md`, section 7.2), but most programs need none.
