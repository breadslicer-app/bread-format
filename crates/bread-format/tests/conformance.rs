/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

//! The conformance files in `conformance/` at the root of the repository
//! (see the README there): in `valid/`, small `.bread` files every reader must
//! open, each with a JSON file beside it that describes what it holds; in
//! `invalid/`, files every reader must refuse, each with a JSON file that
//! gives the reason.
//!
//! The cases below make the files. `the_files_match_their_cases` checks that
//! writing each valid case still gives the stored bytes, so a change to them
//! is seen, and that reading the stored file gives its JSON;
//! `the_invalid_files_match_their_cases` checks the same of the invalid cases,
//! and that the crate refuses each file for its reason. After a change on
//! purpose, the files are made again with:
//!
//! ```text
//! cargo test -p bread-format --test conformance -- --ignored
//! ```

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bread_format::{
    BreadFile, BreadReader, BreadWriter, ChunkTag, Connectivity, DecodeMeshError, DecodeSceneError,
    HollowEntry, MESH_TAG, METADATA_TAG, Mesh, MeshCoding, Meta, MetadataEntry, Node, NodeKind,
    PROGRAM_TAG, PaintDocument, PaintNode, PaintRun, PaintRuns, PaintTrees, PaintedTriangle,
    ProgramEntry, ROLE_RAFT, ROLE_SUPPORTS, ROLE_TAG, ReadBreadError, ReadFileError, RoleEntry,
    SCENE_TAG, SUPPORT_PREVIEW_TAG, SURFACE_TAG, Scene, SupportEntry, SupportPreview, SurfaceEntry,
    THUMBNAIL_TAG, Transform, VOLUME_MODIFIER, VOLUME_NEGATIVE, VOLUME_SUPPORT_BLOCKER,
    VOLUME_SUPPORT_ENFORCER, VOLUME_TAG, VOLUME_UNCUT, VertexCoding, VolumeEntry, encode_mesh,
    encode_mesh_v2_with, encode_paint, read_file, write_file,
};
use sha2::{Digest, Sha256, Sha384};

/// A conformance file: its name, what it shows, and what it holds.
struct Case {
    name: &'static str,
    description: &'static str,
    file: fn() -> BreadFile,
    /// Chunks a reader skips, written right after the scene chunk.
    skipped: &'static [Extra],
    /// How the meshes are written.
    meshes: Writing,
}

/// How a case writes its meshes: as `write_file` does, as version 1, or as
/// version 2 with given codings. `SurfaceVersion1` writes the meshes as
/// `write_file` does, and the surface paint chunk as its version 1, which
/// names no program.
#[derive(Clone, Copy)]
enum Writing {
    Auto,
    Version1,
    Version2(Connectivity, VertexCoding),
    SurfaceVersion1,
}

/// A chunk the crate does not write: its tag, version and payload.
type Extra = (ChunkTag, u16, &'static [u8]);

const CASES: &[Case] = &[
    Case {
        name: "triangle",
        description: "One triangle, shown by one leaf, with no names and no transform.",
        file: triangle,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "cube",
        description: "A unit cube of 8 vertices and 12 triangles, with a named scene, node and \
                      mesh.",
        file: cube,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "two-parts",
        description: "A named group of two named leaves, each showing its own mesh, one of them \
                      moved. One name holds text beyond ASCII, and the group has a comment.",
        file: two_parts,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "shared-mesh",
        description: "One mesh, kept as a mesh resource and shown by two leaves with different \
                      transforms: one moved, one turned, scaled and moved.",
        file: shared_mesh,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "rotated-triangle",
        description: "One triangle listed from its second corner, which the triangle codec \
                      stores from another corner: a reader gives back the listed one.",
        file: rotated_triangle,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "unknown-chunk",
        description: "The triangle file with a chunk of an official-looking tag that no reader \
                      knows, at version 9, after the scene chunk: a reader skips it.",
        file: triangle,
        skipped: &[(ChunkTag(*b"ZZZZ"), 9, b"a chunk no reader knows")],
        meshes: Writing::Auto,
    },
    Case {
        name: "private-chunk",
        description: "The triangle file with a private chunk after the scene chunk: a reader \
                      that does not know it skips it.",
        file: triangle,
        skipped: &[(ChunkTag(*b"xmpl"), 1, b"example: private data")],
        meshes: Writing::Auto,
    },
    Case {
        name: "slicer-data",
        description: "A hollowed model with supports: project settings, a supports entry whose \
                      support leaf shows an empty mesh, and a hollows entry whose original mesh \
                      no leaf shows.",
        file: slicer_data,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "thumbnail",
        description: "The triangle file with a thumbnail, written as the first chunk: a PNG of \
                      2 x 2 pixels, three of them opaque and one transparent.",
        file: thumbnail,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "support-preview",
        description: "A triangle model with supports whose support leaf shows an empty mesh, \
                      and a preview of those supports: a reader that shows the preview shows \
                      a post under the triangle.",
        file: support_preview,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "surface-paint",
        description: "The cube with paint on its faces: detail on its first two triangles, and \
                      supports kept off two triangles at half strength. Each mask names the cube \
                      by its fingerprint. The surface paint chunk is version 1, whose entries \
                      name no program.",
        file: surface_paint,
        skipped: &[],
        meshes: Writing::SurfaceVersion1,
    },
    Case {
        name: "surface-programs",
        description: "The cube painted by two programs, each with its own mask of the same kind \
                      on the same leaf: one keeps supports off the first four triangles, the \
                      other off the last four. Each program uses only its own.",
        file: surface_programs,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "surface-tree",
        description: "Two copies of a shared cube with paint that splits triangles (document \
                      version 2). On the left copy, supports both ways (kind 3): triangle 0 \
                      must touch all over, and triangles 4, 5 and 11 are split on one, two and \
                      three sides, with a split inside a split; and detail (kind 0) at the \
                      strengths 255, 3, 17, 18 and 128, which take one to ten groups. On the \
                      right copy, supports both ways as version 1 runs.",
        file: surface_tree,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "surface-tree-ignored",
        description: "Two copies of a shared cube with nine paint entries a reader treats as \
                      absent. On the left copy: kind 3 with a value of 3, a split from \
                      special corner 3, a node 33 deep, and a tree stream whose unused bits are \
                      not 0. On the right copy: a gap of 0 after the first painted triangle, a \
                      painted triangle past the mesh, paint made on another mesh, a document \
                      version 9, and the reserved kind 4.",
        file: surface_tree_ignored,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "roles",
        description: "A triangle on supports kept as data, beside supports made by another \
                      program and a raft, both kept as meshes. The role chunk names the posts \
                      leaf as supports and the plate leaf as a raft; the triangle is a model, \
                      and the supports leaf shows supports because a supports entry names it.",
        file: roles,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "volumes",
        description: "A model with every kind of volume: a support enforcer, a support blocker, \
                      a modifier with its settings, and a negative volume with the model before \
                      the cut, which no leaf shows. A hollowed model shares the enforcer's mesh, \
                      and a raft stands under both. A reader that skips the volume chunk shows \
                      the three leaves and none of the volumes.",
        file: volumes,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "metadata",
        description: "The two parts with metadata: every registered key about the whole file, a \
                      title and an id for the base, an id and a program's own key for the lid.",
        file: metadata,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "metadata-ignored",
        description: "The triangle file with a metadata chunk whose seven entries a reader reads \
                      as absent: a reserved key, two that are not keys, a designer that is not \
                      UTF-8, an id of 15 bytes, a title about node 9, which the scene does not \
                      have, and a second designer about the file. The file has no metadata.",
        file: triangle,
        skipped: &[(METADATA_TAG, 1, METADATA_IGNORED)],
        meshes: Writing::Auto,
    },
    Case {
        name: "metadata-malformed",
        description: "The triangle file with a metadata chunk that counts two entries and holds \
                      one: a reader reads a malformed payload as no metadata at all.",
        file: triangle,
        skipped: &[(METADATA_TAG, 1, METADATA_MALFORMED)],
        meshes: Writing::Auto,
    },
    Case {
        name: "program-data",
        description: "Two parts in a group, with program data: two documents of one program, \
                      about the whole file and about the group, and one of another program, \
                      about a part.",
        file: program_data,
        skipped: &[],
        meshes: Writing::Auto,
    },
    Case {
        name: "mesh-version-1",
        description: "The wavy grid with its mesh as a version 1 chunk, which every reader still reads.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version1,
    },
    Case {
        name: "mesh-a-meshopt",
        description: "The wavy grid, its triangles in their own order (connectivity A), and its vertices through the meshopt vertex codec.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::InOrder, VertexCoding::Meshopt),
    },
    Case {
        name: "mesh-a-rans",
        description: "The wavy grid, its triangles in their own order (connectivity A), and its vertices predicted and coded with rANS.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::InOrder, VertexCoding::Rans),
    },
    Case {
        name: "mesh-a-planes",
        description: "The wavy grid, its triangles in their own order (connectivity A), and its vertices predicted and stored as byte planes.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::InOrder, VertexCoding::Planes),
    },
    Case {
        name: "mesh-b-meshopt",
        description: "The wavy grid, its triangles reordered with the permutation back (connectivity B), and its vertices through the meshopt vertex codec.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::Reordered, VertexCoding::Meshopt),
    },
    Case {
        name: "mesh-b-rans",
        description: "The wavy grid, its triangles reordered with the permutation back (connectivity B), and its vertices predicted and coded with rANS.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::Reordered, VertexCoding::Rans),
    },
    Case {
        name: "mesh-b-planes",
        description: "The wavy grid, its triangles reordered with the permutation back (connectivity B), and its vertices predicted and stored as byte planes.",
        file: wavy,
        skipped: &[],
        meshes: Writing::Version2(Connectivity::Reordered, VertexCoding::Planes),
    },
];

/// A PNG of 2 x 2 pixels, 8-bit RGBA: crust brown and crumb on top, crumb
/// and a transparent pixel below.
const THUMBNAIL_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x08, 0x06, 0x00, 0x00, 0x00, 0x72, 0xb6, 0x0d,
    0x24, 0x00, 0x00, 0x00, 0x17, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xe8, 0x8e, 0xd2, 0xfe,
    0xff, 0xe9, 0xda, 0xec, 0xff, 0x0c, 0x60, 0x82, 0x81, 0x81, 0x01, 0x00, 0x5c, 0x5c, 0x08, 0xd4,
    0x41, 0xf2, 0x7c, 0x42, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

fn named(name: &str) -> Option<Meta> {
    Some(Meta {
        name: Some(name.into()),
        comment: None,
    })
}

fn leaf(meta: Option<Meta>, transform: Option<Transform>, mesh: usize) -> Node {
    Node {
        meta,
        transform,
        kind: NodeKind::Leaf { mesh },
    }
}

fn moved(translation: [f64; 3]) -> Option<Transform> {
    Some(Transform {
        linear: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation,
    })
}

fn triangle_mesh(triangle: [u32; 3]) -> Mesh {
    Mesh {
        meta: None,
        vertices: vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
        triangles: vec![triangle],
    }
}

/// A scene of one leaf, at the root, showing `mesh`.
fn one_leaf(scene: Option<Meta>, node: Option<Meta>, mesh: Mesh) -> BreadFile {
    BreadFile {
        scene: Scene {
            meta: scene,
            meshes: vec![mesh],
            nodes: vec![leaf(node, None, 0)],
            roots: vec![0],
            ..Scene::default()
        },
        ..BreadFile::default()
    }
}

fn triangle() -> BreadFile {
    one_leaf(None, None, triangle_mesh([0, 1, 2]))
}

fn thumbnail() -> BreadFile {
    BreadFile {
        thumbnail: Some(THUMBNAIL_PNG.to_vec()),
        ..triangle()
    }
}

fn rotated_triangle() -> BreadFile {
    one_leaf(None, None, triangle_mesh([1, 2, 0]))
}

fn cube() -> BreadFile {
    one_leaf(named("cube scene"), named("cube"), cube_mesh("cube mesh"))
}

/// A 5 x 5 grid of vertices on a wavy surface, 32 triangles listed in a
/// scattered order, its vertices numbered by first use as connectivity B
/// needs. Some coordinates are -0.0, a subnormal and both infinities, which a
/// prediction turns into +0.0.
fn wavy_mesh() -> Mesh {
    let at = |x: u32, y: u32| 5 * y + x;
    let mut grid = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            let [a, b, c, d] = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            grid.push([a, b, c]);
            grid.push([c, d, a]);
        }
    }
    let position = |v: u32| -> [f32; 3] {
        let (x, y) = (v % 5, v / 5);
        match v {
            0 => [-0.0, f32::from_bits(1), 0.5],
            12 => [0.5, 0.5, f32::INFINITY],
            24 => [1.0, 1.0, f32::NEG_INFINITY],
            _ => [
                x as f32 * 0.25,
                y as f32 * 0.25,
                ((x * 7 + y * 3) % 5) as f32 * 0.125,
            ],
        }
    };
    // Every triangle once, in the order 0, 7, 14, ... modulo 32.
    let mut renumber = [u32::MAX; 25];
    let mut vertices = Vec::new();
    let triangles = (0..32)
        .map(|i| {
            grid[(i * 7) % 32].map(|v| {
                if renumber[v as usize] == u32::MAX {
                    renumber[v as usize] = vertices.len() as u32;
                    vertices.push(position(v));
                }
                renumber[v as usize]
            })
        })
        .collect();
    Mesh {
        meta: named("wavy"),
        vertices,
        triangles,
    }
}

