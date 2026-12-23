"""Read a file argument for the exchange routes that take an upload."""

import os
from pathlib import Path


def read_upload(
    file: bytes | str | os.PathLike[str], filename: str | None, *, field: str
) -> tuple[bytes, str]:
    """Read a path, or take bytes with their file name; return the content and the name."""
    if isinstance(file, (bytes, bytearray, memoryview)):
        if not filename:
            raise ValueError(f"filename is required when {field} is bytes")
        return bytes(file), filename
    if isinstance(file, (str, os.PathLike)):
        path = Path(file)
        return path.read_bytes(), filename or path.name
    raise TypeError(f"{field} must be a file path or bytes")
