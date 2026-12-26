pub struct StateWriter {
    buf: Vec<u8>,
}

impl StateWriter {
    pub fn new(magic: &[u8; 8]) -> Self {
        let mut buf = Vec::with_capacity(64 * 1024);
        buf.extend_from_slice(magic);
        Self { buf }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(u8::from(v));
    }

    pub fn write_u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_usize(&mut self, v: usize) {
        self.buf.extend_from_slice(&(v as u64).to_le_bytes());
    }

    pub fn write_bytes(&mut self, slice: &[u8]) {
        self.buf.extend_from_slice(slice);
    }

    pub fn write_u16_slice(&mut self, slice: &[u16]) {
        for &v in slice {
            self.write_u16(v);
        }
    }

    pub fn write_u32_slice(&mut self, slice: &[u32]) {
        for &v in slice {
            self.write_u32(v);
        }
    }
}

pub struct StateReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> StateReader<'a> {
    pub fn new(buf: &'a [u8], expected_magic: &[u8; 8]) -> Option<Self> {
        if buf.len() < 8 || &buf[..8] != expected_magic {
            return None;
        }
        Some(Self { buf, pos: 8 })
    }

    pub fn is_eof(&self) -> bool {
        self.pos == self.buf.len()
    }

    pub fn read_u8(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    pub fn read_bool(&mut self) -> Option<bool> {
        Some(self.read_u8()? != 0)
    }

    pub fn read_u16(&mut self) -> Option<u16> {
        let bytes: [u8; 2] = self.buf.get(self.pos..self.pos + 2)?.try_into().ok()?;
        self.pos += 2;
        Some(u16::from_le_bytes(bytes))
    }

    pub fn read_u32(&mut self) -> Option<u32> {
        let bytes: [u8; 4] = self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?;
        self.pos += 4;
        Some(u32::from_le_bytes(bytes))
    }

    pub fn read_usize(&mut self) -> Option<usize> {
        let bytes: [u8; 8] = self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?;
        self.pos += 8;
        Some(u64::from_le_bytes(bytes) as usize)
    }

    pub fn read_bytes_into(&mut self, dst: &mut [u8]) -> Option<()> {
        let src = self.buf.get(self.pos..self.pos + dst.len())?;
        dst.copy_from_slice(src);
        self.pos += dst.len();
        Some(())
    }

    pub fn read_u16_slice_into(&mut self, dst: &mut [u16]) -> Option<()> {
        for slot in dst.iter_mut() {
            *slot = self.read_u16()?;
        }
        Some(())
    }

    pub fn read_u32_slice_into(&mut self, dst: &mut [u32]) -> Option<()> {
        for slot in dst.iter_mut() {
            *slot = self.read_u32()?;
        }
        Some(())
    }
}
