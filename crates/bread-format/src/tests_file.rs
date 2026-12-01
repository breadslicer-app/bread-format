/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

use crate::app::{
    DecodeDocumentsError, EncodeDocumentsError, HOLLOWS_TAG, HOLLOWS_VERSION, HollowEntry,
    SETTINGS_TAG, SETTINGS_VERSION, SUPPORTS_TAG, SUPPORTS_VERSION, SupportEntry, encode_hollows,
};
use crate::container::{BreadReader, BreadWriter, Chunk, ChunkTag};
use crate::file::{
    BreadFile, ReadFileError, THUMBNAIL_TAG, THUMBNAIL_VERSION, WriteFileError, read_file,
    supported_version, write_file,
};
use crate::mesh::{DecodeMeshError, MESH_TAG, MESH_VERSION};
use crate::mesh_v2::{Connectivity, MeshCoding, VertexCoding, encode_mesh_v2_with};
use crate::metadata::{EncodeMetadataError, METADATA_TAG, METADATA_VERSION, MetadataEntry};
use crate::preview::{
    DecodePreviewsError, SUPPORT_PREVIEW_TAG, SUPPORT_PREVIEW_VERSION, SupportPreview,
};
use crate::program::{
    DecodeProgramDataError, EncodeProgramDataError, PROGRAM_TAG, PROGRAM_VERSION, ProgramEntry,
};
use crate::role::{
    DecodeRolesError, EncodeRolesError, ROLE_RAFT, ROLE_SUPPORTS, ROLE_TAG, ROLE_VERSION,
    RoleEntry, encode_roles,
};
use crate::scene::{DecodeSceneError, SCENE_TAG, SCENE_VERSION};
use crate::surface::{SURFACE_TAG, SURFACE_VERSION, SurfaceEntry};
use crate::tests_preview::preview;
use crate::tests_scene::scene;
use crate::tests_surface::paint;
use crate::tests_volume::{by_hand, volume, volume_scene};
use crate::volume::{
    DecodeVolumesError, VOLUME_MODIFIER, VOLUME_NEGATIVE, VOLUME_SUPPORT_BLOCKER,
    VOLUME_SUPPORT_ENFORCER, VOLUME_TAG, VOLUME_UNCUT, VOLUME_VERSION, VolumeEntry,
};

pub(crate) fn supports(model: usize, support: usize, text: &str) -> SupportEntry {
    SupportEntry {
        model,
        support,
        generator: "df".into(),
        version: 1,
        document: text.as_bytes().to_vec(),
    }
}

pub(crate) fn hollow(model: usize, original: usize, text: &str) -> HollowEntry {
    HollowEntry {
        model,
        original,
        generator: "df".into(),
        version: 1,
        document: text.as_bytes().to_vec(),
    }
}

/// The PNG signature and a few bytes that stand for the picture: the crate
/// never decodes it.
const THUMBNAIL: &[u8] = b"\x89PNG\r\n\x1a\nthe rest of a picture";

/// The test scene with a thumbnail and settings, and a hollowed model with
/// supports shown by the leaf with an empty mesh, their preview, paint, and
/// roles: the support leaf named as supports, as it may be, and a raft; a
/// title; and volumes: an enforcer and a modifier on the hollowed model, and
/// a negative volume on the first leaf, with the model before the cut.
pub(crate) fn file() -> BreadFile {
    BreadFile {
        scene: volume_scene(),
        settings: Some(b"version = 1\nprinter = \"example\"\n".to_vec()),
        supports: vec![supports(1, 2, "tips, trunks and rafts")],
        hollows: vec![hollow(1, 0, "settings and drains")],
        thumbnail: Some(THUMBNAIL.to_vec()),
        support_previews: vec![preview()],
        surface: vec![paint(0, 0), paint(1, 1), paint(1, 2)],
        roles: vec![role(2, ROLE_SUPPORTS), role(4, ROLE_RAFT)],
        metadata: vec![MetadataEntry::text(None, "title", "Two wolves")],
        volumes: file_volumes(),
        program_data: vec![
            program("caliper", Some(1), "measured = true"),
            program("nudl", None, "[print]"),
            program("nudl", Some(3), "supports = \"tree\""),
        ],
        other_chunks: Vec::new(),
    }
}

