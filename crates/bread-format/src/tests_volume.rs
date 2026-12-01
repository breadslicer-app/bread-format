/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

use crate::scene::{Scene, Transform};
use crate::tests_mesh::grid;
use crate::tests_scene::{scene, u32s};
use crate::volume::{
    DecodeVolumesError, EncodeVolumesError, VOLUME_MODIFIER, VOLUME_NEGATIVE,
    VOLUME_SUPPORT_BLOCKER, VOLUME_SUPPORT_ENFORCER, VOLUME_UNCUT, VolumeEntry, decode_volumes,
    encode_volumes,
};

/// The test scene with two meshes no leaf shows, 3 and 4, for volumes.
/// Meshes 0, 1 and 2 are shown; nodes 0, 1, 2, 4 and 5 are leaves.
pub(crate) fn volume_scene() -> Scene {
    let mut scene = scene();
    scene.meshes.push(grid(2));
    scene.meshes.push(grid(3));
    scene
}

pub(crate) fn volume(model: usize, kind: u8, mesh: usize) -> VolumeEntry {
    VolumeEntry {
        model,
        kind,
        mesh,
        program: "nudl".into(),
        ..VolumeEntry::default()
    }
}

fn turned() -> Option<Transform> {
    Some(Transform {
        linear: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.5]],
        translation: [1.5, -0.0, 2.0],
    })
}

/// Every kind: an enforcer and a blocker on one model, a modifier with
/// settings, and a negative volume with the model before the cut.
pub(crate) fn volumes() -> Vec<VolumeEntry> {
    vec![
        VolumeEntry {
            name: Some("under the chin".into()),
            transform: turned(),
            ..volume(0, VOLUME_SUPPORT_ENFORCER, 3)
        },
        volume(0, VOLUME_SUPPORT_BLOCKER, 4),
        VolumeEntry {
            version: 2,
            document: b"infill = 40".to_vec(),
            ..volume(1, VOLUME_MODIFIER, 3)
        },
        VolumeEntry {
            transform: turned(),
            ..volume(4, VOLUME_NEGATIVE, 4)
        },
        volume(4, VOLUME_UNCUT, 0),
    ]
}

#[test]
fn entries_come_back_identical() {
    let scene = volume_scene();
    for entries in [vec![], volumes()] {
        let payload = encode_volumes(&entries, &scene).unwrap();
        assert_eq!(decode_volumes(&payload, &scene).unwrap(), entries);
    }
}

#[test]
fn the_smallest_entry_takes_24_bytes() {
    let entry = VolumeEntry {
        program: "n".into(),
        ..volume(1, VOLUME_SUPPORT_BLOCKER, 3)
    };
    let payload = encode_volumes(&[entry], &volume_scene()).unwrap();
    let mut expected = u32s(&[1, 1]);
    expected.push(VOLUME_SUPPORT_BLOCKER);
    expected.extend(u32s(&[3]));
    // No name, no transform, a program name of one byte, version 0 and an
    // empty document.
    expected.extend([0, 0]);
    expected.extend(u32s(&[1]));
    expected.extend(b"n");
    expected.extend(u32s(&[0, 0]));
    assert_eq!(payload, expected);
    assert_eq!(payload.len(), 4 + 24);
}

#[test]
fn every_entry_names_a_program() {
    let scene = volume_scene();
    for program in ["", "Nudl", "1nudl", "nudl slicer", &"n".repeat(65)] {
        let entry = VolumeEntry {
            program: program.into(),
            ..volume(1, VOLUME_SUPPORT_BLOCKER, 3)
        };
        assert_eq!(
            encode_volumes(std::slice::from_ref(&entry), &scene),
            Err(EncodeVolumesError::BadName {
                program: program.into()
            }),
            "{program:?}"
        );
        assert_eq!(
            decode_volumes(&by_hand(&[entry]), &scene),
            Err(DecodeVolumesError::Malformed),
            "{program:?}"
        );
    }
}

#[test]
fn a_named_moved_entry_with_a_document_is_laid_out_in_order() {
    let entry = VolumeEntry {
        name: Some("cut".into()),
        transform: turned(),
        program: "g".into(),
        version: 7,
        document: vec![9, 8],
        ..volume(1, VOLUME_MODIFIER, 4)
    };
    let payload = encode_volumes(std::slice::from_ref(&entry), &volume_scene()).unwrap();
    let mut expected = u32s(&[1, 1]);
    expected.push(VOLUME_MODIFIER);
    expected.extend(u32s(&[4]));
    expected.push(1);
    expected.extend(u32s(&[3]));
    expected.extend(b"cut");
    expected.push(1);
    let transform = turned().unwrap();
    for value in transform
        .linear
        .as_flattened()
        .iter()
        .chain(&transform.translation)
    {
        expected.extend(value.to_le_bytes());
    }
    expected.extend(u32s(&[1]));
    expected.extend(b"g");
    expected.extend(u32s(&[7, 2]));
    expected.extend([9, 8]);
    assert_eq!(payload, expected);
}

