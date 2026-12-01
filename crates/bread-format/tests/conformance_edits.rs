/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

//! The edit conformance files in `conformance/edits/` at the root of the
//! repository (see the README there): for each case, a folder with
//! `original.bread`, `edited.bread`, an edit of it, and `case.json`, which
//! says who made the edit, whether `SPEC.md` section 7.4 allows it, and if
//! not, the rule it breaks.
//!
//! `the_edit_files_match_their_cases` checks that the stored files are what
//! the cases write, that `case.json` is what they say, and that the crate's
//! `check_edit` agrees. After a change on purpose, the files are made again
//! with:
//!
//! ```text
//! cargo test -p bread-format --test conformance_edits -- --ignored
//! ```

use std::path::PathBuf;

use bread_format::{
    BREADSLICER, BreadFile, Chunk, ChunkTag, Editor, HollowEntry, Mesh, Meta, Node, NodeKind,
    ProgramEntry, Scene, SupportEntry, SurfaceEntry, Transform, VOLUME_SUPPORT_ENFORCER,
    VolumeEntry, check_edit, read_file, write_file,
};

/// An edit: its folder's name, what it does, who made it, the edit itself,
/// and the rule it breaks, or `None` when 7.4 allows it.
struct Case {
    name: &'static str,
    description: &'static str,
    editor: Editor<'static>,
    edit: fn(&mut BreadFile),
    rule: Option<&'static str>,
}

const NUDL: Editor<'static> = Editor::Program("nudl");
const SLICER: Editor<'static> = Editor::Program(BREADSLICER);

const CASES: &[Case] = &[
    Case {
        name: "mesh-repair",
        description: "A mesh repair turns the model's triangle that faced the wrong way, and \
                      draws a new thumbnail.",
        editor: Editor::MeshRepair,
        edit: |file| {
            file.scene.meshes[0].triangles[11] = CUBE_TRIANGLES[11];
            file.thumbnail = Some(b"\x89PNG\r\n\x1a\nthe repaired model".to_vec());
        },
        rule: None,
    },
    Case {
        name: "mesh-repair-moves-a-node",
        description: "A mesh repair also moves the model's leaf.",
        editor: Editor::MeshRepair,
        edit: |file| file.scene.nodes[0].transform = None,
        rule: Some("A mesh repair keeps the scene as it was read."),
    },
    Case {
        name: "mesh-repair-adds-a-mesh",
        description: "A mesh repair splits a loose part off the model into a mesh of its own.",
        editor: Editor::MeshRepair,
        edit: |file| {
            let mut part = file.scene.meshes[0].clone();
            part.triangles.truncate(2);
            file.scene.meshes.push(part);
        },
        rule: Some(
            "A mesh repair works on each mesh alone, and does not join, split, add or remove \
             meshes.",
        ),
    },
    Case {
        name: "mesh-repair-changes-supports",
        description: "A mesh repair changes one byte of the supports document.",
        editor: Editor::MeshRepair,
        edit: |file| file.supports[0].document[0] ^= 1,
        rule: Some(
            "A mesh repair changes only the meshes that leaves show and the thumbnail, and keeps \
             every other chunk as it was read.",
        ),
    },
    Case {
        name: "mesh-repair-changes-an-original",
        description: "A mesh repair also repairs the original of the hollow, a mesh no leaf \
                      shows.",
        editor: Editor::MeshRepair,
        edit: |file| file.scene.meshes[2].triangles[11] = CUBE_TRIANGLES[11],
        rule: Some(
            "A mesh repair changes only the meshes that leaves show: the original of a hollow \
             belongs to the program that hollowed the model.",
        ),
    },
    Case {
        name: "mesh-repair-drops-a-chunk",
        description: "A mesh repair drops the private chunk it does not know.",
        editor: Editor::MeshRepair,
        edit: |file| file.other_chunks.clear(),
        rule: Some("A mesh repair keeps every other chunk as it was read."),
    },
    Case {
        name: "program-changes-its-own",
        description: "nudl changes its settings for the whole file and repaints its support \
                      paint.",
        editor: NUDL,
        edit: |file| {
            file.program_data[0].document = b"[print] layer = 0.12".to_vec();
            file.surface[1].document = b"nudl's paint, repainted".to_vec();
        },
        rule: None,
    },
    Case {
        name: "program-changes-what-is-shared",
        description: "nudl moves the model's leaf and gives the file a title.",
        editor: NUDL,
        edit: |file| {
            file.scene.nodes[0].transform = None;
            file.metadata = vec![bread_format::MetadataEntry::text(None, "title", "A cube")];
        },
        rule: None,
    },
    Case {
        name: "program-changes-others-paint",
        description: "nudl changes the paint Breadslicer made.",
        editor: NUDL,
        edit: |file| file.surface[0].document = b"breadslicer's paint, changed".to_vec(),
        rule: Some("A program does not change or drop paint that another program owns."),
    },
    Case {
        name: "program-changes-others-volume",
        description: "Breadslicer renames the support enforcer nudl made.",
        editor: SLICER,
        edit: |file| file.volumes[0].name = Some("renamed".into()),
        rule: Some("A program does not change or drop a volume that another program owns."),
    },
    Case {
        name: "program-changes-others-data",
        description: "Breadslicer drops nudl's settings for the whole file.",
        editor: SLICER,
        edit: |file| file.program_data.clear(),
        rule: Some(
            "A program does not change or drop program data entries that another program owns.",
        ),
    },
    Case {
        name: "program-changes-supports",
        description: "nudl changes the supports document, which belongs to Breadslicer.",
        editor: NUDL,
        edit: |file| file.supports[0].document[0] ^= 1,
        rule: Some(
            "A program does not change the project settings, the supports, the hollows or the \
             support preview unless it is Breadslicer, which owns them.",
        ),
    },
    Case {
        name: "program-drops-a-chunk",
        description: "nudl drops the private chunk it does not know, without removing or \
                      renumbering any node or mesh.",
        editor: NUDL,
        edit: |file| file.other_chunks.clear(),
        rule: Some(
            "A program drops a chunk it does not know only when it removes or renumbers nodes \
             or meshes.",
        ),
    },
];