fn wavy() -> BreadFile {
    one_leaf(None, named("wavy"), wavy_mesh())
}

/// The SHA-384 fingerprint of `mesh` (`SPEC.md`, section 10.1).
fn fingerprint(mesh: &Mesh) -> [u8; 48] {
    let mut hasher = Sha384::new();
    hasher.update((mesh.vertices.len() as u64).to_le_bytes());
    for vertex in &mesh.vertices {
        for coordinate in vertex {
            hasher.update(coordinate.to_bits().to_le_bytes());
        }
    }
    hasher.update((mesh.triangles.len() as u64).to_le_bytes());
    for triangle in &mesh.triangles {
        for index in triangle {
            hasher.update(index.to_le_bytes());
        }
    }
    hasher.finalize().into()
}

/// A version 1 paint document for `mesh`, from its runs.
fn mask(mesh: &Mesh, runs: &[(u32, u8)]) -> Vec<u8> {
    let mut document = (mesh.triangles.len() as u32).to_le_bytes().to_vec();
    document.extend(fingerprint(mesh));
    document.extend((runs.len() as u32).to_le_bytes());
    for &(length, value) in runs {
        document.extend(length.to_le_bytes());
        document.push(value);
    }
    document
}

/// The program the paint of the cases belongs to.
const PAINTER: &str = "example-slicer";

/// A version 1 paint entry of `program` on `leaf`.
fn mask_entry(program: &str, leaf: usize, kind: u8, document: Vec<u8>) -> SurfaceEntry {
    SurfaceEntry {
        program: Some(program.into()),
        leaf,
        kind,
        version: 1,
        document,
    }
}

fn surface_paint() -> BreadFile {
    let file = cube();
    let mesh = &file.scene.meshes[0];
    let surface = vec![
        mask_entry(PAINTER, 0, 0, mask(mesh, &[(2, 255), (10, 0)])),
        mask_entry(PAINTER, 0, 2, mask(mesh, &[(4, 0), (2, 128), (6, 0)])),
    ];
    BreadFile { surface, ..file }
}

fn surface_programs() -> BreadFile {
    let file = cube();
    let mesh = &file.scene.meshes[0];
    let surface = vec![
        mask_entry(PAINTER, 0, 2, mask(mesh, &[(4, 255), (8, 0)])),
        mask_entry("other-slicer", 0, 2, mask(mesh, &[(8, 0), (4, 255)])),
    ];
    BreadFile { surface, ..file }
}

fn leaf_paint(value: u8) -> PaintNode {
    PaintNode::Leaf(value)
}

fn split_paint(special: u8, children: Vec<PaintNode>) -> PaintNode {
    PaintNode::Split { special, children }
}

/// A version 2 paint entry on `leaf`, made on `mesh`.
fn tree_entry(leaf: usize, kind: u8, mesh: &Mesh, trees: Vec<(u32, PaintNode)>) -> SurfaceEntry {
    let document = PaintDocument::Trees(PaintTrees {
        triangle_count: mesh.triangles.len() as u32,
        fingerprint: fingerprint(mesh),
        triangles: trees
            .into_iter()
            .map(|(triangle, tree)| PaintedTriangle { triangle, tree })
            .collect(),
    });
    SurfaceEntry {
        program: Some(PAINTER.into()),
        leaf,
        kind,
        version: 2,
        document: encode_paint(&document).unwrap(),
    }
}

/// A version 2 paint document by hand, for documents the crate does not
/// write: the gaps, then the trees as a list of 4-bit groups.
fn raw_tree_entry(leaf: usize, kind: u8, mesh: &Mesh, gaps: &[u32], groups: &[u8]) -> SurfaceEntry {
    let mut document = (mesh.triangles.len() as u32).to_le_bytes().to_vec();
    document.extend(fingerprint(mesh));
    document.extend((gaps.len() as u32).to_le_bytes());
    for gap in gaps {
        document.extend(gap.to_le_bytes());
    }
    let mut stream = Vec::new();
    for (i, &group) in groups.iter().enumerate() {
        if i % 2 == 0 {
            stream.push(group);
        } else {
            *stream.last_mut().unwrap() |= group << 4;
        }
    }
    document.extend((stream.len() as u32).to_le_bytes());
    document.extend(stream);
    SurfaceEntry {
        program: Some(PAINTER.into()),
        leaf,
        kind,
        version: 2,
        document,
    }
}

fn surface_tree() -> BreadFile {
    let file = shared_mesh();
    let mesh = &file.scene.meshes[0];
    let both_ways = vec![
        (0, leaf_paint(1)),
        (4, split_paint(2, vec![leaf_paint(2), leaf_paint(0)])),
        (
            5,
            split_paint(
                1,
                vec![
                    leaf_paint(1),
                    split_paint(
                        0,
                        vec![leaf_paint(2), leaf_paint(1), leaf_paint(0), leaf_paint(2)],
                    ),
                    leaf_paint(0),
                ],
            ),
        ),
        (
            11,
            split_paint(
                0,
                vec![
                    leaf_paint(0),
                    leaf_paint(1),
                    leaf_paint(2),
                    split_paint(2, vec![leaf_paint(1), leaf_paint(2)]),
                ],
            ),
        ),
    ];
    let detail = vec![
        (1, leaf_paint(255)),
        (
            2,
            split_paint(
                0,
                vec![
                    leaf_paint(3),
                    leaf_paint(17),
                    leaf_paint(18),
                    leaf_paint(128),
                ],
            ),
        ),
    ];
    let runs = PaintDocument::Runs(PaintRuns {
        triangle_count: 12,
        fingerprint: fingerprint(mesh),
        runs: [(2, 1), (3, 0), (1, 2), (6, 0)]
            .map(|(length, value)| PaintRun { length, value })
            .to_vec(),
    });
    let surface = vec![
        tree_entry(0, 0, mesh, detail),
        tree_entry(0, 3, mesh, both_ways),
        mask_entry(PAINTER, 1, 3, encode_paint(&runs).unwrap()),
    ];
    BreadFile { surface, ..file }
}

fn surface_tree_ignored() -> BreadFile {
    let file = shared_mesh();
    let mesh = &file.scene.meshes[0];
    // A chain of 33 splits of one side: each split's first stored child, its
    // last, splits again, and leaves close every level.
    let mut deep = vec![1; 33];
    deep.extend([4; 34]);
    let mut unknown_version = tree_entry(1, 3, mesh, vec![(0, leaf_paint(1))]);
    unknown_version.version = 9;
    let surface = vec![
        raw_tree_entry(0, 0, mesh, &[3], &[1 | (3 << 2), 4, 4]),
        raw_tree_entry(0, 1, mesh, &[0], &deep),
        raw_tree_entry(0, 2, mesh, &[0], &[4, 4]),
        raw_tree_entry(0, 3, mesh, &[7], &[12, 0]),
        raw_tree_entry(1, 0, mesh, &[2, 0], &[4, 4]),
        raw_tree_entry(1, 1, mesh, &[12], &[4]),
        tree_entry(1, 2, &triangle_mesh([0, 1, 2]), vec![(0, leaf_paint(1))]),
        unknown_version,
        tree_entry(1, 4, mesh, vec![(0, leaf_paint(1))]),
    ];
    BreadFile { surface, ..file }
}

fn two_parts() -> BreadFile {
    let group = Node {
        meta: Some(Meta {
            name: Some("assembly".into()),
            comment: Some("Two parts that print together.".into()),
        }),
        transform: None,
        kind: NodeKind::Group {
            children: vec![0, 1],
        },
    };
    BreadFile {
        scene: Scene {
            meshes: vec![cube_mesh("base"), triangle_mesh([0, 1, 2])],
            nodes: vec![
                leaf(named("base"), None, 0),
                leaf(named("lid \u{2014} top"), moved([0.0, 0.0, 1.5]), 1),
                group,
            ],
            roots: vec![2],
            ..Scene::default()
        },
        ..BreadFile::default()
    }
}

