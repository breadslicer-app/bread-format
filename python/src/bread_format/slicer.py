# SPDX-FileCopyrightText: 2026 SynrgStudio
# SPDX-License-Identifier: Apache-2.0

"""The chunks a slicer adds: the application chunks PROJ, SUPP and HOLW
(SPEC 7.3), support previews, SPRV (SPEC 9), surface paint, SURF (SPEC 10),
and volumes, VOLM (SPEC 14). Of the application chunks and the volumes only
the envelopes: what a document holds belongs to the program that wrote it.
Surface paint documents are read here too (SPEC 10.1)."""

from __future__ import annotations

import hashlib
import struct
from dataclasses import dataclass

from ._bytes import Fields
from .errors import Malformed
from .program import is_program_name
from .scene import _transform


@dataclass(frozen=True)
class Entry:
    """A SUPP or HOLW entry. ``part`` is the support leaf's node index in
    SUPP, and the original's mesh index in HOLW."""

    model: int
    part: int
    generator: str
    version: int
    document: bytes


def read_entries(payload: bytes) -> list[Entry]:
    """The entries of a SUPP or HOLW payload of version 2."""
    f = Fields(payload)
    entries = []
    for _ in range(f.count(20)):
        model = f.u32()
        part = f.u32()
        generator = f.text()
        version = f.u32()
        entries.append(Entry(model, part, generator, version, bytes(f.byte_string())))
    f.end()
    return entries


@dataclass(frozen=True)
class Preview:
    """A support preview: the support leaf, and its mesh's version 1 payload."""

    leaf: int
    mesh: bytes


def read_previews(payload: bytes) -> list[Preview]:
    """The previews of a SPRV payload of version 1, their meshes still
    encoded."""
    f = Fields(payload)
    previews = []
    for _ in range(f.count(8)):
        leaf = f.u32()
        previews.append(Preview(leaf, bytes(f.byte_string())))
    f.end()
    return previews


@dataclass(frozen=True)
class Paint:
    """A SURF entry: one mask over the triangles of one leaf's mesh, of the
    program ``program``. ``program`` is None for an entry of chunk version 1,
    which names no program."""

    program: str | None
    leaf: int
    kind: int  # 0 detail, 1 supports must touch, 2 supports must not touch, 3 both ways
    version: int
    document: bytes

    def values(self, mesh) -> bytes | None:
        """The value of every triangle of ``mesh`` for a version 1 document,
        or None when the entry is to be treated as absent (SPEC 10.2), or is
        not of version 1."""
        if self.version != 1:
            return None
        pieces = self.pieces(mesh)
        if pieces is None:
            return None
        values = bytearray(mesh.triangle_count)
        for triangle, [(_, value)] in pieces:
            values[triangle] = value
        return bytes(values)

    def pieces(self, mesh) -> list[tuple[int, list[tuple[Corners, int]]]] | None:
        """The triangles of ``mesh`` with a value other than 0 somewhere, in
        order, each with its pieces: their corners, as weights over the
        triangle's corners, and their values. A triangle of a version 1
        document is one piece. None when the entry is to be treated as absent
        (SPEC 10.2): a reserved kind, a document version other than 1 or 2, a
        malformed document, one painted on another mesh, runs that do not
        cover the mesh, or kind 3 with a value above 2."""
        if self.kind > 3:
            return None
        try:
            f = Fields(self.document)
            triangle_count = f.u32()
            fingerprint = bytes(f.take(48))
            if self.version == 1:
                runs = [(f.u32(), f.u8()) for _ in range(f.count(5))]
                f.end()
                if sum(length for length, _ in runs) != triangle_count:
                    return None
                painted, triangle = [], 0
                for length, value in runs:
                    if value:
                        painted += [(t, [(WHOLE, value)]) for t in range(triangle, triangle + length)]
                    triangle += length
            elif self.version == 2:
                painted = _read_trees(f, triangle_count)
            else:
                return None
        except Malformed:
            return None
        if triangle_count != mesh.triangle_count or fingerprint != fingerprint_of(mesh):
            return None
        if self.kind == 3 and any(value > 2 for _, pieces in painted for _, value in pieces):
            return None
        return [(t, pieces) for t, pieces in painted if any(value for _, value in pieces)]


Corners = tuple[tuple[float, float, float], tuple[float, float, float], tuple[float, float, float]]
WHOLE: Corners = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
MAX_DEPTH = 32


def _read_trees(f: Fields, triangle_count: int) -> list[tuple[int, list[tuple[Corners, int]]]]:
    """The painted triangles of a version 2 document and their pieces (SPEC
    10.1), after the triangle count and the fingerprint."""
    triangles = []
    for i in range(f.count(4)):
        gap = f.u32()
        if i and gap == 0:
            raise Malformed("a gap of 0 after the first painted triangle")
        index = gap + (triangles[-1] if triangles else 0)
        if index >= triangle_count:
            raise Malformed("a painted triangle past the mesh")
        triangles.append(index)
    stream = bytes(f.byte_string())
    f.end()
    groups = _Groups(stream)
    painted = [(index, _tree(groups)) for index in triangles]
    # The stream ends with the last tree; the unused half of a last byte is 0.
    if (groups.next + 1) // 2 != len(stream) or (groups.next % 2 and stream[-1] >> 4):
        raise Malformed("the tree stream goes on after the last tree")
    return painted