/// A unit cube's triangles, wound outward.
const CUBE_TRIANGLES: [[u32; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2],
    [4, 5, 6],
    [4, 6, 7],
    [0, 1, 5],
    [0, 5, 4],
    [1, 2, 6],
    [1, 6, 5],
    [2, 3, 7],
    [2, 7, 6],
    [3, 0, 4],
    [3, 4, 7],
];

/// A unit cube whose last triangle faces the wrong way, as a repair finds
/// it.
fn cube(name: &str) -> Mesh {
    let mut triangles = CUBE_TRIANGLES.to_vec();
    triangles[11] = [3, 7, 4];
    Mesh {
        meta: Some(Meta {
            name: Some(name.into()),
            comment: None,
        }),
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        triangles,
    }
}

fn leaf(name: &str, transform: Option<Transform>, mesh: usize) -> Node {
    Node {
        meta: Some(Meta {
            name: Some(name.into()),
            comment: None,
        }),
        transform,
        kind: NodeKind::Leaf { mesh },
    }
}

/// The file every case edits: a hollowed model with supports, paint of
/// Breadslicer and of nudl, a support enforcer and settings of nudl, a
/// thumbnail and a private chunk.
///
/// Mesh 0 is the model, shown by leaf 0; mesh 1 is the supports' empty mesh,
/// shown by leaf 1; mesh 2 is the hollow's original and mesh 3 the
/// enforcer's, which no leaf shows.
fn original() -> BreadFile {
    let empty = Mesh {
        meta: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    let lifted = Some(Transform {
        linear: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: [0.0, 0.0, 5.0],
    });
    BreadFile {
        scene: Scene {
            meshes: vec![cube("model"), empty, cube("original"), cube("enforcer")],
            nodes: vec![leaf("model", lifted, 0), leaf("supports", None, 1)],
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
        thumbnail: Some(b"\x89PNG\r\n\x1a\nthe model".to_vec()),
        surface: vec![
            SurfaceEntry {
                program: Some(BREADSLICER.into()),
                leaf: 0,
                kind: 0,
                version: 1,
                document: b"breadslicer's paint".to_vec(),
            },
            SurfaceEntry {
                program: Some("nudl".into()),
                leaf: 0,
                kind: 3,
                version: 2,
                document: b"nudl's paint".to_vec(),
            },
        ],
        volumes: vec![VolumeEntry {
            model: 0,
            kind: VOLUME_SUPPORT_ENFORCER,
            mesh: 3,
            name: Some("under the chin".into()),
            transform: None,
            program: "nudl".into(),
            version: 0,
            document: Vec::new(),
        }],
        program_data: vec![ProgramEntry {
            program: "nudl".into(),
            node: None,
            version: 1,
            document: b"[print] layer = 0.2".to_vec(),
        }],
        other_chunks: vec![Chunk {
            tag: ChunkTag(*b"xmpl"),
            version: 1,
            payload: b"example: private data".to_vec(),
        }],
        ..BreadFile::default()
    }
}

fn edits_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/edits")
}

fn write(file: &BreadFile) -> Vec<u8> {
    write_file(file, Vec::new()).expect("the case writes")
}

fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn describe(case: &Case) -> String {
    let editor = match case.editor {
        Editor::Program(program) => format!("{{ \"program\": {} }}", text(program)),
        Editor::MeshRepair => "{ \"mesh_repair\": true }".to_string(),
    };
    let rule = case.rule.map_or_else(|| "null".to_string(), text);
    format!(
        "{{\n  \"description\": {},\n  \"editor\": {editor},\n  \"allowed\": {},\n  \"rule\": {rule}\n}}\n",
        text(case.description),
        case.rule.is_none(),
    )
}

fn generate(case: &Case) -> (Vec<u8>, Vec<u8>) {
    let original = original();
    let mut edited = original.clone();
    (case.edit)(&mut edited);
    (write(&original), write(&edited))
}

#[test]
fn the_edit_files_match_their_cases() {
    let dir = edits_dir();
    for case in CASES {
        let folder = dir.join(case.name);
        let read = |name: &str| {
            std::fs::read(folder.join(name))
                .unwrap_or_else(|err| panic!("{}/{name}: {err}", case.name))
        };
        let (original, edited) = generate(case);
        assert!(
            read("original.bread") == original,
            "{}/original.bread",
            case.name
        );
        assert!(read("edited.bread") == edited, "{}/edited.bread", case.name);
        assert_eq!(
            String::from_utf8(read("case.json")).expect("UTF-8"),
            describe(case),
            "{}/case.json",
            case.name
        );

        let original = read_file(original.as_slice()).expect("the original reads");
        let edited = read_file(edited.as_slice()).expect("the edit reads");
        let verdict = check_edit(&original, &edited, case.editor);
        assert_eq!(
            verdict.is_ok(),
            case.rule.is_none(),
            "{}: {verdict:?}",
            case.name
        );
    }
}

#[test]
fn every_folder_has_a_case() {
    let mut folders: Vec<String> = std::fs::read_dir(edits_dir())
        .expect("the folder reads")
        .map(|entry| entry.expect("the entry reads"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().into_string().expect("UTF-8"))
        .collect();
    folders.sort();
    let mut names: Vec<&str> = CASES.iter().map(|case| case.name).collect();
    names.sort_unstable();
    assert_eq!(folders, names);
}

#[test]
fn descriptions_and_rules_have_single_spaces() {
    for case in CASES {
        for s in [Some(case.description), case.rule].into_iter().flatten() {
            assert!(!s.contains("  ") && s.trim() == s, "{}: {s:?}", case.name);
        }
    }
}

#[test]
#[ignore = "rewrites the edit conformance files"]
fn regenerate() {
    for case in CASES {
        let folder = edits_dir().join(case.name);
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let (original, edited) = generate(case);
        std::fs::write(folder.join("original.bread"), original).expect("the file writes");
        std::fs::write(folder.join("edited.bread"), edited).expect("the file writes");
        std::fs::write(folder.join("case.json"), describe(case)).expect("the JSON writes");
    }
}