pub(crate) fn program(program: &str, node: Option<usize>, text: &str) -> ProgramEntry {
    ProgramEntry {
        program: program.into(),
        node,
        version: 1,
        document: text.as_bytes().to_vec(),
    }
}

pub(crate) fn chunk(tag: &[u8; 4], version: u16, payload: &[u8]) -> Chunk {
    Chunk {
        tag: ChunkTag(*tag),
        version,
        payload: payload.to_vec(),
    }
}

fn file_volumes() -> Vec<VolumeEntry> {
    vec![
        volume(0, VOLUME_NEGATIVE, 4),
        volume(0, VOLUME_UNCUT, 1),
        volume(1, VOLUME_SUPPORT_ENFORCER, 3),
        VolumeEntry {
            version: 1,
            document: b"infill = 40".to_vec(),
            ..volume(1, VOLUME_MODIFIER, 4)
        },
    ]
}

fn role(leaf: usize, role: u8) -> RoleEntry {
    RoleEntry { leaf, role }
}

fn write(file: &BreadFile) -> Vec<u8> {
    write_file(file, Vec::new()).unwrap()
}

fn tags(bytes: &[u8]) -> Vec<ChunkTag> {
    let mut reader = BreadReader::new(bytes).unwrap();
    let mut tags = Vec::new();
    while let Some(chunk) = reader.next_chunk().unwrap() {
        tags.push(chunk.tag);
    }
    tags
}

/// The file's chunks, rewritten through `edit`.
fn rewrite(
    bytes: &[u8],
    edit: impl Fn(ChunkTag, u16, Vec<u8>) -> Vec<(ChunkTag, u16, Vec<u8>)>,
) -> Vec<u8> {
    let mut reader = BreadReader::new(bytes).unwrap();
    let mut writer = BreadWriter::new(Vec::new()).unwrap();
    while let Some(chunk) = reader.next_chunk().unwrap() {
        for (tag, version, payload) in edit(chunk.tag, chunk.version, chunk.payload) {
            writer.chunk(tag, version, &payload).unwrap();
        }
    }
    writer.finish().unwrap()
}

/// The file without the chunks of `tag`.
fn without(bytes: &[u8], tag: ChunkTag) -> Vec<u8> {
    rewrite(bytes, |t, version, payload| {
        if t == tag {
            vec![]
        } else {
            vec![(t, version, payload)]
        }
    })
}

#[test]
fn a_file_comes_back_identical() {
    let file = file();
    let bytes = write(&file);
    let back = read_file(bytes.as_slice()).unwrap();
    assert_eq!(back, file);
    assert_eq!(write(&back), bytes);
}

#[test]
fn chunks_come_in_order() {
    assert_eq!(
        tags(&write(&file())),
        [
            THUMBNAIL_TAG,
            SCENE_TAG,
            METADATA_TAG,
            SETTINGS_TAG,
            SUPPORTS_TAG,
            HOLLOWS_TAG,
            PROGRAM_TAG,
            SURFACE_TAG,
            ROLE_TAG,
            VOLUME_TAG,
            MESH_TAG,
            MESH_TAG,
            MESH_TAG,
            MESH_TAG,
            MESH_TAG,
            SUPPORT_PREVIEW_TAG
        ]
    );
}

#[test]
fn a_file_without_application_data_has_no_application_chunks() {
    let file = BreadFile {
        scene: scene(),
        ..BreadFile::default()
    };
    let bytes = write(&file);
    assert_eq!(tags(&bytes), [SCENE_TAG, MESH_TAG, MESH_TAG, MESH_TAG]);
    assert_eq!(read_file(bytes.as_slice()).unwrap(), file);
}