class _Groups:
    """The 4-bit groups of a bit stream, the first in the low half of a byte."""

    def __init__(self, stream: bytes) -> None:
        self.stream = stream
        self.next = 0

    def take(self) -> int:
        if self.next // 2 >= len(self.stream):
            raise Malformed("the tree stream ends inside a tree")
        byte = self.stream[self.next // 2]
        self.next += 1
        return byte >> 4 if self.next % 2 == 0 else byte & 15


def _mid(a, b):
    return tuple(0.5 * (x + y) for x, y in zip(a, b))


def _tree(groups: _Groups) -> list[tuple[Corners, int]]:
    """One tree's pieces, depth first, each node's children first to last."""

    def node(corners: Corners, depth: int) -> list[tuple[Corners, int]]:
        if depth > MAX_DEPTH:
            raise Malformed("a paint tree deeper than 32")
        g = groups.take()
        sides, high = g % 4, g // 4
        if sides == 0:
            value = high
            if high == 3:
                while True:
                    more = groups.take()
                    value += more
                    if value > 255:
                        raise Malformed("a paint value above 255")
                    if more != 15:
                        break
            return [(corners, value)]
        if high == 3:
            raise Malformed("special corner 3")
        p0, p1, p2 = corners[high], corners[(high + 1) % 3], corners[(high + 2) % 3]
        m01, m12, m20 = _mid(p0, p1), _mid(p1, p2), _mid(p2, p0)
        children = {
            1: [(p0, p1, m12), (m12, p2, p0)],
            2: [(p0, m01, m20), (m01, p1, m20), (p1, p2, m20)],
            3: [(p0, m01, m20), (m01, p1, m12), (m12, p2, m20), (m01, m12, m20)],
        }[sides]
        # The stream holds the last child first.
        stored = [node(c, depth + 1) for c in reversed(children)]
        return [piece for child in reversed(stored) for piece in child]

    return node(WHOLE, 0)


def read_paint(version: int, payload: bytes) -> list[Paint]:
    """The entries of a SURF payload of version 1 or 2. Version 2 starts
    each entry with the name of its program."""
    f = Fields(payload)
    entries = []
    for _ in range(f.count(18 if version == 2 else 13)):
        program = None
        if version == 2:
            name = bytes(f.byte_string())
            if not is_program_name(name):
                raise Malformed
            program = name.decode("ascii")
        leaf = f.u32()
        kind = f.u8()
        document_version = f.u32()
        entries.append(Paint(program, leaf, kind, document_version, bytes(f.byte_string())))
    f.end()
    return entries


@dataclass(frozen=True)
class Role:
    """A ROLE entry: a leaf that is not a model (SPEC 11)."""

    leaf: int
    role: int  # 1 supports, 2 a raft; other values are reserved and mean a model

    @property
    def is_known(self) -> bool:
        return self.role in (1, 2)


def read_roles(payload: bytes) -> list[Role]:
    """The entries of a ROLE payload of version 1."""
    f = Fields(payload)
    entries = [Role(f.u32(), f.u8()) for _ in range(f.count(5))]
    f.end()
    return entries


@dataclass(frozen=True)
class Volume:
    """A VOLM entry: a mesh that acts on a model without printing (SPEC 14).
    ``transform`` takes the mesh to the model leaf's own space, None for the
    identity."""

    model: int
    kind: int  # 1 enforcer, 2 blocker, 3 modifier, 4 negative, 5 the model before the cut
    mesh: int
    name: str | None
    transform: tuple | None
    program: str
    version: int
    document: bytes

    @property
    def is_known(self) -> bool:
        return 1 <= self.kind <= 5

    @property
    def is_volume(self) -> bool:
        """Kinds 1 to 4, whose mesh never prints."""
        return 1 <= self.kind <= 4


def read_volumes(payload: bytes) -> list[Volume]:
    """The entries of a VOLM payload of version 1."""
    f = Fields(payload)
    entries = []
    for _ in range(f.count(24)):
        model = f.u32()
        kind = f.u8()
        mesh = f.u32()
        name = f.optional_text()
        transform = _transform(f) if f.flag() else None
        program = bytes(f.byte_string())
        if not is_program_name(program):
            raise Malformed
        version = f.u32()
        entries.append(
            Volume(model, kind, mesh, name, transform, program.decode("ascii"), version, bytes(f.byte_string()))
        )
    f.end()
    return entries


def fingerprint_of(mesh) -> bytes:
    """The SHA-384 digest that names a mesh (SPEC 10.1)."""
    digest = hashlib.sha384()
    digest.update(struct.pack("<Q", mesh.vertex_count))
    digest.update(mesh.vertex_bytes())
    digest.update(struct.pack("<Q", mesh.triangle_count))
    digest.update(mesh.triangle_bytes())
    return digest.digest()
