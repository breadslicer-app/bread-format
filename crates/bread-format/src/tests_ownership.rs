/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

use crate::file::BreadFile;
use crate::ownership::{
    BREADSLICER, Change, Data, Editor, Remap, Violation, check_edit, check_edit_remapped,
};
use crate::tests_file::{chunk, file, program};
use crate::tests_mesh::grid;

const NUDL: Editor<'static> = Editor::Program("nudl");
const SLICER: Editor<'static> = Editor::Program(BREADSLICER);

/// The test file, with an unknown chunk, and paint of two programs.
fn original() -> BreadFile {
    let mut file = file();
    file.other_chunks.push(chunk(b"zzzz", 1, b"someone's own"));
    file.surface[1].program = Some(BREADSLICER.into());
    file
}

fn not_owned(data: Data, owner: &str, change: Change) -> Violation {
    Violation::NotOwned {
        data,
        owner: owner.into(),
        change,
    }
}

#[test]
fn an_unchanged_file_passes_for_every_editor() {
    let file = original();
    for editor in [NUDL, SLICER, Editor::Program("caliper"), Editor::MeshRepair] {
        assert_eq!(check_edit(&file, &file, editor), Ok(()), "{editor:?}");
    }
}

#[test]
fn a_program_changes_what_is_shared_and_its_own_entries() {
    let before = original();
    let mut after = before.clone();
    after.scene.nodes[0].transform = None;
    after.scene.meshes[1] = grid(4);
    after.metadata.clear();
    after.roles.pop();
    after.thumbnail = None;
    after.program_data[1].document = b"[print] fast".to_vec();
    after
        .program_data
        .push(program("nudl", Some(4), "supports = \"normal\""));
    after
        .surface
        .retain(|e| e.program.as_deref() != Some("nudl"));
    after.volumes[3].document = b"infill = 60".to_vec();
    after.volumes.remove(2);
    after.other_chunks.push(chunk(b"nudl", 1, b"nudl's own"));
    assert_eq!(check_edit(&before, &after, NUDL), Ok(()));
}

#[test]
fn a_program_may_not_change_another_programs_entries() {
    let before = original();
    let mut after = before.clone();
    after.program_data[1].document = b"[print] fast".to_vec();
    after.program_data.push(program("nudl", Some(4), "added"));
    after.surface.remove(0);
    after.volumes[2].name = Some("renamed".into());
    let violations = check_edit(&before, &after, SLICER).unwrap_err();
    assert_eq!(
        violations,
        [
            not_owned(Data::ProgramData { node: None }, "nudl", Change::Changed),
            not_owned(Data::ProgramData { node: Some(4) }, "nudl", Change::Added),
            not_owned(Data::Surface { leaf: 0, kind: 0 }, "nudl", Change::Dropped),
            not_owned(
                Data::Volume {
                    model: 1,
                    kind: 1,
                    mesh: 3
                },
                "nudl",
                Change::Changed
            ),
        ]
    );
    // The same edit is nudl's to make.
    assert_eq!(check_edit(&before, &after, NUDL), Ok(()));
}

#[test]
fn breadslicer_owns_the_application_chunks_and_the_support_preview() {
    let before = original();
    let mut after = before.clone();
    after.settings = None;
    after.supports[0].document = b"tips moved".to_vec();
    after.hollows.clear();
    after.support_previews[0].mesh = grid(3);
    after.surface[1].document = b"repainted".to_vec();
    assert_eq!(check_edit(&before, &after, SLICER), Ok(()));
    let violations = check_edit(&before, &after, NUDL).unwrap_err();
    assert_eq!(
        violations,
        [
            not_owned(Data::Settings, BREADSLICER, Change::Changed),
            not_owned(Data::Supports { model: 1 }, BREADSLICER, Change::Changed),
            not_owned(Data::Hollow { model: 1 }, BREADSLICER, Change::Dropped),
            not_owned(
                Data::SupportPreview { leaf: 2 },
                BREADSLICER,
                Change::Changed
            ),
            not_owned(
                Data::Surface { leaf: 1, kind: 1 },
                BREADSLICER,
                Change::Changed
            ),
        ]
    );
}