#[test]
fn supported_versions_are_the_ones_written() {
    for (tag, version) in [
        (THUMBNAIL_TAG, THUMBNAIL_VERSION),
        (SCENE_TAG, SCENE_VERSION),
        (SETTINGS_TAG, SETTINGS_VERSION),
        (SUPPORTS_TAG, SUPPORTS_VERSION),
        (HOLLOWS_TAG, HOLLOWS_VERSION),
        (MESH_TAG, MESH_VERSION),
        (SUPPORT_PREVIEW_TAG, SUPPORT_PREVIEW_VERSION),
        (SURFACE_TAG, SURFACE_VERSION),
        (ROLE_TAG, ROLE_VERSION),
        (METADATA_TAG, METADATA_VERSION),
        (VOLUME_TAG, VOLUME_VERSION),
        (PROGRAM_TAG, PROGRAM_VERSION),
    ] {
        assert_eq!(supported_version(tag), Some(version), "{tag}");
    }
    assert_eq!(supported_version(ChunkTag(*b"ZZZZ")), None);
    assert_eq!(supported_version(ChunkTag(*b"xmpl")), None);
}

#[test]
fn unknown_chunks_are_carried_and_written_back_last() {
    let bytes = write(&file());
    let extended = rewrite(&bytes, |tag, version, payload| {
        if tag == SCENE_TAG {
            vec![
                (tag, version, payload),
                (ChunkTag(*b"NEW1"), 9, b"from a newer build".to_vec()),
                (ChunkTag(*b"priv"), 1, b"a program's own data".to_vec()),
            ]
        } else {
            vec![(tag, version, payload)]
        }
    });
    let back = read_file(extended.as_slice()).unwrap();
    let carried = vec![
        chunk(b"NEW1", 9, b"from a newer build"),
        chunk(b"priv", 1, b"a program's own data"),
    ];
    assert_eq!(
        back,
        BreadFile {
            other_chunks: carried.clone(),
            ..file()
        }
    );
    let written = write(&back);
    let mut expected = tags(&bytes);
    expected.extend([ChunkTag(*b"NEW1"), ChunkTag(*b"priv")]);
    assert_eq!(tags(&written), expected);
    assert_eq!(read_file(written.as_slice()).unwrap().other_chunks, carried);
}

#[test]
fn a_chunk_whose_tag_no_writer_may_write_is_skipped() {
    let bytes = write(&file());
    let extended = rewrite(&bytes, |tag, version, payload| {
        let mut chunks = vec![(tag, version, payload)];
        if tag == SCENE_TAG {
            for bad in [*b"1abc", *b"ab c", *b"\xffABC"] {
                chunks.push((ChunkTag(bad), 1, b"junk".to_vec()));
            }
        }
        chunks
    });
    assert_eq!(read_file(extended.as_slice()).unwrap(), file());
}

#[test]
fn other_chunks_a_writer_must_not_write_are_refused() {
    for tag in [*b"MESH", *b"PROG", *b"1abc", *b"ab c"] {
        let file = BreadFile {
            other_chunks: vec![chunk(&tag, 1, b"")],
            ..file()
        };
        assert!(
            matches!(
                write_file(&file, Vec::new()),
                Err(WriteFileError::OtherChunk { tag: t }) if t == ChunkTag(tag)
            ),
            "{}",
            ChunkTag(tag)
        );
    }
}

#[test]
fn a_newer_version_or_version_0_is_refused() {
    let bytes = write(&file());
    for (tag, supported) in [
        (THUMBNAIL_TAG, THUMBNAIL_VERSION),
        (SCENE_TAG, SCENE_VERSION),
        (SETTINGS_TAG, SETTINGS_VERSION),
        (SUPPORTS_TAG, SUPPORTS_VERSION),
        (HOLLOWS_TAG, HOLLOWS_VERSION),
        (MESH_TAG, MESH_VERSION),
        (SUPPORT_PREVIEW_TAG, SUPPORT_PREVIEW_VERSION),
        (SURFACE_TAG, SURFACE_VERSION),
        (ROLE_TAG, ROLE_VERSION),
        (METADATA_TAG, METADATA_VERSION),
        (PROGRAM_TAG, PROGRAM_VERSION),
    ] {
        for bad in [0, supported + 1] {
            let changed = rewrite(&bytes, |t, version, payload| {
                vec![(t, if t == tag { bad } else { version }, payload)]
            });
            assert!(
                matches!(
                    read_file(changed.as_slice()),
                    Err(ReadFileError::ChunkVersion { tag: t, version }) if t == tag && version == bad
                ),
                "{tag} at version {bad}"
            );
        }
    }
}