fn program_data() -> BreadFile {
    let entry = |program: &str, node, version, document: &str| ProgramEntry {
        program: program.into(),
        node,
        version,
        document: document.as_bytes().to_vec(),
    };
    BreadFile {
        program_data: vec![
            entry("example-measurer", Some(1), 1, "lid_thickness_mm = 1.5\n"),
            entry("example-slicer", None, 1, "layer_height_mm = 0.2\n"),
            entry("example-slicer", Some(2), 3, "supports = \"tree\"\n"),
        ],
        ..two_parts()
    }
}

fn shared_mesh() -> BreadFile {
    let shared = |name, transform| Node {
        meta: named(name),
        transform,
        kind: NodeKind::SharedLeaf { resource: 0 },
    };
    // A quarter turn about z at half size, then moved.
    let turned = Transform {
        linear: [[0.0, -0.5, 0.0], [0.5, 0.0, 0.0], [0.0, 0.0, 0.5]],
        translation: [-3.25, 0.1, 1e-3],
    };
    BreadFile {
        scene: Scene {
            meshes: vec![cube_mesh("shared cube")],
            mesh_resources: vec![0],
            nodes: vec![
                shared("left", moved([2.0, 0.0, 0.0])),
                shared("right", Some(turned)),
            ],
            roots: vec![0, 1],
            ..Scene::default()
        },
        ..BreadFile::default()
    }
}

