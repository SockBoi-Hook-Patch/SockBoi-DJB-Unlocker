import struct
import pytest
from cookierun_djb.core import DjbError, parse_records, parse_records_columnar

def s(value):
    b = value.encode()
    return struct.pack("<I", len(b)) + b

def test_empty_record_table():
    assert parse_records(struct.pack("<I", 0)) == {}

def test_one_record():
    data = struct.pack("<II", 1, 1) + s("key") + s("value") + s("record")
    assert parse_records(data) == {"record": {"key": "value"}}

def test_truncated_record_rejected():
    with pytest.raises(DjbError): parse_records(b"\x01\0\0\0")

def test_duplicate_field_rejected():
    data = struct.pack("<II", 1, 2) + s("k") + s("a") + s("k") + s("b") + s("r")
    with pytest.raises(DjbError): parse_records(data)

# --- columnar layout (container version >= 0x0201) ---

def _columnar(cols, rows, keys=None):
    out = struct.pack("<I", len(cols)) + b"".join(s(c) for c in cols)
    out += struct.pack("<I", len(rows))
    for i, row in enumerate(rows):
        out += b"".join(s(v) for v in row)
        if keys is not None:
            out += s(keys[i])
    return out

def test_columnar_key_from_first_column():
    data = _columnar(["id", "val"], [["0", "a"], ["1", "b"]])
    assert parse_records(data, version=0x0201) == {
        "0": {"id": "0", "val": "a"}, "1": {"id": "1", "val": "b"}}

def test_columnar_trailing_key():
    data = _columnar(["gem", "grade"], [["100", "S"]], keys=["1"])
    assert parse_records_columnar(data) == {"1": {"gem": "100", "grade": "S"}}

def test_columnar_keyless_list():
    data = _columnar([], [[], []], keys=["alice", "bob"])
    assert parse_records(data, version=0x0201) == {"alice": {}, "bob": {}}

def test_columnar_empty_table():
    assert parse_records(struct.pack("<II", 0, 0), version=0x0201) == {}

def test_columnar_duplicate_keys_fall_back_to_index():
    data = _columnar(["id", "v"], [["x", "1"], ["x", "2"]])
    assert parse_records(data, version=0x0201) == {
        "1": {"id": "x", "v": "1"}, "2": {"id": "x", "v": "2"}}

def test_columnar_shape_mismatch_rejected():
    bad = struct.pack("<I", 2) + s("a") + s("b") + struct.pack("<I", 1) + s("only-one")
    with pytest.raises(DjbError): parse_records_columnar(bad)