#[test]
fn the_rules_of_section_13_hold_on_both_sides() {
    let scene = volume_scene();
    let moved_uncut = VolumeEntry {
        transform: turned(),
        ..volume(4, VOLUME_UNCUT, 0)
    };
    for (entries, expected) in [
        // Node 3 is a group, and node 99 does not exist.
        (
            vec![volume(3, VOLUME_SUPPORT_ENFORCER, 3)],
            EncodeVolumesError::NotALeaf,
        ),
        (
            vec![volume(99, VOLUME_SUPPORT_ENFORCER, 3)],
            EncodeVolumesError::NotALeaf,
        ),
        (
            vec![volume(1, VOLUME_SUPPORT_ENFORCER, 9)],
            EncodeVolumesError::NoSuchMesh,
        ),
        // Mesh 1 is shown by leaves 1 and 4, mesh 0 through a mesh resource.
        (
            vec![volume(1, VOLUME_SUPPORT_BLOCKER, 1)],
            EncodeVolumesError::VolumeShown,
        ),
        (
            vec![volume(1, VOLUME_MODIFIER, 0)],
            EncodeVolumesError::VolumeShown,
        ),
        (
            vec![volume(4, VOLUME_NEGATIVE, 3), moved_uncut],
            EncodeVolumesError::UncutMoved,
        ),
        (
            vec![volume(4, VOLUME_NEGATIVE, 3)],
            EncodeVolumesError::UncutCount,
        ),
        (
            vec![volume(4, VOLUME_UNCUT, 0)],
            EncodeVolumesError::UncutCount,
        ),
        (
            vec![
                volume(4, VOLUME_NEGATIVE, 3),
                volume(4, VOLUME_UNCUT, 0),
                volume(4, VOLUME_UNCUT, 1),
            ],
            EncodeVolumesError::UncutCount,
        ),
        (
            vec![volume(4, VOLUME_NEGATIVE, 3), volume(5, VOLUME_UNCUT, 0)],
            EncodeVolumesError::UncutCount,
        ),
    ] {
        assert_eq!(encode_volumes(&entries, &scene), Err(expected.clone()));
        // The same entries, written by hand, are refused for the same reason.
        let decoded = decode_volumes(&by_hand(&entries), &scene).unwrap_err();
        assert_eq!(format!("{decoded}"), format!("{expected}"));
    }
}

#[test]
fn the_uncut_model_may_be_shown() {
    let scene = volume_scene();
    let entries = vec![volume(4, VOLUME_NEGATIVE, 3), volume(4, VOLUME_UNCUT, 1)];
    let payload = encode_volumes(&entries, &scene).unwrap();
    assert_eq!(decode_volumes(&payload, &scene).unwrap(), entries);
}

#[test]
fn a_mesh_may_serve_several_volumes() {
    let scene = volume_scene();
    let entries = vec![
        volume(0, VOLUME_SUPPORT_ENFORCER, 3),
        volume(1, VOLUME_SUPPORT_ENFORCER, 3),
        volume(1, VOLUME_SUPPORT_BLOCKER, 3),
    ];
    let payload = encode_volumes(&entries, &scene).unwrap();
    assert_eq!(decode_volumes(&payload, &scene).unwrap(), entries);
}

#[test]
fn a_reserved_kind_is_not_written_but_is_read_as_it_is() {
    let scene = volume_scene();
    // Kind 9 on a shown mesh: a reserved kind means nothing, so it breaks no
    // rule about volumes.
    let entries = vec![volume(1, 9, 1), volume(1, 0, 3)];
    assert_eq!(
        encode_volumes(&entries, &scene),
        Err(EncodeVolumesError::ReservedKind)
    );
    let back = decode_volumes(&by_hand(&entries), &scene).unwrap();
    assert_eq!(back, entries);
    assert!(back.iter().all(|entry| !entry.is_known()));
}

#[test]
fn a_damaged_payload_is_malformed() {
    let scene = volume_scene();
    let payload = encode_volumes(&volumes(), &scene).unwrap();
    let mut padded = payload.clone();
    padded.push(0);
    let mut huge = payload.clone();
    huge[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    // The first entry's name flag, set to 2.
    let mut flag = payload.clone();
    flag[13] = 2;
    let not_utf8 = by_hand(&[VolumeEntry {
        program: String::new(),
        ..volume(1, VOLUME_MODIFIER, 3)
    }]);
    let mut not_utf8 = not_utf8;
    // The program name's length, then a byte that is not UTF-8.
    let at = not_utf8.len() - 12;
    not_utf8[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
    not_utf8.insert(at + 4, 0xff);
    for damaged in [
        &payload[..payload.len() - 1],
        &padded,
        &huge,
        &flag,
        &not_utf8,
        &[][..],
    ] {
        assert_eq!(
            decode_volumes(damaged, &scene),
            Err(DecodeVolumesError::Malformed)
        );
    }
}

/// `entries` laid out as section 14.1 says, without checking them.
pub(crate) fn by_hand(entries: &[VolumeEntry]) -> Vec<u8> {
    let mut out = u32s(&[entries.len() as u32]);
    for entry in entries {
        out.extend(u32s(&[entry.model as u32]));
        out.push(entry.kind);
        out.extend(u32s(&[entry.mesh as u32]));
        match &entry.name {
            None => out.push(0),
            Some(name) => {
                out.push(1);
                out.extend(u32s(&[name.len() as u32]));
                out.extend(name.as_bytes());
            }
        }
        match &entry.transform {
            None => out.push(0),
            Some(transform) => {
                out.push(1);
                for value in transform
                    .linear
                    .as_flattened()
                    .iter()
                    .chain(&transform.translation)
                {
                    out.extend(value.to_le_bytes());
                }
            }
        }
        out.extend(u32s(&[entry.program.len() as u32]));
        out.extend(entry.program.as_bytes());
        out.extend(u32s(&[entry.version, entry.document.len() as u32]));
        out.extend(&entry.document);
    }
    out
}