fn slicer_data() -> BreadFile {
    let empty = Mesh {
        meta: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    BreadFile {
        scene: Scene {
            meshes: vec![triangle_mesh([0, 1, 2]), empty, cube_mesh("original")],
            nodes: vec![
                leaf(named("model"), None, 0),
                leaf(named("supports"), None, 1),
            ],
            roots: vec![0, 1],
            ..Scene::default()
        },
        settings: Some(b"version = 1\n".to_vec()),
        supports: vec![SupportEntry {
            model: 0,
            support: 1,
            generator: "example".into(),
            version: 1,
            document: b"supports document".to_vec(),
        }],
        hollows: vec![HollowEntry {
            model: 0,
            original: 2,
            generator: "example".into(),
            version: 1,
            document: b"hollows document".to_vec(),
        }],
        thumbnail: None,
        support_previews: Vec::new(),
        ..BreadFile::default()
    }
}

/// Metadata entries that a reader reads as absent, one per rule of
/// `SPEC.md`, 12.2, about the triangle file.
const METADATA_IGNORED: &[u8] = b"\x07\x00\x00\x00\xff\xff\xff\xff\x06\x00\x00\x00colour\x03\x00\x00\x00red\xff\xff\xff\xff\x05\x00\x00\x00Title\x01\x00\x00\x00x\xff\xff\xff\xff\x00\x00\x00\x00\x01\x00\x00\x00x\xff\xff\xff\xff\x08\x00\x00\x00designer\x02\x00\x00\x00\xff\xfe\xff\xff\xff\xff\x04\x00\x00\x00uuid\x0f\x00\x00\x00\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x09\x00\x00\x00\x05\x00\x00\x00title\x04\x00\x00\x00lost\xff\xff\xff\xff\x08\x00\x00\x00designer\x06\x00\x00\x00second";

/// A metadata payload that counts two entries and holds one.
const METADATA_MALFORMED: &[u8] =
    b"\x02\x00\x00\x00\xff\xff\xff\xff\x05\x00\x00\x00title\x03\x00\x00\x00cut";

/// The two parts, with metadata about the file and about each leaf.
fn metadata() -> BreadFile {
    let file = None;
    let base = Some(0);
    let lid = Some(1);
    let metadata = vec![
        MetadataEntry::text(file, "title", "Box with a lid"),
        MetadataEntry::text(file, "description", "A test box, in two parts."),
        MetadataEntry::text(file, "designer", "A. Designer"),
        MetadataEntry::text(file, "copyright", "\u{a9} 2026 A. Designer"),
        MetadataEntry::text(file, "license", "CC-BY-4.0"),
        MetadataEntry::text(file, "source", "https://example.com/box"),
        MetadataEntry::text(file, "created", "2026-11-21T14:30:00Z"),
        MetadataEntry::text(file, "generator", "bread-format conformance"),
        MetadataEntry::uuid(
            file,
            *b"\x1b\x4e\x28\xba\x2f\xa1\x41\xd2\x88\x3f\x0a\x40\x7f\x2b\x5c\x01",
        ),
        MetadataEntry::text(base, "title", "Base"),
        MetadataEntry::uuid(
            base,
            *b"\x1b\x4e\x28\xba\x2f\xa1\x41\xd2\x88\x3f\x0a\x40\x7f\x2b\x5c\x02",
        ),
        MetadataEntry::uuid(
            lid,
            *b"\x1b\x4e\x28\xba\x2f\xa1\x41\xd2\x88\x3f\x0a\x40\x7f\x2b\x5c\x03",
        ),
        MetadataEntry {
            node: lid,
            key: "example.note".into(),
            value: vec![0, 1, 2, 255],
        },
    ];
    BreadFile {
        metadata,
        ..two_parts()
    }
}

/// A triangle on supports kept as data, and two leaves that are not models
/// but whose meshes are kept: supports from another program and a raft. Their
/// names say nothing; the role chunk does.
fn roles() -> BreadFile {
    let empty = Mesh {
        meta: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    BreadFile {
        scene: Scene {
            meshes: vec![
                triangle_mesh([0, 1, 2]),
                empty,
                cube_mesh("imported"),
                cube_mesh("plate"),
            ],
            nodes: vec![
                leaf(named("model"), None, 0),
                leaf(named("supports"), None, 1),
                leaf(named("posts"), None, 2),
                leaf(named("plate"), None, 3),
            ],
            roots: vec![0, 1, 2, 3],
            ..Scene::default()
        },
        supports: vec![SupportEntry {
            model: 0,
            support: 1,
            generator: "example".into(),
            version: 1,
            document: b"supports document".to_vec(),
        }],
        roles: vec![
            RoleEntry {
                leaf: 2,
                role: ROLE_SUPPORTS,
            },
            RoleEntry {
                leaf: 3,
                role: ROLE_RAFT,
            },
        ],
        ..BreadFile::default()
    }
}

/// `scale` times the identity, then moved by `translation`.
fn scaled(scale: f64, translation: [f64; 3]) -> Option<Transform> {
    Some(Transform {
        linear: [[scale, 0.0, 0.0], [0.0, scale, 0.0], [0.0, 0.0, scale]],
        translation,
    })
}

fn volume(model: usize, kind: u8, mesh: usize, transform: Option<Transform>) -> VolumeEntry {
    VolumeEntry {
        model,
        kind,
        mesh,
        transform,
        program: PAINTER.into(),
        ..VolumeEntry::default()
    }
}

/// A model with a volume of every kind, a hollowed model, and a raft under
/// both. The model's leaf shows it already cut; meshes 1 to 5 and the
/// hollow's original are shown by no leaf.
fn volumes() -> BreadFile {
    BreadFile {
        scene: Scene {
            meshes: vec![
                cube_mesh("cut"),
                cube_mesh("uncut"),
                cube_mesh("enforcer"),
                cube_mesh("blocker"),
                cube_mesh("modifier"),
                cube_mesh("negative"),
                cube_mesh("plate"),
                cube_mesh("hollow"),
                cube_mesh("solid"),
            ],
            nodes: vec![
                leaf(named("model"), moved([0.0, 0.0, 1.0]), 0),
                leaf(named("plate"), None, 6),
                leaf(named("hollowed"), moved([3.0, 0.0, 1.0]), 7),
            ],
            roots: vec![0, 1, 2],
            ..Scene::default()
        },
        hollows: vec![HollowEntry {
            model: 2,
            original: 8,
            generator: "example".into(),
            version: 1,
            document: b"hollows document".to_vec(),
        }],
        roles: vec![RoleEntry {
            leaf: 1,
            role: ROLE_RAFT,
        }],
        volumes: volume_entries(),
        ..BreadFile::default()
    }
}

fn volume_entries() -> Vec<VolumeEntry> {
    vec![
        VolumeEntry {
            name: Some("under the overhang".into()),
            ..volume(
                0,
                VOLUME_SUPPORT_ENFORCER,
                2,
                scaled(0.25, [0.0, 0.0, -0.25]),
            )
        },
        volume(
            0,
            VOLUME_SUPPORT_BLOCKER,
            3,
            scaled(0.25, [0.75, 0.75, 0.0]),
        ),
        VolumeEntry {
            version: 1,
            document: b"infill = 40".to_vec(),
            ..volume(0, VOLUME_MODIFIER, 4, scaled(0.5, [0.25, 0.25, 0.25]))
        },
        volume(0, VOLUME_NEGATIVE, 5, scaled(0.5, [0.5, 0.5, 0.5])),
        volume(0, VOLUME_UNCUT, 1, None),
        volume(
            2,
            VOLUME_SUPPORT_ENFORCER,
            2,
            scaled(0.25, [0.0, 0.0, -0.25]),
        ),
    ]
}

/// A model on supports: the triangle, raised 5 above the plate, and its
/// supports, a post kept as data whose preview reaches up to the triangle.
fn support_preview() -> BreadFile {
    let empty = Mesh {
        meta: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    // A thin, three-sided post from the plate up to the model.
    let post = Mesh {
        meta: named("post"),
        vertices: vec![
            [1.0, 1.0, 0.0],
            [2.0, 1.0, 0.0],
            [1.0, 2.0, 0.0],
            [1.0, 1.0, 5.0],
            [2.0, 1.0, 5.0],
            [1.0, 2.0, 5.0],
        ],
        triangles: vec![
            [0, 2, 1],
            [3, 4, 5],
            [0, 1, 4],
            [0, 4, 3],
            [1, 2, 5],
            [1, 5, 4],
            [2, 0, 3],
            [2, 3, 5],
        ],
    };
    BreadFile {
        scene: Scene {
            meshes: vec![triangle_mesh([0, 1, 2]), empty],
            nodes: vec![
                leaf(named("model"), moved([0.0, 0.0, 5.0]), 0),
                leaf(named("supports"), None, 1),
            ],
            roots: vec![0, 1],
            ..Scene::default()
        },
        supports: vec![SupportEntry {
            model: 0,
            support: 1,
            generator: "example".into(),
            version: 1,
            document: b"supports document".to_vec(),
        }],
        support_previews: vec![SupportPreview {
            leaf: 1,
            mesh: post,
        }],
        ..BreadFile::default()
    }
}

fn cube_mesh(name: &str) -> Mesh {
    let vertices = (0..8)
        .map(|i| [i & 1, (i >> 1) & 1, (i >> 2) & 1].map(|c| c as f32))
        .collect();
    // Two triangles per face, wound counterclockwise seen from outside.
    let triangles = vec![
        [0, 2, 3],
        [0, 3, 1],
        [4, 5, 7],
        [4, 7, 6],
        [0, 1, 5],
        [0, 5, 4],
        [2, 6, 7],
        [2, 7, 3],
        [0, 4, 6],
        [0, 6, 2],
        [1, 3, 7],
        [1, 7, 5],
    ];
    Mesh {
        meta: named(name),
        vertices,
        triangles,
    }
}

/// A JSON value, written by hand: the files need only a few kinds of field.
enum Json {
    Null,
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

impl Json {
    fn int(n: impl Into<u64>) -> Self {
        Self::Number(n.into().to_string())
    }

    fn index(n: usize) -> Self {
        Self::Number(n.to_string())
    }

    /// The shortest decimal that reads back as the same `f64`.
    fn float(x: f64) -> Self {
        assert!(x.is_finite(), "JSON has no number for {x}");
        Self::Number(format!("{x:?}"))
    }

    fn text(s: &str) -> Self {
        Self::Text(s.into())
    }

    fn or_null<T>(value: Option<T>, f: impl FnOnce(T) -> Self) -> Self {
        value.map_or(Self::Null, f)
    }

    fn indices(list: &[usize]) -> Self {
        Self::List(list.iter().copied().map(Self::index).collect())
    }

    /// A list holding only numbers, text and nulls goes on one line.
    fn is_flat(&self) -> bool {
        let scalar = |v: &Self| matches!(v, Self::Null | Self::Number(_) | Self::Text(_));
        match self {
            Self::List(items) => items.iter().all(scalar),
            _ => false,
        }
    }

    fn write(&self, out: &mut String, indent: usize) {
        let pad = |out: &mut String, depth: usize| out.push_str(&"  ".repeat(depth));
        match self {
            Self::Null => out.push_str("null"),
            Self::Number(n) => out.push_str(n),
            Self::Text(s) => write_text(out, s),
            Self::List(items) if items.is_empty() => out.push_str("[]"),
            Self::List(items) if self.is_flat() => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    item.write(out, indent);
                }
                out.push(']');
            }
            Self::List(items) => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    pad(out, indent + 1);
                    item.write(out, indent + 1);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                pad(out, indent);
                out.push(']');
            }
            Self::Object(fields) => {
                out.push_str("{\n");
                for (i, (key, value)) in fields.iter().enumerate() {
                    pad(out, indent + 1);
                    write_text(out, key);
                    out.push_str(": ");
                    value.write(out, indent + 1);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                pad(out, indent);
                out.push('}');
            }
        }
    }
}

fn write_text(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn sha256(bytes: impl IntoIterator<Item = u8>) -> Json {
    let mut hasher = Sha256::new();
    for byte in bytes {
        hasher.update([byte]);
    }
    let mut hex = String::new();
    for byte in hasher.finalize() {
        write!(hex, "{byte:02x}").unwrap();
    }
    Json::Text(hex)
}

fn meta(meta: Option<&Meta>) -> Json {
    Json::or_null(meta, |meta| {
        Json::Object(vec![
            ("name", Json::or_null(meta.name.as_deref(), Json::text)),
            (
                "comment",
                Json::or_null(meta.comment.as_deref(), Json::text),
            ),
        ])
    })
}

fn mesh(mesh: &Mesh) -> Json {
    let vertex_bits = mesh
        .vertices
        .iter()
        .flatten()
        .flat_map(|c| c.to_bits().to_le_bytes());
    let index_bytes = mesh
        .triangles
        .iter()
        .flatten()
        .flat_map(|i| i.to_le_bytes());
    Json::Object(vec![
        ("meta", meta(mesh.meta.as_ref())),
        ("vertex_count", Json::index(mesh.vertices.len())),
        ("triangle_count", Json::index(mesh.triangles.len())),
        ("vertices_sha256", sha256(vertex_bits)),
        ("triangles_sha256", sha256(index_bytes)),
    ])
}

fn transform(transform: &Transform) -> Json {
    let row = |row: &[f64; 3]| Json::List(row.iter().copied().map(Json::float).collect());
    Json::Object(vec![
        (
            "linear",
            Json::List(transform.linear.iter().map(row).collect()),
        ),
        ("translation", row(&transform.translation)),
    ])
}

fn node(node: &Node) -> Json {
    let (kind, field, value) = match &node.kind {
        NodeKind::Group { children } => ("group", "children", Json::indices(children)),
        NodeKind::Leaf { mesh } => ("leaf", "mesh", Json::index(*mesh)),
        NodeKind::SharedLeaf { resource } => ("shared leaf", "resource", Json::index(*resource)),
        NodeKind::Reference { subtree } => ("reference", "subtree", Json::index(*subtree)),
    };
    Json::Object(vec![
        ("kind", Json::text(kind)),
        ("meta", meta(node.meta.as_ref())),
        (
            "transform",
            Json::or_null(node.transform.as_ref(), transform),
        ),
        (field, value),
    ])
}

fn document(
    mut fields: Vec<(&'static str, Json)>,
    (key, name): (&'static str, &str),
    version: u32,
    doc: &[u8],
) -> Json {
    fields.extend([
        (key, Json::text(name)),
        ("version", Json::int(version)),
        ("document_size", Json::index(doc.len())),
        ("document_sha256", sha256(doc.iter().copied())),
    ]);
    Json::Object(fields)
}

/// What a reader finds in a paint document it keeps: the triangles with a
/// value other than 0 somewhere, each with its pieces, depth first and
/// children first to last, their corners as weights over the triangle's.
fn painted(paint: &PaintDocument) -> Json {
    let whole = PaintNode::Leaf;
    let triangles: Vec<(u32, PaintNode)> = match paint {
        PaintDocument::Runs(runs) => runs
            .values()
            .enumerate()
            .filter(|&(_, value)| value != 0)
            .map(|(triangle, value)| (triangle as u32, whole(value)))
            .collect(),
        PaintDocument::Trees(trees) => trees
            .triangles
            .iter()
            .filter(|painted| painted.tree.max_value() != 0)
            .map(|painted| (painted.triangle, painted.tree.clone()))
            .collect(),
    };
    Json::List(
        triangles
            .iter()
            .map(|(triangle, tree)| {
                let pieces = tree.pieces();
                let pieces = pieces.iter().map(|piece| {
                    let corners = piece.corners.iter().map(|weights| {
                        Json::List(weights.iter().copied().map(Json::float).collect())
                    });
                    Json::Object(vec![
                        ("corners", Json::List(corners.collect())),
                        ("value", Json::int(u32::from(piece.value))),
                    ])
                });
                Json::Object(vec![
                    ("triangle", Json::int(*triangle)),
                    ("pieces", Json::List(pieces.collect())),
                ])
            })
            .collect(),
    )
}

/// A payload carried without being read: `null`, or its size and SHA-256.
fn payload(payload: Option<&[u8]>) -> Json {
    Json::or_null(payload, |payload| {
        Json::Object(vec![
            ("size", Json::index(payload.len())),
            ("sha256", sha256(payload.iter().copied())),
        ])
    })
}

/// The JSON that describes `file`.
/// A UUID in its usual text form: lowercase hex, grouped 8-4-4-4-12.
fn uuid_text(uuid: [u8; 16]) -> String {
    let hex: String = uuid.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

fn describe(description: &str, file: &BreadFile) -> String {
    let scene = &file.scene;
    let settings = payload(file.settings.as_deref());
    let supports = file.supports.iter().map(|entry| {
        let fields = vec![
            ("model", Json::index(entry.model)),
            ("support", Json::index(entry.support)),
        ];
        document(
            fields,
            ("generator", &entry.generator),
            entry.version,
            &entry.document,
        )
    });
    let hollows = file.hollows.iter().map(|entry| {
        let fields = vec![
            ("model", Json::index(entry.model)),
            ("original", Json::index(entry.original)),
        ];
        document(
            fields,
            ("generator", &entry.generator),
            entry.version,
            &entry.document,
        )
    });
    let previews = file.support_previews.iter().map(|preview| {
        Json::Object(vec![
            ("leaf", Json::index(preview.leaf)),
            ("mesh", mesh(&preview.mesh)),
        ])
    });
    let metadata = file.metadata.iter().map(|entry| {
        let value = if let Some(uuid) = entry.as_uuid() {
            Json::Text(uuid_text(uuid))
        } else if let Some(text) = entry.as_text() {
            Json::text(text)
        } else {
            payload(Some(&entry.value))
        };
        Json::Object(vec![
            ("subject", Json::or_null(entry.node, Json::index)),
            ("key", Json::text(&entry.key)),
            ("value", value),
        ])
    });
    let roles = file.roles.iter().map(|entry| {
        Json::Object(vec![
            ("leaf", Json::index(entry.leaf)),
            ("role", Json::int(u32::from(entry.role))),
        ])
    });
    let volumes = file.volumes.iter().map(|entry| {
        let fields = vec![
            ("model", Json::index(entry.model)),
            ("kind", Json::int(u32::from(entry.kind))),
            ("mesh", Json::index(entry.mesh)),
            ("name", Json::or_null(entry.name.as_deref(), Json::text)),
            (
                "transform",
                Json::or_null(entry.transform.as_ref(), transform),
            ),
        ];
        document(
            fields,
            ("program", &entry.program),
            entry.version,
            &entry.document,
        )
    });
    let surface = file.surface.iter().map(|entry| {
        let mesh = scene.leaf_mesh(entry.leaf).unwrap();
        Json::Object(vec![
            (
                "program",
                Json::or_null(entry.program.as_deref(), Json::text),
            ),
            ("leaf", Json::index(entry.leaf)),
            ("kind", Json::int(u32::from(entry.kind))),
            ("version", Json::int(entry.version)),
            ("document_size", Json::index(entry.document.len())),
            ("document_sha256", sha256(entry.document.iter().copied())),
            (
                "paint",
                Json::or_null(entry.paint(mesh), |paint| painted(&paint)),
            ),
        ])
    });
    let program_data = file.program_data.iter().map(|entry| {
        Json::Object(vec![
            ("program", Json::text(&entry.program)),
            ("subject", Json::or_null(entry.node, Json::index)),
            ("version", Json::int(entry.version)),
            ("document_size", Json::index(entry.document.len())),
            ("document_sha256", sha256(entry.document.iter().copied())),
        ])
    });
    let json = Json::Object(vec![
        ("description", Json::text(description)),
        ("meta", meta(scene.meta.as_ref())),
        (
            "meshes",
            Json::List(scene.meshes.iter().map(mesh).collect()),
        ),
        ("mesh_resources", Json::indices(&scene.mesh_resources)),
        ("nodes", Json::List(scene.nodes.iter().map(node).collect())),
        ("subtrees", Json::indices(&scene.subtrees)),
        ("roots", Json::indices(&scene.roots)),
        ("settings", settings),
        ("supports", Json::List(supports.collect())),
        ("hollows", Json::List(hollows.collect())),
        ("thumbnail", payload(file.thumbnail.as_deref())),
        ("support_previews", Json::List(previews.collect())),
        ("surface", Json::List(surface.collect())),
        ("roles", Json::List(roles.collect())),
        ("metadata", Json::List(metadata.collect())),
        ("program_data", Json::List(program_data.collect())),
        ("volumes", Json::List(volumes.collect())),
    ]);
    let mut out = String::new();
    json.write(&mut out, 0);
    out.push('\n');
    out
}

fn valid_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/valid")
}

/// `bytes` with the meshes of `file` written as `writing` says.
fn with_meshes(bytes: Vec<u8>, file: &BreadFile, writing: Writing) -> Vec<u8> {
    let encode = |mesh: &Mesh| -> (u16, Vec<u8>) {
        match writing {
            Writing::Auto | Writing::SurfaceVersion1 => {
                unreachable!("auto meshes are not rewritten")
            }
            Writing::Version1 => (1, encode_mesh(mesh).expect("the mesh encodes")),
            Writing::Version2(connectivity, vertices) => {
                let coding = MeshCoding {
                    connectivity,
                    vertices,
                };
                (
                    2,
                    encode_mesh_v2_with(mesh, coding).expect("the mesh encodes"),
                )
            }
        }
    };
    if matches!(writing, Writing::Auto | Writing::SurfaceVersion1) {
        return bytes;
    }
    let mut meshes = file.scene.meshes.iter();
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut writer = BreadWriter::new(Vec::new()).expect("the header writes");
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        let (version, payload) = if chunk.tag == MESH_TAG {
            encode(meshes.next().expect("one mesh per mesh chunk"))
        } else {
            (chunk.version, chunk.payload)
        };
        writer
            .chunk(chunk.tag, version, &payload)
            .expect("the chunk writes");
    }
    writer.finish().expect("the file ends")
}

/// `bytes` with the surface paint chunk written as its version 1: the
/// entries without their program names.
fn with_surface_v1(bytes: Vec<u8>, file: &BreadFile) -> Vec<u8> {
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut writer = BreadWriter::new(Vec::new()).expect("the header writes");
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        if chunk.tag != SURFACE_TAG {
            writer
                .chunk(chunk.tag, chunk.version, &chunk.payload)
                .expect("the chunk writes");
            continue;
        }
        let mut payload = (file.surface.len() as u32).to_le_bytes().to_vec();
        for entry in &file.surface {
            payload.extend((entry.leaf as u32).to_le_bytes());
            payload.push(entry.kind);
            payload.extend(entry.version.to_le_bytes());
            payload.extend((entry.document.len() as u32).to_le_bytes());
            payload.extend(&entry.document);
        }
        writer
            .chunk(SURFACE_TAG, 1, &payload)
            .expect("the chunk writes");
    }
    writer.finish().expect("the file ends")
}

/// `bytes` with the `skipped` chunks written right after the scene chunk.
fn with_skipped(bytes: Vec<u8>, skipped: &[Extra]) -> Vec<u8> {
    if skipped.is_empty() {
        return bytes;
    }
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut writer = BreadWriter::new(Vec::new()).expect("the header writes");
    let mut first = true;
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        writer
            .chunk(chunk.tag, chunk.version, &chunk.payload)
            .expect("the chunk writes");
        if std::mem::take(&mut first) {
            for &(tag, version, payload) in skipped {
                writer
                    .chunk(tag, version, payload)
                    .expect("the chunk writes");
            }
        }
    }
    writer.finish().expect("the file ends")
}

/// The bytes of a case and the JSON that describes them.
fn generate(case: &Case) -> (Vec<u8>, String) {
    let file = (case.file)();
    let bytes = write_file(&file, Vec::new()).expect("the case writes");
    let bytes = with_meshes(bytes, &file, case.meshes);
    let mut file = file;
    let bytes = if matches!(case.meshes, Writing::SurfaceVersion1) {
        let bytes = with_surface_v1(bytes, &file);
        // Read back, the entries name no program.
        for entry in &mut file.surface {
            entry.program = None;
        }
        bytes
    } else {
        bytes
    };
    let bytes = with_skipped(bytes, case.skipped);
    let mut back = read_file(bytes.as_slice()).expect("the case reads");
    // The crate carries the chunks it does not know: the skipped ones of
    // tags it does not read come back as they were written.
    let carried: Vec<(ChunkTag, u16, Vec<u8>)> = std::mem::take(&mut back.other_chunks)
        .into_iter()
        .map(|chunk| (chunk.tag, chunk.version, chunk.payload))
        .collect();
    let unknown: Vec<(ChunkTag, u16, Vec<u8>)> = case
        .skipped
        .iter()
        .filter(|&&(tag, _, _)| bread_format::supported_version(tag).is_none())
        .map(|&(tag, version, payload)| (tag, version, payload.to_vec()))
        .collect();
    assert!(carried == unknown, "{} carries other chunks", case.name);
    assert!(back == file, "{} does not come back the same", case.name);
    let json = describe(case.description, &back);
    (bytes, json)
}

#[test]
fn the_files_match_their_cases() {
    let dir = valid_dir();
    for case in CASES {
        let (bytes, _) = generate(case);
        let stored = std::fs::read(dir.join(format!("{}.bread", case.name)))
            .unwrap_or_else(|err| panic!("{}.bread: {err}", case.name));
        assert!(
            stored == bytes,
            "{}.bread is not what the case writes",
            case.name
        );

        let file = read_file(stored.as_slice()).expect("the stored file reads");
        let json = std::fs::read_to_string(dir.join(format!("{}.json", case.name)))
            .unwrap_or_else(|err| panic!("{}.json: {err}", case.name));
        assert_eq!(
            json,
            describe(case.description, &file),
            "{}.json",
            case.name
        );
    }
}

/// The rotated triangle only means something if the codec stores it from
/// another corner. Its mesh chunk then lists one rotation: the payload ends
/// with a count of 1, a gap and a corner.
#[test]
fn the_rotated_triangle_is_stored_rotated() {
    let case = CASES.iter().find(|case| case.name == "rotated-triangle");
    let file = (case.expect("the case exists").file)();
    let bytes = write_file(&file, Vec::new()).expect("the case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        if chunk.tag == MESH_TAG {
            let parts = mesh_parts(&chunk.payload);
            assert_eq!(parts[1], [1], "the codec rotates the triangle");
            return;
        }
    }
    panic!("the file has no mesh chunk");
}

/// Section 8.1 asks for the thumbnail as the first chunk, so a program that
/// only wants the picture reads one chunk.
#[test]
fn the_thumbnail_is_the_first_chunk() {
    let bytes = std::fs::read(valid_dir().join("thumbnail.bread")).expect("the file exists");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let first = reader.next_chunk().expect("the chunk reads");
    let first = first.expect("the file has a chunk");
    assert_eq!(first.tag, THUMBNAIL_TAG);
    assert_eq!(first.payload, THUMBNAIL_PNG);
}

/// The support preview comes after the mesh chunks, where the crate writes
/// it, and holds one preview.
#[test]
fn the_support_preview_is_the_last_chunk() {
    let bytes = std::fs::read(valid_dir().join("support-preview.bread")).expect("the file exists");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut last = None;
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        last = Some(chunk);
    }
    let last = last.expect("the file has chunks");
    assert_eq!(last.tag, SUPPORT_PREVIEW_TAG);
    assert_eq!(last.payload[..4], 1u32.to_le_bytes());
}