#[test]
fn draft_supports_and_hollows_are_skipped() {
    let file = file();
    // Version 1 entries named one leaf each, with no part.
    let draft = rewrite(&write(&file), |tag, version, payload| {
        if tag == SUPPORTS_TAG || tag == HOLLOWS_TAG {
            vec![(tag, 1, b"\x01\0\0\0\x02\0\0\0an older envelope".to_vec())]
        } else {
            vec![(tag, version, payload)]
        }
    });
    let back = read_file(draft.as_slice()).unwrap();
    assert_eq!(back.scene, file.scene);
    assert_eq!(back.settings, file.settings);
    assert!(back.supports.is_empty() && back.hollows.is_empty());
    // The previews of draft supports cannot be checked, so they go too.
    assert!(back.support_previews.is_empty());
    // A draft chunk still counts as the one supports chunk of the file.
    let doubled = rewrite(&write(&file), |tag, version, payload| {
        let mut chunks = vec![(tag, version, payload)];
        if tag == SUPPORTS_TAG {
            chunks.push((tag, 1, Vec::new()));
        }
        chunks
    });
    assert!(matches!(
        read_file(doubled.as_slice()),
        Err(ReadFileError::ChunkCount { tag, count: 2 }) if tag == SUPPORTS_TAG
    ));
}

#[test]
fn a_file_without_a_scene_is_refused() {
    let headless = without(&write(&file()), SCENE_TAG);
    assert!(matches!(
        read_file(headless.as_slice()),
        Err(ReadFileError::ChunkCount { tag, count: 0 }) if tag == SCENE_TAG
    ));
}

#[test]
fn two_of_a_chunk_that_comes_once_are_refused() {
    let bytes = write(&file());
    for tag in [
        THUMBNAIL_TAG,
        SCENE_TAG,
        SETTINGS_TAG,
        SUPPORTS_TAG,
        HOLLOWS_TAG,
        SUPPORT_PREVIEW_TAG,
    ] {
        let doubled = rewrite(&bytes, |t, version, payload| {
            vec![(t, version, payload); if t == tag { 2 } else { 1 }]
        });
        assert!(
            matches!(
                read_file(doubled.as_slice()),
                Err(ReadFileError::ChunkCount { tag: t, count: 2 }) if t == tag
            ),
            "{tag}"
        );
    }
}

#[test]
fn a_damaged_chunk_is_reported() {
    let bytes = write(&file());
    let cut = |tag| {
        rewrite(&bytes, |t, version, mut payload| {
            if t == tag {
                payload.pop();
            }
            vec![(t, version, payload)]
        })
    };
    assert!(matches!(
        read_file(cut(SUPPORTS_TAG).as_slice()),
        Err(ReadFileError::Supports(DecodeDocumentsError::Malformed))
    ));
    assert!(matches!(
        read_file(cut(HOLLOWS_TAG).as_slice()),
        Err(ReadFileError::Hollows(DecodeDocumentsError::Malformed))
    ));
    assert!(matches!(
        read_file(cut(SUPPORT_PREVIEW_TAG).as_slice()),
        Err(ReadFileError::Previews(DecodePreviewsError::Malformed))
    ));
    assert!(matches!(
        read_file(cut(MESH_TAG).as_slice()),
        Err(ReadFileError::Mesh(DecodeMeshError::Malformed))
    ));
    assert!(matches!(
        read_file(without(&bytes, MESH_TAG).as_slice()),
        Err(ReadFileError::Scene(DecodeSceneError::MeshCount {
            named: 5,
            found: 0
        }))
    ));
}

