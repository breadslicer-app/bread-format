# SPDX-FileCopyrightText: 2026 SynrgStudio
# SPDX-License-Identifier: Apache-2.0

"""The PROG chunk: each program's own documents, about the whole file or one
node (SPEC 13). Only the envelope: what a document holds belongs to the
program that wrote it."""

from __future__ import annotations

import re
from dataclasses import dataclass

from ._bytes import Fields
from .errors import Malformed

#: The subject that stands for the whole file in a payload.
FILE = 0xFFFFFFFF

_NAME = re.compile(rb"[a-z][a-z0-9._-]{0,63}")


def is_program_name(name: bytes) -> bool:
    """Whether ``name`` follows the rules of a program name (SPEC 13.1), as
    the PROG, SURF and VOLM entries name their programs."""
    return _NAME.fullmatch(name) is not None


@dataclass(frozen=True)
class ProgramEntry:
    """A PROG entry. ``node`` is the node index it is about, or None for the
    whole file."""

    program: str
    node: int | None
    version: int
    document: bytes


def read_program_data(payload: bytes, node_count: int) -> list[ProgramEntry]:
    """The entries of a PROG payload of version 1 (SPEC 13.2)."""
    f = Fields(payload)
    raw = []
    for _ in range(f.count(17)):
        name = bytes(f.byte_string())
        if not _NAME.fullmatch(name):
            raise Malformed
        raw.append((name, f.u32(), f.u32(), bytes(f.byte_string())))
    f.end()
    seen = set()
    entries = []
    for name, subject, version, document in raw:
        if subject != FILE and subject >= node_count:
            raise Malformed
        if (name, subject) in seen:
            raise Malformed
        seen.add((name, subject))
        entries.append(ProgramEntry(name.decode("ascii"), None if subject == FILE else subject, version, document))
    return entries