/// A file every reader must refuse: its name, what is wrong with it, the
/// reason a reader gives, and the chunk the reason is about, if any.
struct Invalid {
    name: &'static str,
    description: &'static str,
    reason: &'static str,
    chunk: Option<ChunkTag>,
    bytes: fn() -> Vec<u8>,
}

const INVALID: &[Invalid] = &[
    Invalid {
        name: "wrong-magic",
        description: "The triangle file with its magic spelled `bread` instead of `BREAD`.",
        reason: "not-bread",
        chunk: None,
        bytes: wrong_magic,
    },
    Invalid {
        name: "text-mode-magic",
        description: "The triangle file after a text-mode transfer turned every CR LF into LF, \
                      which changes the magic.",
        reason: "not-bread",
        chunk: None,
        bytes: text_mode_magic,
    },
    Invalid {
        name: "newer-container",
        description: "The triangle file with container version 2.",
        reason: "version",
        chunk: None,
        bytes: newer_container,
    },
    Invalid {
        name: "container-version-0",
        description: "The triangle file with container version 0: versions start at 1.",
        reason: "version",
        chunk: None,
        bytes: container_version_0,
    },
    Invalid {
        name: "cut-short",
        description: "The triangle file with its last byte cut off, inside the stored bytes of \
                      the mesh chunk.",
        reason: "cut-short",
        chunk: None,
        bytes: cut_short,
    },
    Invalid {
        name: "crc-mismatch",
        description: "The triangle file with one bit flipped in the stored bytes of the mesh \
                      chunk, so they no longer match its CRC.",
        reason: "crc",
        chunk: Some(MESH_TAG),
        bytes: crc_mismatch,
    },
    Invalid {
        name: "wrong-raw-length",
        description: "The triangle file with the raw length of the scene chunk one byte more \
                      than its payload decompresses to.",
        reason: "bad-payload",
        chunk: Some(SCENE_TAG),
        bytes: wrong_raw_length,
    },
    Invalid {
        name: "two-frames",
        description: "The triangle file with the scene chunk stored as two Zstandard frames in a \
                      row, which decompress to its payload but are not one frame.",
        reason: "bad-payload",
        chunk: Some(SCENE_TAG),
        bytes: two_frames,
    },
    Invalid {
        name: "huge-raw-length",
        description: "The triangle file with the raw length of the mesh chunk set to 2^63: a \
                      reader that allocates it up front asks for 8 EiB.",
        reason: "bad-payload",
        chunk: Some(MESH_TAG),
        bytes: huge_raw_length,
    },
    Invalid {
        name: "newer-chunk",
        description: "The triangle file with its mesh chunk at version 3, which this version of \
                      the format does not describe.",
        reason: "version",
        chunk: Some(MESH_TAG),
        bytes: newer_chunk,
    },
    Invalid {
        name: "no-such-vertex",
        description: "A mesh of 3 vertices whose triangle names vertex 3, which it does not have.",
        reason: "no-such-vertex",
        chunk: Some(MESH_TAG),
        bytes: no_such_vertex,
    },
    Invalid {
        name: "no-such-mesh",
        description: "A scene of one mesh whose leaf names mesh 1, which does not exist.",
        reason: "malformed",
        chunk: Some(SCENE_TAG),
        bytes: no_such_mesh,
    },
    Invalid {
        name: "two-scenes",
        description: "The triangle file with its scene chunk written twice.",
        reason: "chunk-count",
        chunk: Some(SCENE_TAG),
        bytes: two_scenes,
    },
    Invalid {
        name: "huge-vertex-count",
        description: "The triangle file with the vertex count of its mesh set to 2^32 - 1, far \
                      more than its vertex buffer can hold: a reader that allocates for it up \
                      front asks for 48 GiB.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: huge_vertex_count,
    },
    Invalid {
        name: "mesh-unknown-coding",
        description: "The triangle file with its mesh chunk naming vertex coding 3, which version 2 does not have.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: mesh_unknown_coding,
    },
    Invalid {
        name: "mesh-corner-3",
        description: "The triangle file with its triangle's corner value set to 3, which names no corner.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: mesh_corner_3,
    },
    Invalid {
        name: "mesh-repeated-permutation",
        description: "A mesh of two triangles in connectivity B whose permutation puts both at index 0.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: mesh_repeated_permutation,
    },
    Invalid {
        name: "mesh-rans-cut",
        description: "The triangle file with its vertices coded with rANS and the last byte of the rANS stream cut off.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: mesh_rans_cut,
    },
    Invalid {
        name: "mesh-rans-too-many-vertices",
        description: "The triangle file with its vertices coded with rANS and its vertex count set to 4, more than 3 per triangle: a reader that allowed it could be asked for a large mesh by a small payload.",
        reason: "malformed",
        chunk: Some(MESH_TAG),
        bytes: mesh_rans_too_many_vertices,
    },
    Invalid {
        name: "two-metadata-chunks",
        description: "The metadata file with its metadata chunk written twice.",
        reason: "chunk-count",
        chunk: Some(METADATA_TAG),
        bytes: two_metadata_chunks,
    },
    Invalid {
        name: "role-no-such-leaf",
        description: "The roles file with its raft entry naming node 9, which the scene does not \
                      have.",
        reason: "malformed",
        chunk: Some(ROLE_TAG),
        bytes: role_no_such_leaf,
    },
    Invalid {
        name: "role-same-leaf",
        description: "The roles file with both entries naming the posts leaf, one as supports and \
                      one as a raft.",
        reason: "malformed",
        chunk: Some(ROLE_TAG),
        bytes: role_same_leaf,
    },
    Invalid {
        name: "role-raft-on-supports",
        description: "The roles file with its raft entry naming the supports leaf, which a \
                      supports entry already names as supports.",
        reason: "malformed",
        chunk: Some(ROLE_TAG),
        bytes: role_raft_on_supports,
    },
    Invalid {
        name: "role-on-a-model",
        description: "The roles file with its raft entry naming the triangle, the model of a \
                      supports entry.",
        reason: "malformed",
        chunk: Some(ROLE_TAG),
        bytes: role_on_a_model,
    },
    Invalid {
        name: "program-no-such-node",
        description: "The program data file with an entry about node 3, which the scene does \
                      not have.",
        reason: "malformed",
        chunk: Some(PROGRAM_TAG),
        bytes: program_no_such_node,
    },
    Invalid {
        name: "program-same-subject",
        description: "The program data file with two entries of one program about the group.",
        reason: "malformed",
        chunk: Some(PROGRAM_TAG),
        bytes: program_same_subject,
    },
    Invalid {
        name: "program-bad-name",
        description: "The program data file with an entry whose program name starts with an \
                      uppercase letter.",
        reason: "malformed",
        chunk: Some(PROGRAM_TAG),
        bytes: program_bad_name,
    },
    Invalid {
        name: "surface-bad-name",
        description: "The surface tree file with its first paint entry belonging to a program \
                      whose name starts with an uppercase letter.",
        reason: "malformed",
        chunk: Some(SURFACE_TAG),
        bytes: surface_bad_name,
    },
    Invalid {
        name: "surface-same-entry",
        description: "The surface tree file with two entries of one program, both of kind 3 on \
                      the right copy.",
        reason: "malformed",
        chunk: Some(SURFACE_TAG),
        bytes: surface_same_entry,
    },
    Invalid {
        name: "volume-bad-name",
        description: "The volumes file with its blocker belonging to a program whose name has a \
                      space.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_bad_name,
    },
    Invalid {
        name: "volume-no-such-model",
        description: "The volumes file with its blocker belonging to node 9, which the scene does \
                      not have.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_no_such_model,
    },
    Invalid {
        name: "volume-no-such-mesh",
        description: "The volumes file with its blocker naming mesh 20, which the file does not \
                      have.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_no_such_mesh,
    },
    Invalid {
        name: "volume-shown",
        description: "The volumes file with its blocker naming the cut model's mesh, which a leaf \
                      shows: a volume never prints.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_shown,
    },
    Invalid {
        name: "volume-of-a-raft",
        description: "The volumes file with its blocker belonging to the plate, a leaf the role \
                      chunk names as a raft.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_of_a_raft,
    },
    Invalid {
        name: "volume-cut-without-uncut",
        description: "The volumes file without the model before the cut, though the model has a \
                      negative volume.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_cut_without_uncut,
    },
    Invalid {
        name: "volume-uncut-moved",
        description: "The volumes file with the model before the cut moved, though it is in the \
                      leaf's own space.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_uncut_moved,
    },
    Invalid {
        name: "volume-cuts-a-hollow",
        description: "The volumes file with a negative volume and a model before the cut given \
                      to the hollowed model.",
        reason: "malformed",
        chunk: Some(VOLUME_TAG),
        bytes: volume_cuts_a_hollow,
    },
];