#[test]
fn a_thumbnail_is_carried_without_being_read() {
    // Section 8.2: what the thumbnail holds never makes a file unreadable.
    for picture in [&b""[..], b"not a PNG at all"] {
        let mut file = file();
        file.thumbnail = Some(picture.to_vec());
        let bytes = write(&file);
        assert_eq!(read_file(bytes.as_slice()).unwrap(), file);
    }
    // Without one, the file has no thumbnail chunk and reads the same.
    let bytes = without(&write(&file()), THUMBNAIL_TAG);
    assert_eq!(tags(&bytes)[0], SCENE_TAG);
    let back = read_file(bytes.as_slice()).unwrap();
    assert_eq!(back.thumbnail, None);
    assert_eq!(back.scene, file().scene);
}

#[test]
fn a_reader_that_skips_the_application_chunks_sees_the_same_scene() {
    let file = file();
    let mut bytes = write(&file);
    for tag in [SETTINGS_TAG, SUPPORTS_TAG, HOLLOWS_TAG, SUPPORT_PREVIEW_TAG] {
        bytes = without(&bytes, tag);
    }
    let back = read_file(bytes.as_slice()).unwrap();
    // The support leaf is still there with its empty mesh, and the hollowed
    // model with its hollow.
    assert_eq!(back.scene, file.scene);
    assert_eq!(back.settings, None);
    assert!(back.supports.is_empty() && back.hollows.is_empty());
    assert!(back.support_previews.is_empty());
}

#[test]
fn a_support_leaf_must_show_an_empty_mesh() {
    let mut file = file();
    file.supports = vec![supports(0, 1, "supports on a leaf with a mesh")];
    assert!(matches!(
        write_file(&file, Vec::new()),
        Err(WriteFileError::SupportMeshNotEmpty { leaf: 1 })
    ));
}

#[test]
fn a_support_leaf_is_no_hollowed_model() {
    let mut broken = file();
    broken
        .hollows
        .push(hollow(2, 2, "a hollow of the supports"));
    assert!(matches!(
        write_file(&broken, Vec::new()),
        Err(WriteFileError::SupportIsHollowed { leaf: 2 })
    ));
    // Each chunk is fine on its own; only the two together break the rule.
    let hollows = encode_hollows(&broken.hollows, &broken.scene).unwrap();
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        if tag == HOLLOWS_TAG {
            vec![(tag, version, hollows.clone())]
        } else {
            vec![(tag, version, payload)]
        }
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::SupportIsHollowed { leaf: 2 })
    ));
}

#[test]
fn documents_must_name_a_leaf() {
    let mut with_supports = file();
    with_supports.supports = vec![supports(3, 2, "supports on a group")];
    assert!(matches!(
        write_file(&with_supports, Vec::new()),
        Err(WriteFileError::Supports(EncodeDocumentsError::NotALeaf))
    ));
    let mut hollows = file();
    hollows.hollows = vec![hollow(9, 0, "a hollow outside the scene")];
    assert!(matches!(
        write_file(&hollows, Vec::new()),
        Err(WriteFileError::Hollows(EncodeDocumentsError::NotALeaf))
    ));
}

#[test]
fn a_preview_shows_the_support_leaf_of_an_entry() {
    // Without supports, the support leaf is a leaf like any other.
    let mut lonely = file();
    lonely.supports.clear();
    assert!(matches!(
        write_file(&lonely, Vec::new()),
        Err(WriteFileError::PreviewWithoutSupports { leaf: 2 })
    ));
    let bytes = without(&write(&file()), SUPPORTS_TAG);
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::PreviewWithoutSupports { leaf: 2 })
    ));
    // Some support leaves may go without a preview.
    let mut bare = file();
    bare.support_previews.clear();
    let bytes = write(&bare);
    assert!(!tags(&bytes).contains(&SUPPORT_PREVIEW_TAG));
    assert_eq!(read_file(bytes.as_slice()).unwrap(), bare);
}

#[test]
fn a_reader_that_skips_the_preview_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), SUPPORT_PREVIEW_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            support_previews: Vec::<SupportPreview>::new(),
            ..file
        }
    );
}

#[test]
fn a_reader_that_skips_the_paint_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), SURFACE_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            surface: Vec::<SurfaceEntry>::new(),
            ..file
        }
    );
}

