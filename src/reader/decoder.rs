use std::{
    io::{BufRead, ErrorKind, Result as IoResult},
    slice,
};

use super::encoding::Encoding;

pub struct Decoder<R> {
    inner: R,
    read_buf: Vec<u8>,
    // Only used for UTF-16/invalid UTF-8 encoded data
    decode_buf: String,
    encoding: Encoding,
}

impl<R: BufRead> Decoder<R> {
    pub fn new(mut inner: R) -> IoResult<Self> {
        Ok(Self {
            encoding: Self::read_bom(&mut inner)?,
            read_buf: Vec::new(),
            decode_buf: String::new(),
            inner,
        })
    }

    fn read_bom(reader: &mut R) -> IoResult<Encoding> {
        let buf = loop {
            let available = match reader.fill_buf() {
                Ok(n) => n,
                Err(ref err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            };

            let len = available.len();

            if len >= 3 || len == 0 {
                break available;
            }

            reader.consume(len);
        };

        let (encoding, consumed) = Encoding::from_bom(buf);
        reader.consume(consumed);

        Ok(encoding)
    }

    pub fn read_line(&mut self) -> IoResult<Option<&str>> {
        self.read_buf.clear();

        loop {
            let read = self.inner.read_until(b'\n', &mut self.read_buf)?;

            if read == 0 {
                return if self.read_buf.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(self.curr_line()))
                };
            }

            let is_delimiter = match self.encoding {
                Encoding::Utf8 => true,
                // UTF-16LE encodes '\n' as [0x0A, 0x00], so a delimiter has
                // its b'\n' at an even index. The trailing b'\0' has not been
                // read yet, so we need to peek at it to confirm the delimiter
                // and to keep the stream aligned for the next line.
                Encoding::Utf16LE => {
                    if self.read_buf.len().is_multiple_of(2) {
                        // The b'\n' is the high byte of a code unit, e.g.
                        // part of U+0A28: not a delimiter.
                        continue;
                    }

                    let mut next = 0;

                    // A read of 0 bytes means EOF: the trailing code unit
                    // is incomplete, which is fine for a malformed file.
                    if self.inner.read(slice::from_mut(&mut next))? == 1 {
                        self.read_buf.push(next);
                    }

                    self.read_buf.ends_with(b"\n\0")
                }
                // UTF-16BE encodes '\n' as [0x00, 0x0A], so a delimiter has
                // its b'\n' at an odd index and is fully contained in the
                // buffer already.
                Encoding::Utf16BE => {
                    self.read_buf.len().is_multiple_of(2) && self.read_buf.ends_with(b"\0\n")
                }
            };

            if is_delimiter {
                return Ok(Some(self.curr_line()));
            }
        }
    }

    pub fn curr_line(&mut self) -> &str {
        self.encoding
            .decode(&self.read_buf, &mut self.decode_buf)
            .trim_end()
    }
}
