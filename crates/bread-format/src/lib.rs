/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

//! Reads and writes `.bread` files: triangle meshes and the scene that places
//! them, stored small and without losing anything. The format is described in
//! [`SPEC.md`](https://github.com/breadslicer-app/bread-format/blob/main/SPEC.md),
//! in the repository.
//!
//! [`read_file`] and [`write_file`] read and write a whole file as a
//! [`BreadFile`]: the scene, its meshes, and the documents programs keep
//! about them, such as editable supports.
//!
//! A `.bread` file is a short header followed by chunks. Each chunk has a
//! four-byte tag, its own version, and a payload compressed with zstd and
//! guarded by a CRC-32. [`container`] reads and writes chunks without knowing
//! what they hold; [`scene`] and [`mesh`] are the codecs of the scene chunk
//! and of the mesh chunks it places, [`app`] carries the documents of the
//! application chunks, [`preview`] the meshes that show supports to readers
//! that do not rebuild them, [`surface`] the paint on the faces of models (with
//! [`paint`] for the masks themselves), and
//! [`role`] which leaves are supports or a raft rather than models.
//! [`metadata`] says who made a file and how it may be used, and gives its
//! parts lasting ids, and [`program`] keeps each program's own documents.
//! [`volume`] keeps the volumes that act on a model without printing: support
//! enforcers and blockers, modifiers and negative volumes. [`ownership`]
//! checks, before saving, that an edit changed only what its program owns.
//! [`stl`] reads STL files into meshes, to be written as `.bread`.

pub mod app;
mod bytes;
pub mod container;
pub mod file;
pub mod mesh;
pub mod mesh_v2;
mod meta;
pub mod metadata;
pub mod ownership;
pub mod paint;
mod parallel;
pub mod preview;
pub mod program;
pub mod role;
pub mod scene;
pub mod stl;
pub mod surface;
pub mod volume;

#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_container;
#[cfg(test)]
mod tests_file;
#[cfg(test)]
mod tests_mesh;
#[cfg(test)]
mod tests_mesh_v2;
#[cfg(test)]
mod tests_metadata;
#[cfg(test)]
mod tests_ownership;
#[cfg(test)]
mod tests_paint;
#[cfg(test)]
mod tests_preview;
#[cfg(test)]
mod tests_program;
#[cfg(test)]
mod tests_role;
#[cfg(test)]
mod tests_scene;
#[cfg(test)]
mod tests_stl;
#[cfg(test)]
mod tests_surface;
#[cfg(test)]
mod tests_volume;

pub use app::{
    DecodeDocumentsError, EncodeDocumentsError, HOLLOWS_TAG, HOLLOWS_VERSION, HollowEntry,
    SETTINGS_TAG, SETTINGS_VERSION, SUPPORTS_TAG, SUPPORTS_VERSION, SupportEntry, decode_hollows,
    decode_supports, encode_hollows, encode_supports,
};
pub use container::{BreadReader, BreadWriter, Chunk, ChunkTag, ReadBreadError};
pub use file::{
    BreadFile, ReadFileError, THUMBNAIL_TAG, THUMBNAIL_VERSION, WriteFileError, read_file,
    supported_version, write_file,
};
pub use mesh::{
    DecodeMeshError, EncodeMeshError, MESH_TAG, MESH_VERSION, Mesh, decode_mesh, encode_mesh,
};
pub use mesh_v2::{
    Connectivity, MeshCoding, VertexCoding, decode_mesh_v2, encode_mesh_v2, encode_mesh_v2_with,
};
pub use meta::Meta;
pub use metadata::{
    EncodeMetadataError, METADATA_TAG, METADATA_VERSION, MetadataEntry, TEXT_KEYS, UUID_KEY,
    decode_metadata, encode_metadata,
};
pub use ownership::{
    BREADSLICER, Change, Data, Editor, Remap, Violation, check_edit, check_edit_remapped,
};
#[cfg(feature = "fingerprint")]
pub use paint::mesh_fingerprint;
pub use paint::{
    DecodePaintError, EncodePaintError, FINGERPRINT_SIZE, MAX_PAINT_DEPTH, MUST_NOT_TOUCH,
    MUST_TOUCH, PAINT_DETAIL, PAINT_SUPPORTS_BOTH_WAYS, PAINT_SUPPORTS_MUST_NOT_TOUCH,
    PAINT_SUPPORTS_MUST_TOUCH, PaintDocument, PaintNode, PaintPiece, PaintRun, PaintRuns,
    PaintTrees, PaintedTriangle, decode_paint, encode_paint,
};
pub use preview::{
    DecodePreviewsError, EncodePreviewsError, SUPPORT_PREVIEW_TAG, SUPPORT_PREVIEW_VERSION,
    SupportPreview, decode_previews, encode_previews,
};
pub use program::{
    DecodeProgramDataError, EncodeProgramDataError, PROGRAM_TAG, PROGRAM_VERSION, ProgramEntry,
    decode_program_data, encode_program_data, is_program_name,
};
pub use role::{
    DecodeRolesError, EncodeRolesError, ROLE_RAFT, ROLE_SUPPORTS, ROLE_TAG, ROLE_VERSION,
    RoleEntry, decode_roles, encode_roles,
};
pub use scene::{
    DecodeSceneError, EncodeSceneError, Node, NodeKind, SCENE_TAG, SCENE_VERSION, Scene, Transform,
    decode_scene, encode_scene,
};
pub use stl::{ReadStlError, read_stl};
pub use surface::{
    DecodeSurfaceError, EncodeSurfaceError, SURFACE_TAG, SURFACE_VERSION, SurfaceEntry,
    decode_surface, decode_surface_v1, encode_surface,
};
pub use volume::{
    DecodeVolumesError, EncodeVolumesError, VOLUME_MODIFIER, VOLUME_NEGATIVE,
    VOLUME_SUPPORT_BLOCKER, VOLUME_SUPPORT_ENFORCER, VOLUME_TAG, VOLUME_UNCUT, VOLUME_VERSION,
    VolumeEntry, decode_volumes, encode_volumes,
};