#[test]
fn paint_on_a_part_that_is_not_a_leaf_is_refused() {
    let mut file = file();
    file.surface.push(paint(3, 0));
    assert!(matches!(
        write_file(&file, Vec::new()),
        Err(WriteFileError::Surface(_))
    ));
}

#[test]
fn two_paint_chunks_are_refused() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        let copies = if tag == SURFACE_TAG { 2 } else { 1 };
        vec![(tag, version, payload); copies]
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::ChunkCount {
            tag: SURFACE_TAG,
            count: 2
        })
    ));
}

#[test]
fn version_2_meshes_are_read() {
    let file = file();
    let bytes = write(&file);
    for vertices in [
        VertexCoding::Meshopt,
        VertexCoding::Rans,
        VertexCoding::Planes,
    ] {
        let coding = MeshCoding {
            connectivity: Connectivity::InOrder,
            vertices,
        };
        let index = std::cell::Cell::new(0);
        let changed = rewrite(&bytes, |tag, version, payload| {
            if tag != MESH_TAG {
                return vec![(tag, version, payload)];
            }
            let mesh = &file.scene.meshes[index.get()];
            index.set(index.get() + 1);
            vec![(MESH_TAG, 2, encode_mesh_v2_with(mesh, coding).unwrap())]
        });
        assert_eq!(read_file(changed.as_slice()).unwrap(), file, "{vertices:?}");
    }
}

/// The test file with two meshes large enough to be decoded on threads of
/// their own, which no leaf shows.
fn large_file() -> BreadFile {
    let mut file = file();
    let mesh = crate::tests_mesh::grid(150);
    file.scene.meshes.push(mesh.clone());
    file.scene.meshes.push(mesh);
    file
}

#[test]
fn large_meshes_read_back_as_written() {
    let file = large_file();
    let bytes = write(&file);
    assert_eq!(read_file(bytes.as_slice()).unwrap(), file);
}

#[test]
fn a_large_damaged_mesh_comes_before_a_fault_after_it() {
    let bytes = write(&large_file());
    let meshes = tags(&bytes).iter().filter(|&&t| t == MESH_TAG).count();
    let seen = std::cell::Cell::new(0);
    let mut damaged = rewrite(&bytes, |t, version, mut payload| {
        if t == MESH_TAG {
            seen.set(seen.get() + 1);
            if seen.get() == meshes - 1 {
                assert!(payload.len() > 1 << 16, "large enough for a thread");
                payload.pop();
            }
        }
        vec![(t, version, payload)]
    });
    // And the file then ends inside a chunk header.
    damaged.extend_from_slice(b"MESH\x02");
    assert!(matches!(
        read_file(damaged.as_slice()),
        Err(ReadFileError::Mesh(DecodeMeshError::Malformed))
    ));
}

#[test]
fn a_reader_that_skips_the_roles_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), ROLE_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            roles: Vec::new(),
            ..file
        }
    );
}

#[test]
fn roles_must_name_leaves_once_with_a_known_role() {
    for (roles, expected) in [
        (vec![role(3, ROLE_RAFT)], EncodeRolesError::NotALeaf),
        (
            vec![role(4, ROLE_RAFT), role(4, ROLE_SUPPORTS)],
            EncodeRolesError::SameLeaf,
        ),
        (vec![role(4, 7)], EncodeRolesError::ReservedRole),
    ] {
        let file = BreadFile { roles, ..file() };
        assert!(matches!(
            write_file(&file, Vec::new()),
            Err(WriteFileError::Roles(err)) if err == expected
        ));
    }
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        if tag == ROLE_TAG {
            vec![(tag, version, payload[..payload.len() - 1].to_vec())]
        } else {
            vec![(tag, version, payload)]
        }
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::Roles(DecodeRolesError::Malformed))
    ));
}