/// A file taken apart field by field, to be damaged on purpose.
struct RawFile {
    magic: [u8; 8],
    version: u16,
    chunks: Vec<RawChunk>,
}

/// A chunk as stored: its header fields and stored bytes. The stored length
/// is that of `stored`.
struct RawChunk {
    tag: ChunkTag,
    version: u16,
    raw_len: u64,
    crc: u32,
    stored: Vec<u8>,
}

impl RawFile {
    /// The valid triangle file, taken apart: a scene chunk, then a mesh
    /// chunk.
    fn triangle() -> Self {
        let bytes = write_file(&triangle(), Vec::new()).expect("the triangle writes");
        Self::parse(&bytes)
    }

    fn parse(bytes: &[u8]) -> Self {
        let (header, mut rest) = bytes.split_at(10);
        let mut chunks = Vec::new();
        while !rest.is_empty() {
            let (head, tail) = rest.split_at(26);
            let stored_len = u64::from_le_bytes(head[14..22].try_into().unwrap());
            let (stored, tail) = tail.split_at(usize::try_from(stored_len).unwrap());
            chunks.push(RawChunk {
                tag: ChunkTag(head[..4].try_into().unwrap()),
                version: u16::from_le_bytes(head[4..6].try_into().unwrap()),
                raw_len: u64::from_le_bytes(head[6..14].try_into().unwrap()),
                crc: u32::from_le_bytes(head[22..].try_into().unwrap()),
                stored: stored.to_vec(),
            });
            rest = tail;
        }
        Self {
            magic: header[..8].try_into().unwrap(),
            version: u16::from_le_bytes(header[8..].try_into().unwrap()),
            chunks,
        }
    }

    fn chunk(&mut self, tag: ChunkTag) -> &mut RawChunk {
        let chunk = self.chunks.iter_mut().find(|chunk| chunk.tag == tag);
        chunk.expect("the file has the chunk")
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = self.magic.to_vec();
        out.extend(self.version.to_le_bytes());
        for chunk in &self.chunks {
            out.extend(chunk.tag.0);
            out.extend(chunk.version.to_le_bytes());
            out.extend(chunk.raw_len.to_le_bytes());
            out.extend((chunk.stored.len() as u64).to_le_bytes());
            out.extend(chunk.crc.to_le_bytes());
            out.extend(&chunk.stored);
        }
        out
    }
}

fn wrong_magic() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.magic[..5].copy_from_slice(b"bread");
    file.bytes()
}

fn text_mode_magic() -> Vec<u8> {
    let bytes = RawFile::triangle().bytes();
    let mut out = Vec::with_capacity(bytes.len());
    for (i, &byte) in bytes.iter().enumerate() {
        if !(byte == b'\r' && bytes.get(i + 1) == Some(&b'\n')) {
            out.push(byte);
        }
    }
    out
}

fn newer_container() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.version = 2;
    file.bytes()
}

fn container_version_0() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.version = 0;
    file.bytes()
}

fn cut_short() -> Vec<u8> {
    let mut bytes = RawFile::triangle().bytes();
    bytes.pop();
    bytes
}

fn crc_mismatch() -> Vec<u8> {
    let mut file = RawFile::triangle();
    let stored = &mut file.chunk(MESH_TAG).stored;
    *stored.last_mut().expect("the chunk stores bytes") ^= 1;
    file.bytes()
}

fn wrong_raw_length() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.chunk(SCENE_TAG).raw_len += 1;
    file.bytes()
}

fn two_frames() -> Vec<u8> {
    let mut file = RawFile::triangle();
    let chunk = file.chunk(SCENE_TAG);
    let payload = zstd::decode_all(chunk.stored.as_slice()).expect("the scene decompresses");
    let (first, second) = payload.split_at(payload.len() / 2);
    chunk.stored = [first, second]
        .iter()
        .flat_map(|half| zstd::bulk::compress(half, 3).expect("a half compresses"))
        .collect();
    chunk.crc = crc32fast::hash(&chunk.stored);
    file.bytes()
}

fn huge_raw_length() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.chunk(MESH_TAG).raw_len = 1 << 63;
    file.bytes()
}

fn newer_chunk() -> Vec<u8> {
    let mut file = RawFile::triangle();
    file.chunk(MESH_TAG).version = 3;
    file.bytes()
}

/// A chunk to write as it is: its tag, version and payload.
type Payload = (ChunkTag, u16, Vec<u8>);

