/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

use crate::program::{
    DecodeProgramDataError, EncodeProgramDataError, ProgramEntry, decode_program_data,
    encode_program_data,
};
use crate::tests_scene::{scene, u32s};

fn entry(program: &str, node: Option<usize>, document: &[u8]) -> ProgramEntry {
    ProgramEntry {
        program: program.into(),
        node,
        version: 3,
        document: document.to_vec(),
    }
}

#[test]
fn entries_come_back_identical() {
    let scene = scene();
    for entries in [
        vec![],
        vec![entry("nudl", None, b"supports = true")],
        vec![
            entry("caliper", Some(1), b""),
            entry("nudl", None, b"[print]"),
            entry("nudl", Some(3), b"tree = true"),
            entry("nudl.beta", Some(3), b"\x00\xff"),
        ],
    ] {
        let payload = encode_program_data(&entries, &scene).unwrap();
        assert_eq!(decode_program_data(&payload, &scene).unwrap(), entries);
    }
}

#[test]
fn an_entry_is_its_fields_in_order() {
    let mut expected = u32s(&[1, 4]);
    expected.extend(b"nudl");
    expected.extend(u32s(&[u32::MAX, 3, 2]));
    expected.extend(b"ok");
    let payload = encode_program_data(&[entry("nudl", None, b"ok")], &scene()).unwrap();
    assert_eq!(payload, expected);
}

#[test]
fn a_subject_may_be_any_node() {
    let scene = scene();
    // Node 3 is a group and node 7 a reference: entries may name either.
    for node in 0..scene.nodes.len() {
        let entries = [entry("nudl", Some(node), b"x")];
        let payload = encode_program_data(&entries, &scene).unwrap();
        assert_eq!(decode_program_data(&payload, &scene).unwrap(), entries);
    }
}

#[test]
fn a_subject_must_be_a_node_of_the_scene() {
    let scene = scene();
    let node = scene.nodes.len();
    assert_eq!(
        encode_program_data(&[entry("nudl", Some(node), b"")], &scene),
        Err(EncodeProgramDataError::NoSuchNode { node })
    );
    let mut payload = encode_program_data(&[entry("nudl", Some(0), b"")], &scene).unwrap();
    payload[12..16].copy_from_slice(&(node as u32).to_le_bytes());
    assert_eq!(
        decode_program_data(&payload, &scene),
        Err(DecodeProgramDataError::NoSuchNode)
    );
}

#[test]
fn two_entries_may_not_have_the_same_program_and_subject() {
    let scene = scene();
    let twice = [entry("nudl", Some(1), b"a"), entry("nudl", Some(1), b"b")];
    assert_eq!(
        encode_program_data(&twice, &scene),
        Err(EncodeProgramDataError::SameEntry {
            program: "nudl".into()
        })
    );
    // The same program about other subjects, or another program about the
    // same subject, is fine.
    let fine = [
        entry("nudl", Some(1), b"a"),
        entry("nudl", None, b"b"),
        entry("caliper", Some(1), b"c"),
    ];
    let payload = encode_program_data(&fine, &scene).unwrap();
    assert!(decode_program_data(&payload, &scene).is_ok());

    let mut payload = encode_program_data(&twice[..1], &scene).unwrap();
    let one = payload[4..].to_vec();
    payload[..4].copy_from_slice(&2u32.to_le_bytes());
    payload.extend(one);
    assert_eq!(
        decode_program_data(&payload, &scene),
        Err(DecodeProgramDataError::SameEntry)
    );
}

#[test]
fn program_names_follow_the_rules() {
    let scene = scene();
    let long = "a".repeat(64);
    for good in ["a", "nudl", "nudl.beta-2_x", long.as_str()] {
        let payload = encode_program_data(&[entry(good, None, b"")], &scene).unwrap();
        assert_eq!(
            decode_program_data(&payload, &scene).unwrap()[0].program,
            good
        );
    }
    let too_long = "a".repeat(65);
    for bad in [
        "",
        "Nudl",
        "1nudl",
        ".nudl",
        "nu dl",
        "nüdl",
        too_long.as_str(),
    ] {
        assert_eq!(
            encode_program_data(&[entry(bad, None, b"")], &scene),
            Err(EncodeProgramDataError::BadName {
                program: bad.into()
            }),
            "{bad:?}"
        );
        let mut payload = u32s(&[1, bad.len() as u32]);
        payload.extend(bad.as_bytes());
        payload.extend(u32s(&[u32::MAX, 1, 0]));
        assert_eq!(
            decode_program_data(&payload, &scene),
            Err(DecodeProgramDataError::Malformed),
            "{bad:?}"
        );
    }
}

#[test]
fn a_cut_short_or_padded_payload_is_malformed() {
    let scene = scene();
    let entries = [entry("nudl", Some(1), b"doc"), entry("caliper", None, b"")];
    let payload = encode_program_data(&entries, &scene).unwrap();
    for cut in 0..payload.len() {
        assert_eq!(
            decode_program_data(&payload[..cut], &scene),
            Err(DecodeProgramDataError::Malformed),
            "cut at {cut}"
        );
    }
    let mut padded = payload;
    padded.push(0);
    assert_eq!(
        decode_program_data(&padded, &scene),
        Err(DecodeProgramDataError::Malformed)
    );
}

#[test]
fn a_huge_count_is_malformed_before_any_allocation() {
    assert_eq!(
        decode_program_data(&u32s(&[u32::MAX]), &scene()),
        Err(DecodeProgramDataError::Malformed)
    );
}
