"""Symmetric big-endian stream for the save-format tools.

One description of a record serves both directions. In read mode `Stream(data)` returns what it reads; in write mode
`Stream()` ignores nothing and appends the value it is given. A record is a function `rec(s, d)` that stores each field
in the dict `d`:

    d["x"] = s.i32(d.get("x"))      # read mode: parses; write mode: emits d["x"]

so the same code decodes a file and re-encodes it, and "re-encodes byte for byte" is a test of the description.
Python 3.11+, standard library only. Format notes: spec/save/ (all multi-byte numbers are big-endian).
"""
import struct


class SaveFormatError(Exception):
    pass


class Stream:
    def __init__(self, data=None):
        self.reading = data is not None
        self.data = data if data is not None else None
        self.pos = 0
        self.out = bytearray()

    # ---- bookkeeping
    def left(self):
        return len(self.data) - self.pos

    def at_end(self):
        return self.pos >= len(self.data)

    def result(self):
        return bytes(self.out)

    def _take(self, n):
        if n < 0 or self.pos + n > len(self.data):
            raise SaveFormatError(f"read of {n} bytes at {self.pos} runs past the end ({len(self.data)})")
        b = self.data[self.pos:self.pos + n]
        self.pos += n
        return b

    def _num(self, fmt, size, v):
        if self.reading:
            return struct.unpack(">" + fmt, self._take(size))[0]
        self.out += struct.pack(">" + fmt, v)
        return v

    # ---- numbers
    def u8(self, v=None):
        return self._num("B", 1, v)

    def i8(self, v=None):
        return self._num("b", 1, v)

    def u16(self, v=None):
        return self._num("H", 2, v)

    def i16(self, v=None):
        return self._num("h", 2, v)

    def i32(self, v=None):
        return self._num("i", 4, v)

    def u32(self, v=None):
        return self._num("I", 4, v)

    def i64(self, v=None):
        return self._num("q", 8, v)

    def f32(self, v=None):
        """Floats are kept as their 4 raw bytes (int) so NaN payloads and -0.0 survive; use f32_value() to read one."""
        return self._num("I", 4, v)

    def f64(self, v=None):
        return self._num("Q", 8, v)

    def boolean(self, v=None):
        r = self.u8(None if v is None else (1 if v else 0))
        return r if not self.reading else r  # keep the raw byte: a non-0/1 value must round-trip

    # ---- bytes and strings
    def raw(self, n, v=None):
        if self.reading:
            return bytes(self._take(n))
        if len(v) != n:
            raise SaveFormatError("raw length mismatch")
        self.out += v
        return v

    def rest(self, v=None):
        if self.reading:
            return bytes(self._take(self.left()))
        self.out += v
        return v

    def string(self, v=None):
        """i16 byte length, then UTF-8. Kept as bytes so invalid sequences round-trip; see text()."""
        if self.reading:
            n = self.i16()
            if n < 0:
                raise SaveFormatError("negative string length")
            return bytes(self._take(n)) if n > 0 else b""
        self.i16(len(v))
        self.out += v
        return v

    def mark(self):
        """Current offset in the output (write) or input (read) stream."""
        return self.pos if self.reading else len(self.out)

    def patch_i32(self, at, value):
        self.out[at:at + 4] = struct.pack(">i", value)


def f32_value(raw):
    return struct.unpack(">f", struct.pack(">I", raw))[0]


def f64_value(raw):
    return struct.unpack(">d", struct.pack(">Q", raw))[0]


def text(b):
    return b.decode("utf-8", "replace")


def cond(s, d, key, flag_set, fn):
    """Field `key` is present only if flag_set. fn(s, current_value_or_None) -> value."""
    if flag_set:
        d[key] = fn(s, d.get(key))