/// The chunks of the valid triangle file: a scene chunk, then a mesh chunk.
fn triangle_payloads() -> Vec<Payload> {
    let bytes = write_file(&triangle(), Vec::new()).expect("the triangle writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        chunks.push((chunk.tag, chunk.version, chunk.payload));
    }
    chunks
}

/// A file of `chunks`, each written as it is.
fn file_of(chunks: &[Payload]) -> Vec<u8> {
    let mut writer = BreadWriter::new(Vec::new()).expect("the header writes");
    for (tag, version, payload) in chunks {
        writer
            .chunk(*tag, *version, payload)
            .expect("the chunk writes");
    }
    writer.finish().expect("the file ends")
}

/// The parts of a version 2 mesh payload without metadata (`SPEC.md`,
/// section 6.6): after the metadata flag, the counts and the coding bytes.
fn mesh_parts(payload: &[u8]) -> Vec<&[u8]> {
    assert_eq!(payload[0], 0, "the mesh has no metadata");
    let mut rest = &payload[11..];
    let mut parts = Vec::new();
    while !rest.is_empty() {
        let (len, tail) = rest.split_at(4);
        let len = usize::try_from(u32::from_le_bytes(len.try_into().unwrap())).unwrap();
        let (part, tail) = tail.split_at(len);
        parts.push(part);
        rest = tail;
    }
    parts
}

/// A version 2 mesh payload without metadata, from its counts, coding bytes
/// and parts.
fn mesh_payload(vertices: u32, triangles: u32, codings: [u8; 2], parts: &[&[u8]]) -> Vec<u8> {
    let mut payload = vec![0];
    payload.extend(vertices.to_le_bytes());
    payload.extend(triangles.to_le_bytes());
    payload.extend(codings);
    for part in parts {
        payload.extend(u32::try_from(part.len()).unwrap().to_le_bytes());
        payload.extend(*part);
    }
    payload
}

const IN_ORDER_MESHOPT: MeshCoding = MeshCoding {
    connectivity: Connectivity::InOrder,
    vertices: VertexCoding::Meshopt,
};

/// The vertices of the triangle with the triangles of a mesh of 4 vertices,
/// whose triangle names the fourth one.
fn no_such_vertex() -> Vec<u8> {
    let mut chunks = triangle_payloads();
    let four = Mesh {
        meta: None,
        vertices: vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
            [0.0, 0.0, 10.0],
        ],
        triangles: vec![[0, 1, 3]],
    };
    let four = encode_mesh_v2_with(&four, IN_ORDER_MESHOPT).expect("the mesh encodes");
    let three = encode_mesh_v2_with(&triangle().scene.meshes[0], IN_ORDER_MESHOPT)
        .expect("the triangle encodes");
    let (four, three) = (mesh_parts(&four), mesh_parts(&three));
    chunks[1].2 = mesh_payload(3, 1, [0, 0], &[four[0], four[1], three[2]]);
    file_of(&chunks)
}

/// The triangle file with its mesh written in `coding`, its parts passed
/// through `edit` with the counts and coding bytes.
fn triangle_mesh_edited(
    coding: MeshCoding,
    edit: impl FnOnce(&mut u32, &mut [u8; 2], &mut Vec<Vec<u8>>),
) -> Vec<u8> {
    let mut chunks = triangle_payloads();
    let mesh = Mesh {
        meta: None,
        ..triangle().scene.meshes[0].clone()
    };
    let payload = encode_mesh_v2_with(&mesh, coding).expect("the triangle encodes");
    let mut parts: Vec<Vec<u8>> = mesh_parts(&payload)
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect();
    let mut vertices = 3;
    let mut codings = [payload[9], payload[10]];
    edit(&mut vertices, &mut codings, &mut parts);
    let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    chunks[1].2 = mesh_payload(vertices, 1, codings, &parts);
    file_of(&chunks)
}

const IN_ORDER_RANS: MeshCoding = MeshCoding {
    connectivity: Connectivity::InOrder,
    vertices: VertexCoding::Rans,
};

fn mesh_unknown_coding() -> Vec<u8> {
    triangle_mesh_edited(IN_ORDER_MESHOPT, |_, codings, _| codings[1] = 3)
}

fn mesh_corner_3() -> Vec<u8> {
    triangle_mesh_edited(IN_ORDER_MESHOPT, |_, _, parts| parts[1] = vec![0b11])
}

fn mesh_rans_cut() -> Vec<u8> {
    triangle_mesh_edited(IN_ORDER_RANS, |_, _, parts| {
        // The parts: index buffer, corners, tables, stream, raw bits.
        parts[3].pop();
    })
}

fn mesh_rans_too_many_vertices() -> Vec<u8> {
    triangle_mesh_edited(IN_ORDER_RANS, |vertices, _, _| *vertices = 4)
}

/// Two triangles sharing an edge, in connectivity B, with a permutation of
/// two 1-bit values, both 0.
fn mesh_repeated_permutation() -> Vec<u8> {
    let mut chunks = triangle_payloads();
    let pair = Mesh {
        meta: None,
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [2, 1, 3]],
    };
    let coding = MeshCoding {
        connectivity: Connectivity::Reordered,
        vertices: VertexCoding::Meshopt,
    };
    let payload = encode_mesh_v2_with(&pair, coding).expect("the pair encodes");
    let parts = mesh_parts(&payload);
    chunks[1].2 = mesh_payload(4, 2, [1, 0], &[parts[0], &[0], parts[2], parts[3]]);
    // The scene shows one mesh, which is now the pair.
    file_of(&chunks)
}

/// Each mesh case stores its mesh in the chunk version and codings its name
/// says.
#[test]
fn the_mesh_cases_use_their_codings() {
    for case in CASES {
        let expected: Option<(u16, Option<[u8; 2]>)> = match case.meshes {
            Writing::Auto | Writing::SurfaceVersion1 => None,
            Writing::Version1 => Some((1, None)),
            Writing::Version2(connectivity, vertices) => Some((
                2,
                Some([
                    match connectivity {
                        Connectivity::InOrder => 0,
                        Connectivity::Reordered => 1,
                    },
                    match vertices {
                        VertexCoding::Meshopt => 0,
                        VertexCoding::Rans => 1,
                        VertexCoding::Planes => 2,
                    },
                ]),
            )),
        };
        let Some((version, codings)) = expected else {
            continue;
        };
        let bytes = std::fs::read(valid_dir().join(format!("{}.bread", case.name)))
            .expect("the file exists");
        let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
        while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
            if chunk.tag != MESH_TAG {
                continue;
            }
            assert_eq!(chunk.version, version, "{}", case.name);
            if let Some(codings) = codings {
                let at = meta_end(&chunk.payload) + 8;
                assert_eq!(chunk.payload[at..at + 2], codings, "{}", case.name);
            }
        }
    }
}

/// Where the metadata of a mesh payload ends.
fn meta_end(payload: &[u8]) -> usize {
    let text_end = |at: usize| -> usize {
        if payload[at] == 0 {
            at + 1
        } else {
            let len = u32::from_le_bytes(payload[at + 1..at + 5].try_into().unwrap());
            at + 5 + usize::try_from(len).unwrap()
        }
    };
    if payload[0] == 0 {
        1
    } else {
        text_end(text_end(1))
    }
}

/// The triangle's scene, written by hand with its leaf naming mesh 1.
fn no_such_mesh() -> Vec<u8> {
    let mut chunks = triangle_payloads();
    let mut scene = vec![0]; // no metadata
    scene.extend(1u32.to_le_bytes()); // one mesh chunk
    scene.extend(0u32.to_le_bytes()); // no mesh resources
    scene.extend(1u32.to_le_bytes()); // one record:
    scene.extend([1, 0, 0]); // a leaf, no metadata, no transform,
    scene.extend(1u32.to_le_bytes()); // showing mesh 1
    scene.extend(1u32.to_le_bytes()); // one root:
    scene.extend(0u32.to_le_bytes()); // node 0
    chunks[0].2 = scene;
    file_of(&chunks)
}

fn two_scenes() -> Vec<u8> {
    let mut chunks = triangle_payloads();
    chunks.insert(1, chunks[0].clone());
    file_of(&chunks)
}

fn huge_vertex_count() -> Vec<u8> {
    let mut chunks = triangle_payloads();
    chunks[1].2[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
    file_of(&chunks)
}

/// The roles file with its role payload replaced by `entries`, each a leaf
/// and a role.
fn roles_with(entries: &[(u32, u8)]) -> Vec<u8> {
    let bytes = write_file(&roles(), Vec::new()).expect("the roles case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        let mut payload = chunk.payload;
        if chunk.tag == ROLE_TAG {
            payload = (entries.len() as u32).to_le_bytes().to_vec();
            for &(leaf, role) in entries {
                payload.extend(leaf.to_le_bytes());
                payload.push(role);
            }
        }
        chunks.push((chunk.tag, chunk.version, payload));
    }
    file_of(&chunks)
}

/// The program data file with its program data chunk replaced by `entries`:
/// a program name, a subject, a document version and a document each.
fn program_data_with(entries: &[(&str, u32, u32, &str)]) -> Vec<u8> {
    let bytes = write_file(&program_data(), Vec::new()).expect("the program data case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        let mut payload = chunk.payload;
        if chunk.tag == PROGRAM_TAG {
            payload = (entries.len() as u32).to_le_bytes().to_vec();
            for &(program, subject, version, document) in entries {
                payload.extend((program.len() as u32).to_le_bytes());
                payload.extend(program.as_bytes());
                payload.extend(subject.to_le_bytes());
                payload.extend(version.to_le_bytes());
                payload.extend((document.len() as u32).to_le_bytes());
                payload.extend(document.as_bytes());
            }
        }
        chunks.push((chunk.tag, chunk.version, payload));
    }
    file_of(&chunks)
}

fn program_no_such_node() -> Vec<u8> {
    program_data_with(&[
        ("example-slicer", u32::MAX, 1, "layer_height_mm = 0.2\n"),
        ("example-slicer", 3, 1, "supports = false\n"),
    ])
}

fn program_same_subject() -> Vec<u8> {
    program_data_with(&[
        ("example-slicer", 2, 1, "supports = \"tree\"\n"),
        ("example-slicer", 2, 1, "supports = false\n"),
    ])
}

fn program_bad_name() -> Vec<u8> {
    program_data_with(&[("Example-slicer", u32::MAX, 1, "layer_height_mm = 0.2\n")])
}

fn two_metadata_chunks() -> Vec<u8> {
    let bytes = write_file(&metadata(), Vec::new()).expect("the metadata case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        if chunk.tag == METADATA_TAG {
            chunks.push((chunk.tag, chunk.version, chunk.payload.clone()));
        }
        chunks.push((chunk.tag, chunk.version, chunk.payload));
    }
    file_of(&chunks)
}