#[test]
fn a_mesh_no_leaf_shows_belongs_to_the_entry_that_names_it() {
    let before = original();
    let mut after = before.clone();
    after.scene.meshes[3] = grid(5);
    assert_eq!(check_edit(&before, &after, NUDL), Ok(()));
    assert_eq!(
        check_edit(&before, &after, SLICER).unwrap_err(),
        [not_owned(Data::Mesh { mesh: 3 }, "nudl", Change::Changed)]
    );

    // A hollow's original that no leaf shows is Breadslicer's.
    let mut before = original();
    before.scene.meshes.push(grid(6));
    before.hollows[0].original = 5;
    let mut after = before.clone();
    after.scene.meshes[5] = grid(7);
    assert_eq!(check_edit(&before, &after, SLICER), Ok(()));
    assert_eq!(
        check_edit(&before, &after, NUDL).unwrap_err(),
        [not_owned(
            Data::Mesh { mesh: 5 },
            BREADSLICER,
            Change::Changed
        )]
    );
}

#[test]
fn paint_of_surface_chunk_version_1_belongs_to_no_one() {
    let mut before = original();
    for entry in &mut before.surface {
        entry.program = None;
    }
    // Written back under the name of the program that painted it.
    let mut after = before.clone();
    after.surface[0].program = Some("nudl".into());
    after.surface[1].program = Some(BREADSLICER.into());
    after.surface[2].document = b"repainted".to_vec();
    assert_eq!(check_edit(&before, &after, SLICER), Ok(()));
    // But not as new paint under another program's name.
    after.surface[0].document = b"different".to_vec();
    assert_eq!(
        check_edit(&before, &after, SLICER).unwrap_err(),
        [not_owned(
            Data::Surface { leaf: 0, kind: 0 },
            "nudl",
            Change::Added
        )]
    );
}

/// Nodes 0 and 4 swap places, as two leaves of the test scene that a program
/// reorders.
fn swapped(before: &BreadFile) -> (BreadFile, Remap) {
    let mut remap = Remap::identity(before);
    remap.nodes[0] = Some(4);
    remap.nodes[4] = Some(0);
    let mut after = before.clone();
    after.scene.nodes.swap(0, 4);
    let mv = |node: &mut usize| {
        *node = match *node {
            0 => 4,
            4 => 0,
            other => other,
        }
    };
    for entry in &mut after.surface {
        mv(&mut entry.leaf);
    }
    for entry in &mut after.volumes {
        mv(&mut entry.model);
    }
    for entry in &mut after.program_data {
        if let Some(node) = &mut entry.node {
            mv(node);
        }
    }
    (after, remap)
}

#[test]
fn renumbered_entries_follow_the_remap() {
    let before = original();
    let (mut after, remap) = swapped(&before);
    after.other_chunks.clear();
    assert_eq!(check_edit_remapped(&before, &after, SLICER, &remap), Ok(()));
    // Without the remap, the moved entries changed, and the unknown chunk
    // was dropped although nothing moved.
    let violations = check_edit(&before, &after, SLICER).unwrap_err();
    assert!(violations.contains(&not_owned(
        Data::Surface { leaf: 0, kind: 0 },
        "nudl",
        Change::Dropped
    )));
    assert!(violations.contains(&not_owned(
        Data::Chunk { tag: *b"zzzz" },
        "the program that wrote it",
        Change::Dropped
    )));
}

#[test]
fn the_entries_about_a_removed_node_go_with_it() {
    let before = original();
    let mut remap = Remap::identity(&before);
    remap.nodes[1] = None;
    let mut after = before.clone();
    after.supports.clear();
    after.hollows.clear();
    after.surface.retain(|e| e.leaf != 1);
    after.volumes.retain(|e| e.model != 1);
    after.program_data.retain(|e| e.node != Some(1));
    after.other_chunks.clear();
    assert_eq!(check_edit_remapped(&before, &after, NUDL, &remap), Ok(()));
    // Entries about other nodes still stay.
    after.program_data.retain(|e| e.program != "caliper");
    after.volumes.clear();
    assert_eq!(check_edit_remapped(&before, &after, NUDL, &remap), Ok(()));
    after.program_data.clear();
    assert_eq!(
        check_edit_remapped(&before, &after, SLICER, &remap).unwrap_err(),
        [
            not_owned(Data::ProgramData { node: None }, "nudl", Change::Dropped),
            not_owned(Data::ProgramData { node: Some(3) }, "nudl", Change::Dropped),
            not_owned(
                Data::Volume {
                    model: 0,
                    kind: 4,
                    mesh: 4
                },
                "nudl",
                Change::Dropped
            ),
            not_owned(
                Data::Volume {
                    model: 0,
                    kind: 5,
                    mesh: 1
                },
                "nudl",
                Change::Dropped
            ),
        ]
    );
}