#[test]
fn a_reserved_role_is_read_as_it_is() {
    let file = file();
    let mut reserved = file.clone();
    reserved.roles[1].role = 200;
    let payload = {
        // A writer may not write it, so the payload is made by hand.
        let mut payload = encode_roles(&file.roles, &file.scene).unwrap();
        let last = payload.len() - 1;
        payload[last] = 200;
        payload
    };
    let bytes = rewrite(&write(&file), |tag, version, original| {
        let payload = if tag == ROLE_TAG {
            payload.clone()
        } else {
            original
        };
        vec![(tag, version, payload)]
    });
    assert_eq!(read_file(bytes.as_slice()).unwrap(), reserved);
}

#[test]
fn roles_may_not_contradict_supports_or_hollows() {
    // Leaf 2 shows supports, and leaf 1 is the model of the supports and
    // of the hollow.
    for roles in [
        vec![role(2, ROLE_RAFT)],
        vec![role(1, ROLE_SUPPORTS)],
        vec![role(1, ROLE_RAFT)],
    ] {
        let leaf = roles[0].leaf;
        let broken = BreadFile {
            roles: roles.clone(),
            ..file()
        };
        assert!(matches!(
            write_file(&broken, Vec::new()),
            Err(WriteFileError::RoleConflict { leaf: l }) if l == leaf
        ));
        // The role chunk is fine on its own; only with the others it breaks
        // the rule.
        let payload = encode_roles(&roles, &broken.scene).unwrap();
        let bytes = rewrite(&write(&file()), |tag, version, original| {
            let payload = if tag == ROLE_TAG {
                payload.clone()
            } else {
                original
            };
            vec![(tag, version, payload)]
        });
        assert!(matches!(
            read_file(bytes.as_slice()),
            Err(ReadFileError::RoleConflict { leaf: l }) if l == leaf
        ));
    }
    // A reserved role means a model, so it contradicts nothing.
    let mut payload = encode_roles(&[role(1, ROLE_RAFT)], &file().scene).unwrap();
    payload[8] = 9;
    let bytes = rewrite(&write(&file()), |tag, version, original| {
        let payload = if tag == ROLE_TAG {
            payload.clone()
        } else {
            original
        };
        vec![(tag, version, payload)]
    });
    assert_eq!(read_file(bytes.as_slice()).unwrap().roles, [role(1, 9)]);
}

#[test]
fn two_role_chunks_are_refused() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        let copies = if tag == ROLE_TAG { 2 } else { 1 };
        vec![(tag, version, payload); copies]
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::ChunkCount {
            tag: ROLE_TAG,
            count: 2
        })
    ));
}

#[test]
fn a_reader_that_skips_the_metadata_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), METADATA_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            metadata: Vec::new(),
            ..file
        }
    );
}

#[test]
fn metadata_a_writer_must_not_write_is_refused() {
    let mut file = file();
    file.metadata.push(MetadataEntry::text(
        Some(9),
        "title",
        "a node that is not there",
    ));
    assert!(matches!(
        write_file(&file, Vec::new()),
        Err(WriteFileError::Metadata(EncodeMetadataError::NoSuchNode {
            node: 9
        }))
    ));
}

#[test]
fn malformed_metadata_is_read_as_none() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        if tag == METADATA_TAG {
            vec![(tag, version, payload[..payload.len() - 1].to_vec())]
        } else {
            vec![(tag, version, payload)]
        }
    });
    assert_eq!(
        read_file(bytes.as_slice()).unwrap(),
        BreadFile {
            metadata: Vec::new(),
            ..file()
        }
    );
}

#[test]
fn two_metadata_chunks_are_refused() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        let copies = if tag == METADATA_TAG { 2 } else { 1 };
        vec![(tag, version, payload); copies]
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::ChunkCount {
            tag: METADATA_TAG,
            count: 2
        })
    ));
}

#[test]
fn a_reader_that_skips_the_volumes_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), VOLUME_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            volumes: Vec::new(),
            ..file
        }
    );
}

