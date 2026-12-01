# SPDX-FileCopyrightText: 2026 SynrgStudio
# SPDX-License-Identifier: Apache-2.0

"""The reader against every conformance file (conformance/README.md)."""

from __future__ import annotations

import hashlib
import json
import unittest
from pathlib import Path

from bread_format import BreadError, Mesh, read_file

CONFORMANCE = Path(__file__).resolve().parents[2] / "conformance"


def cases(folder: str):
    for path in sorted((CONFORMANCE / folder).glob("*.bread")):
        yield path.stem, path.read_bytes(), json.loads(path.with_suffix(".json").read_text("utf-8"))


def meta(m):
    return None if m is None else {"name": m.name, "comment": m.comment}


def mesh_json(mesh: Mesh):
    return {
        "meta": meta(mesh.meta),
        "vertex_count": mesh.vertex_count,
        "triangle_count": mesh.triangle_count,
        "vertices_sha256": hashlib.sha256(mesh.vertex_bytes()).hexdigest(),
        "triangles_sha256": hashlib.sha256(mesh.triangle_bytes()).hexdigest(),
    }


def transform_json(t):
    return None if t is None else {"linear": [list(r) for r in t[:3]], "translation": list(t[3])}


def node_json(node):
    out = {"kind": node.kind, "meta": meta(node.meta)}
    out["transform"] = transform_json(node.transform)
    if node.kind == "group":
        out["children"] = list(node.children)
    elif node.kind == "leaf":
        out["mesh"] = node.mesh
    elif node.kind == "shared leaf":
        out["resource"] = node.resource
    else:
        out["subtree"] = node.subtree
    return out


def blob(data):
    return None if data is None else {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def document(entry, key="generator"):
    return {
        key: getattr(entry, key),
        "version": entry.version,
        "document_size": len(entry.document),
        "document_sha256": hashlib.sha256(entry.document).hexdigest(),
    }


def file_json(bread) -> dict:
    scene = bread.scene
    return {
        "meta": meta(scene.meta),
        "meshes": [mesh_json(m) for m in bread.meshes],
        "mesh_resources": list(scene.mesh_resources),
        "nodes": [node_json(n) for n in scene.nodes],
        "subtrees": list(scene.subtrees),
        "roots": list(scene.roots),
        "settings": blob(bread.settings),
        "supports": [{"model": e.model, "support": e.part, **document(e)} for e in bread.supports],
        "hollows": [{"model": e.model, "original": e.part, **document(e)} for e in bread.hollows],
        "thumbnail": blob(bread.thumbnail),
        "support_previews": [{"leaf": leaf, "mesh": mesh_json(m)} for leaf, m in bread.support_previews.items()],
        "surface": [
            {
                "program": p.program,
                "leaf": p.leaf,
                "kind": p.kind,
                "version": p.version,
                "document_size": len(p.document),
                "document_sha256": hashlib.sha256(p.document).hexdigest(),
                "paint": paint_json(p.pieces(leaf_mesh(bread, p.leaf))),
            }
            for p in bread.surface
        ],
        "roles": [{"leaf": r.leaf, "role": r.role} for r in bread.roles],
        "metadata": [{"subject": m.node, "key": m.key, "value": meta_value(m)} for m in bread.metadata],
        "program_data": [
            {
                "program": p.program,
                "subject": p.node,
                "version": p.version,
                "document_size": len(p.document),
                "document_sha256": hashlib.sha256(p.document).hexdigest(),
            }
            for p in bread.program_data
        ],
        "volumes": [
            {
                "model": v.model,
                "kind": v.kind,
                "mesh": v.mesh,
                "name": v.name,
                "transform": transform_json(v.transform),
                **document(v, "program"),
            }
            for v in bread.volumes
        ],
    }


def leaf_mesh(bread, leaf):
    return bread.meshes[bread.scene.mesh_of(leaf)]


def paint_json(pieces):
    if pieces is None:
        return None
    return [
        {"triangle": t, "pieces": [{"corners": [list(c) for c in corners], "value": v} for corners, v in p]}
        for t, p in pieces
    ]


def meta_value(entry):
    if entry.uuid is not None:
        h = entry.uuid.hex()
        return f"{h[:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:]}"
    if entry.text is not None:
        return entry.text
    return blob(entry.value)


class Valid(unittest.TestCase):
    def test_every_valid_file_reads_as_its_json_says(self):
        count = 0
        for name, data, want in cases("valid"):
            with self.subTest(name):
                got = file_json(read_file(data))
                want = {k: v for k, v in want.items() if k != "description"}
                self.assertEqual(got, want)
            count += 1
        self.assertTrue(count, "no valid files found")


class Invalid(unittest.TestCase):
    def test_every_invalid_file_is_refused_for_its_reason(self):
        count = 0
        for name, data, want in cases("invalid"):
            with self.subTest(name):
                with self.assertRaises(BreadError) as caught:
                    read_file(data)
                self.assertEqual((caught.exception.reason, caught.exception.chunk), (want["reason"], want["chunk"]))
            count += 1
        self.assertTrue(count, "no invalid files found")


if __name__ == "__main__":
    unittest.main()