#[test]
fn a_remap_that_does_not_fit_is_refused() {
    let before = original();
    let mut remap = Remap::identity(&before);
    remap.nodes.pop();
    assert_eq!(
        check_edit_remapped(&before, &before, NUDL, &remap),
        Err(vec![Violation::BadRemap])
    );
    let mut remap = Remap::identity(&before);
    remap.nodes[0] = Some(1);
    assert_eq!(
        check_edit_remapped(&before, &before, NUDL, &remap),
        Err(vec![Violation::BadRemap])
    );
    let mut remap = Remap::identity(&before);
    remap.meshes[0] = Some(99);
    assert_eq!(
        check_edit_remapped(&before, &before, NUDL, &remap),
        Err(vec![Violation::BadRemap])
    );
}

#[test]
fn a_mesh_repair_changes_the_shown_meshes_and_the_thumbnail() {
    let before = original();
    let mut after = before.clone();
    let name = after.scene.meshes[1].meta.clone();
    after.scene.meshes[1] = grid(4);
    after.scene.meshes[1].meta = name;
    after.scene.meshes[0].vertices[0][2] += 1.0;
    after.thumbnail = Some(b"\x89PNG\r\n\x1a\na new picture".to_vec());
    assert_eq!(check_edit(&before, &after, Editor::MeshRepair), Ok(()));
}

#[test]
fn a_mesh_repair_changes_nothing_else() {
    let before = original();
    let repair = |edit: &dyn Fn(&mut BreadFile)| {
        let mut after = before.clone();
        edit(&mut after);
        check_edit(&before, &after, Editor::MeshRepair).unwrap_err()
    };
    let not_a_repair = |data| vec![Violation::NotARepair { data }];
    assert_eq!(
        repair(&|f| f.scene.nodes[0].transform = None),
        not_a_repair(Data::Scene)
    );
    assert_eq!(
        repair(&|f| f.scene.meshes.push(grid(2))),
        not_a_repair(Data::Scene)
    );
    assert_eq!(
        repair(&|f| f.scene.meshes[1].meta = None),
        not_a_repair(Data::Mesh { mesh: 1 })
    );
    assert_eq!(
        repair(&|f| f.scene.meshes[3] = grid(5)),
        not_a_repair(Data::Mesh { mesh: 3 })
    );
    assert_eq!(
        repair(&|f| f.supports[0].document.push(0)),
        not_a_repair(Data::Supports { model: 1 })
    );
    assert_eq!(
        repair(&|f| f.hollows[0].document.push(0)),
        not_a_repair(Data::Hollow { model: 1 })
    );
    assert_eq!(
        repair(&|f| f.other_chunks.clear()),
        not_a_repair(Data::Chunk { tag: *b"zzzz" })
    );
    assert_eq!(
        repair(&|f| f.program_data.clear()).len(),
        before.program_data.len()
    );
    let mut remap = Remap::identity(&before);
    remap.nodes.swap(0, 4);
    assert_eq!(
        check_edit_remapped(&before, &before, Editor::MeshRepair, &remap),
        Err(vec![Violation::BadRemap])
    );
}

#[test]
fn violations_read_as_plain_english() {
    let violation = not_owned(Data::Surface { leaf: 0, kind: 3 }, "nudl", Change::Dropped);
    assert_eq!(
        violation.to_string(),
        "the paint of kind 3 on node 0, which belongs to nudl, was dropped"
    );
    let violation = Violation::NotARepair {
        data: Data::Supports { model: 1 },
    };
    assert_eq!(
        violation.to_string(),
        "the supports of node 1 changed, which a mesh repair may not change"
    );
}
