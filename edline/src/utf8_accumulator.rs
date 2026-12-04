//-----------------------------------------------------------------------------
// Utf8Accumulator
//-----------------------------------------------------------------------------
pub struct Utf8Accumulator {
    buf: [u8; 8],
    ibyte: u8,
    ibyte_end: u8,
}

impl Utf8Accumulator {
    pub fn new() -> Self {
        Self { buf: [0; 8], ibyte: 0, ibyte_end: 0 }
    }

    pub fn reset(&mut self) {
        self.ibyte = 0;
        self.ibyte_end = 0;
    }

    pub fn push(&mut self, byte: u8) -> bool {
        if self.ibyte == 0 {
            self.buf[0] = byte;
            self.ibyte = 1;
            if byte & 0b1000_0000 == 0b0000_0000 {
                self.ibyte_end = 1;
                return true;
            } else if byte & 0b1110_0000 == 0b1100_0000 {
                self.ibyte_end = 2;
            } else if byte & 0b1111_0000 == 0b1110_0000 {
                self.ibyte_end = 3;
            } else if byte & 0b1111_1000 == 0b1111_0000 {
                self.ibyte_end = 4;
            } else {
                self.reset();
            };
        } else if byte & 0b1100_0000 == 0b1000_0000 {
            self.buf[self.ibyte as usize] = byte;
            self.ibyte += 1;
            return self.ibyte == self.ibyte_end;
        } else {
            self.reset();
        }
        false
    }

    pub fn get_result(&self) -> &str {
        unsafe { core::str::from_utf8_unchecked(&self.buf[..self.ibyte_end as usize]) }
    }
}