fn role_no_such_leaf() -> Vec<u8> {
    roles_with(&[(2, ROLE_SUPPORTS), (9, ROLE_RAFT)])
}

fn role_same_leaf() -> Vec<u8> {
    roles_with(&[(2, ROLE_SUPPORTS), (2, ROLE_RAFT)])
}

fn role_raft_on_supports() -> Vec<u8> {
    roles_with(&[(2, ROLE_SUPPORTS), (1, ROLE_RAFT)])
}

fn role_on_a_model() -> Vec<u8> {
    roles_with(&[(2, ROLE_SUPPORTS), (0, ROLE_RAFT)])
}

/// The surface tree file with its surface paint payload replaced by
/// `entries`, laid out by hand, so that it can break the rules a writer
/// keeps.
fn surface_with(entries: &[SurfaceEntry]) -> Vec<u8> {
    let bytes = write_file(&surface_tree(), Vec::new()).expect("the surface tree case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        let mut payload = chunk.payload;
        if chunk.tag == SURFACE_TAG {
            payload = (entries.len() as u32).to_le_bytes().to_vec();
            for entry in entries {
                let program = entry.program.as_deref().unwrap_or_default();
                payload.extend((program.len() as u32).to_le_bytes());
                payload.extend(program.as_bytes());
                payload.extend((entry.leaf as u32).to_le_bytes());
                payload.push(entry.kind);
                payload.extend(entry.version.to_le_bytes());
                payload.extend((entry.document.len() as u32).to_le_bytes());
                payload.extend(&entry.document);
            }
        }
        chunks.push((chunk.tag, chunk.version, payload));
    }
    file_of(&chunks)
}

fn surface_bad_name() -> Vec<u8> {
    let mut entries = surface_tree().surface;
    entries[0].program = Some("Example-slicer".into());
    surface_with(&entries)
}

fn surface_same_entry() -> Vec<u8> {
    let mut entries = surface_tree().surface;
    let again = entries.last().cloned().expect("the case has paint");
    entries.push(again);
    surface_with(&entries)
}

/// The volumes file with its volume payload replaced by `entries`, laid out
/// by hand, so that it can break the rules a writer keeps.
fn volumes_with(entries: &[VolumeEntry]) -> Vec<u8> {
    let bytes = write_file(&volumes(), Vec::new()).expect("the volumes case writes");
    let mut reader = BreadReader::new(bytes.as_slice()).expect("the header reads");
    let mut chunks = Vec::new();
    while let Some(chunk) = reader.next_chunk().expect("the chunk reads") {
        let mut payload = chunk.payload;
        if chunk.tag == VOLUME_TAG {
            payload = (entries.len() as u32).to_le_bytes().to_vec();
            for entry in entries {
                payload.extend((entry.model as u32).to_le_bytes());
                payload.push(entry.kind);
                payload.extend((entry.mesh as u32).to_le_bytes());
                match &entry.name {
                    None => payload.push(0),
                    Some(name) => {
                        payload.push(1);
                        payload.extend((name.len() as u32).to_le_bytes());
                        payload.extend(name.as_bytes());
                    }
                }
                match &entry.transform {
                    None => payload.push(0),
                    Some(transform) => {
                        payload.push(1);
                        let values = transform.linear.as_flattened().iter();
                        for value in values.chain(&transform.translation) {
                            payload.extend(value.to_le_bytes());
                        }
                    }
                }
                payload.extend((entry.program.len() as u32).to_le_bytes());
                payload.extend(entry.program.as_bytes());
                payload.extend(entry.version.to_le_bytes());
                payload.extend((entry.document.len() as u32).to_le_bytes());
                payload.extend(&entry.document);
            }
        }
        chunks.push((chunk.tag, chunk.version, payload));
    }
    file_of(&chunks)
}

/// The volumes file's entries with the blocker, the second, changed.
fn volumes_with_blocker(edit: impl FnOnce(&mut VolumeEntry)) -> Vec<u8> {
    let mut entries = volume_entries();
    edit(&mut entries[1]);
    volumes_with(&entries)
}

fn volume_no_such_model() -> Vec<u8> {
    volumes_with_blocker(|blocker| blocker.model = 9)
}

fn volume_bad_name() -> Vec<u8> {
    volumes_with_blocker(|blocker| blocker.program = "example slicer".into())
}

fn volume_no_such_mesh() -> Vec<u8> {
    volumes_with_blocker(|blocker| blocker.mesh = 20)
}

fn volume_shown() -> Vec<u8> {
    volumes_with_blocker(|blocker| blocker.mesh = 0)
}

fn volume_of_a_raft() -> Vec<u8> {
    volumes_with_blocker(|blocker| blocker.model = 1)
}

fn volume_cut_without_uncut() -> Vec<u8> {
    let mut entries = volume_entries();
    entries.retain(|entry| entry.kind != VOLUME_UNCUT);
    volumes_with(&entries)
}

fn volume_uncut_moved() -> Vec<u8> {
    let mut entries = volume_entries();
    for entry in &mut entries {
        if entry.kind == VOLUME_UNCUT {
            entry.transform = moved([0.0, 0.0, 1.0]);
        }
    }
    volumes_with(&entries)
}

fn volume_cuts_a_hollow() -> Vec<u8> {
    let mut entries = volume_entries();
    entries.push(volume(2, VOLUME_NEGATIVE, 5, None));
    entries.push(volume(2, VOLUME_UNCUT, 8, None));
    volumes_with(&entries)
}

/// The reason code of `err`, and the chunk it is about, as the README names
/// them.
fn reason(err: &ReadFileError) -> (&'static str, Option<ChunkTag>) {
    match err {
        ReadFileError::File(ReadBreadError::NotBread) => ("not-bread", None),
        ReadFileError::File(ReadBreadError::UnsupportedVersion(_)) => ("version", None),
        ReadFileError::File(ReadBreadError::Truncated) => ("cut-short", None),
        ReadFileError::File(ReadBreadError::Corrupt(tag)) => ("crc", Some(*tag)),
        ReadFileError::File(ReadBreadError::BadPayload(tag)) => ("bad-payload", Some(*tag)),
        ReadFileError::ChunkVersion { tag, .. } => ("version", Some(*tag)),
        ReadFileError::ChunkCount { tag, .. } => ("chunk-count", Some(*tag)),
        ReadFileError::Mesh(DecodeMeshError::Malformed) => ("malformed", Some(MESH_TAG)),
        ReadFileError::Mesh(DecodeMeshError::VertexOutOfRange) => {
            ("no-such-vertex", Some(MESH_TAG))
        }
        ReadFileError::Scene(DecodeSceneError::Malformed) => ("malformed", Some(SCENE_TAG)),
        ReadFileError::Roles(_) | ReadFileError::RoleConflict { .. } => {
            ("malformed", Some(ROLE_TAG))
        }
        ReadFileError::Volumes(_) | ReadFileError::VolumeConflict { .. } => {
            ("malformed", Some(VOLUME_TAG))
        }
        ReadFileError::ProgramData(_) => ("malformed", Some(PROGRAM_TAG)),
        ReadFileError::Surface(_) => ("malformed", Some(SURFACE_TAG)),
        other => panic!("no conformance file expects this error: {other}"),
    }
}

/// The JSON that gives the reason of an invalid case.
fn describe_invalid(case: &Invalid) -> String {
    let json = Json::Object(vec![
        ("description", Json::text(case.description)),
        ("reason", Json::text(case.reason)),
        (
            "chunk",
            Json::or_null(case.chunk, |tag| Json::Text(tag.to_string())),
        ),
    ]);
    let mut out = String::new();
    json.write(&mut out, 0);
    out.push('\n');
    out
}

fn invalid_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/invalid")
}

#[test]
fn the_invalid_files_match_their_cases() {
    let dir = invalid_dir();
    for case in INVALID {
        let stored = std::fs::read(dir.join(format!("{}.bread", case.name)))
            .unwrap_or_else(|err| panic!("{}.bread: {err}", case.name));
        assert!(
            stored == (case.bytes)(),
            "{}.bread is not what the case writes",
            case.name
        );

        let Err(err) = read_file(stored.as_slice()) else {
            panic!("{}.bread is read", case.name);
        };
        assert_eq!(
            reason(&err),
            (case.reason, case.chunk),
            "{}.bread is refused as: {err}",
            case.name
        );

        let json = std::fs::read_to_string(dir.join(format!("{}.json", case.name)))
            .unwrap_or_else(|err| panic!("{}.json: {err}", case.name));
        assert_eq!(json, describe_invalid(case), "{}.json", case.name);
    }
}

/// The names of the files in `dir`, sorted.
fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the folder reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .map(|name| name.into_string().expect("the name is UTF-8"))
        .collect();
    names.sort();
    names
}

/// `name.bread` and `name.json` for each name, sorted.
fn case_files<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut files: Vec<String> = names
        .flat_map(|name| [format!("{name}.bread"), format!("{name}.json")])
        .collect();
    files.sort();
    files
}

/// A description is one sentence, with single spaces: a line of it broken
/// without a trailing `\` would carry the next line's indentation.
#[test]
fn descriptions_have_single_spaces() {
    let valid = CASES.iter().map(|case| (case.name, case.description));
    let invalid = INVALID.iter().map(|case| (case.name, case.description));
    for (name, description) in valid.chain(invalid) {
        assert!(
            !description.contains("  ") && description.trim() == description,
            "{name}: {description:?}"
        );
    }
}

#[test]
fn every_file_has_a_case() {
    assert_eq!(
        file_names(&valid_dir()),
        case_files(CASES.iter().map(|case| case.name))
    );
    assert_eq!(
        file_names(&invalid_dir()),
        case_files(INVALID.iter().map(|case| case.name))
    );
}

#[test]
#[ignore = "rewrites the conformance files"]
fn regenerate() {
    let dir = valid_dir();
    std::fs::create_dir_all(&dir).expect("the folder is made");
    for case in CASES {
        let (bytes, json) = generate(case);
        std::fs::write(dir.join(format!("{}.bread", case.name)), bytes).expect("the file writes");
        std::fs::write(dir.join(format!("{}.json", case.name)), json).expect("the JSON writes");
    }

    let dir = invalid_dir();
    std::fs::create_dir_all(&dir).expect("the folder is made");
    for case in INVALID {
        let bytes = (case.bytes)();
        let json = describe_invalid(case);
        std::fs::write(dir.join(format!("{}.bread", case.name)), bytes).expect("the file writes");
        std::fs::write(dir.join(format!("{}.json", case.name)), json).expect("the JSON writes");
    }
}