/// Volume entries that each break a rule across chunks: of a support leaf,
/// of a raft, and a negative volume of the hollowed model.
fn conflicting_volumes() -> [(Vec<VolumeEntry>, usize); 3] {
    [
        (vec![volume(2, VOLUME_SUPPORT_BLOCKER, 3)], 2),
        (vec![volume(4, VOLUME_SUPPORT_ENFORCER, 3)], 4),
        (
            vec![volume(1, VOLUME_NEGATIVE, 3), volume(1, VOLUME_UNCUT, 0)],
            1,
        ),
    ]
}

#[test]
fn volumes_belong_to_models_and_never_cut_a_hollow() {
    for (volumes, leaf) in conflicting_volumes() {
        let file = BreadFile { volumes, ..file() };
        assert!(matches!(
            write_file(&file, Vec::new()),
            Err(WriteFileError::VolumeConflict { model }) if model == leaf
        ));
    }
}

#[test]
fn a_reader_refuses_volumes_that_contradict_the_other_chunks() {
    for (volumes, leaf) in conflicting_volumes() {
        let payload = by_hand(&volumes);
        let bytes = rewrite(&write(&file()), |tag, version, original| {
            if tag == VOLUME_TAG {
                vec![(tag, version, payload.clone())]
            } else {
                vec![(tag, version, original)]
            }
        });
        assert!(matches!(
            read_file(bytes.as_slice()),
            Err(ReadFileError::VolumeConflict { model }) if model == leaf
        ));
    }
}

#[test]
fn a_reserved_volume_kind_contradicts_nothing() {
    // Kind 9 of the support leaf: a reserved kind means nothing.
    let mut volumes = file_volumes();
    volumes.push(volume(2, 9, 3));
    let payload = by_hand(&volumes);
    let bytes = rewrite(&write(&file()), |tag, version, original| {
        if tag == VOLUME_TAG {
            vec![(tag, version, payload.clone())]
        } else {
            vec![(tag, version, original)]
        }
    });
    let back = read_file(bytes.as_slice()).unwrap();
    assert_eq!(back.volumes, volumes);
}

#[test]
fn a_damaged_volume_chunk_is_refused() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        if tag == VOLUME_TAG {
            vec![(tag, version, payload[..payload.len() - 1].to_vec())]
        } else {
            vec![(tag, version, payload)]
        }
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::Volumes(DecodeVolumesError::Malformed))
    ));
}

#[test]
fn a_reader_that_skips_the_program_data_sees_the_same_file() {
    let file = file();
    let back = read_file(without(&write(&file), PROGRAM_TAG).as_slice()).unwrap();
    assert_eq!(
        back,
        BreadFile {
            program_data: Vec::new(),
            ..file
        }
    );
}

#[test]
fn program_data_a_writer_must_not_write_is_refused() {
    let mut file = file();
    file.program_data
        .push(program("nudl", Some(9), "a node that is not there"));
    assert!(matches!(
        write_file(&file, Vec::new()),
        Err(WriteFileError::ProgramData(
            EncodeProgramDataError::NoSuchNode { node: 9 }
        ))
    ));
}

#[test]
fn program_data_that_names_no_node_is_refused() {
    let file = file();
    let other = BreadFile {
        program_data: vec![program("nudl", Some(0), "")],
        ..file.clone()
    };
    let payload = rewrite(&write(&other), |tag, version, payload| {
        if tag == PROGRAM_TAG {
            let mut payload = payload;
            // The subject follows the count and the name: 4 + 4 + 4 bytes.
            payload[12..16].copy_from_slice(&9u32.to_le_bytes());
            vec![(tag, version, payload)]
        } else {
            vec![(tag, version, payload)]
        }
    });
    assert!(matches!(
        read_file(payload.as_slice()),
        Err(ReadFileError::ProgramData(
            DecodeProgramDataError::NoSuchNode
        ))
    ));
}

#[test]
fn two_program_data_chunks_are_refused() {
    let bytes = rewrite(&write(&file()), |tag, version, payload| {
        let copies = if tag == PROGRAM_TAG { 2 } else { 1 };
        vec![(tag, version, payload); copies]
    });
    assert!(matches!(
        read_file(bytes.as_slice()),
        Err(ReadFileError::ChunkCount {
            tag: PROGRAM_TAG,
            count: 2
        })
    ));
}
