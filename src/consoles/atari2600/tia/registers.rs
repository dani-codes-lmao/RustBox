use crate::state_codec::{StateReader, StateWriter};

pub struct TiaRegisters {
    pub vsync: u8,
    pub vblank: u8,
    pub nusiz0: u8,
    pub nusiz1: u8,
    pub colup0: u8,
    pub colup1: u8,
    pub colupf: u8,
    pub colubk: u8,
    pub ctrlpf: u8,
    pub refp0: bool,
    pub refp1: bool,
    pub pf0: u8,
    pub pf1: u8,
    pub pf2: u8,
    pub grp0: u8,
    pub grp0_old: u8,
    pub grp1: u8,
    pub grp1_old: u8,
    pub enam0: bool,
    pub enam1: bool,
    pub enabl: bool,
    pub enabl_old: bool,
    pub hmp0: i8,
    pub hmp1: i8,
    pub hmm0: i8,
    pub hmm1: i8,
    pub hmbl: i8,
    pub vdelp0: bool,
    pub vdelp1: bool,
    pub vdelbl: bool,
    pub resmp0: bool,
    pub resmp1: bool,
    // Collision latches: [CXM0P, CXM1P, CXP0FB, CXP1FB, CXM0FB, CXM1FB, CXBLPF, CXPPMM]
    pub collisions: [u8; 8],
}

impl Default for TiaRegisters {
    fn default() -> Self {
        Self::new()
    }
}

impl TiaRegisters {
    pub fn new() -> Self {
        Self {
            vsync: 0,
            vblank: 0,
            nusiz0: 0,
            nusiz1: 0,
            colup0: 0,
            colup1: 0,
            colupf: 0,
            colubk: 0,
            ctrlpf: 0,
            refp0: false,
            refp1: false,
            pf0: 0,
            pf1: 0,
            pf2: 0,
            grp0: 0,
            grp0_old: 0,
            grp1: 0,
            grp1_old: 0,
            enam0: false,
            enam1: false,
            enabl: false,
            enabl_old: false,
            hmp0: 0,
            hmp1: 0,
            hmm0: 0,
            hmm1: 0,
            hmbl: 0,
            vdelp0: false,
            vdelp1: false,
            vdelbl: false,
            resmp0: false,
            resmp1: false,
            collisions: [0; 8],
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    pub fn decode_hm(val: u8) -> i8 {
        // Upper 4 bits signed (-8..=+7); positive values move left on TIA
        (val as i8) >> 4
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        w.write_u8(self.vsync);
        w.write_u8(self.vblank);
        w.write_u8(self.nusiz0);
        w.write_u8(self.nusiz1);
        w.write_u8(self.colup0);
        w.write_u8(self.colup1);
        w.write_u8(self.colupf);
        w.write_u8(self.colubk);
        w.write_u8(self.ctrlpf);
        w.write_bool(self.refp0);
        w.write_bool(self.refp1);
        w.write_u8(self.pf0);
        w.write_u8(self.pf1);
        w.write_u8(self.pf2);
        w.write_u8(self.grp0);
        w.write_u8(self.grp0_old);
        w.write_u8(self.grp1);
        w.write_u8(self.grp1_old);
        w.write_bool(self.enam0);
        w.write_bool(self.enam1);
        w.write_bool(self.enabl);
        w.write_bool(self.enabl_old);
        w.write_u8(self.hmp0 as u8);
        w.write_u8(self.hmp1 as u8);
        w.write_u8(self.hmm0 as u8);
        w.write_u8(self.hmm1 as u8);
        w.write_u8(self.hmbl as u8);
        w.write_bool(self.vdelp0);
        w.write_bool(self.vdelp1);
        w.write_bool(self.vdelbl);
        w.write_bool(self.resmp0);
        w.write_bool(self.resmp1);
        w.write_bytes(&self.collisions);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        let (
            Some(vsync),
            Some(vblank),
            Some(nusiz0),
            Some(nusiz1),
            Some(colup0),
            Some(colup1),
            Some(colupf),
            Some(colubk),
            Some(ctrlpf),
            Some(refp0),
            Some(refp1),
            Some(pf0),
            Some(pf1),
            Some(pf2),
            Some(grp0),
            Some(grp0_old),
            Some(grp1),
            Some(grp1_old),
            Some(enam0),
            Some(enam1),
            Some(enabl),
            Some(enabl_old),
            Some(hmp0),
            Some(hmp1),
            Some(hmm0),
            Some(hmm1),
            Some(hmbl),
            Some(vdelp0),
            Some(vdelp1),
            Some(vdelbl),
            Some(resmp0),
            Some(resmp1),
        ) = (
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_bool(),
            r.read_bool(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
        )
        else {
            return false;
        };

        if r.read_bytes_into(&mut self.collisions).is_none() {
            return false;
        }

        self.vsync = vsync;
        self.vblank = vblank;
        self.nusiz0 = nusiz0;
        self.nusiz1 = nusiz1;
        self.colup0 = colup0;
        self.colup1 = colup1;
        self.colupf = colupf;
        self.colubk = colubk;
        self.ctrlpf = ctrlpf;
        self.refp0 = refp0;
        self.refp1 = refp1;
        self.pf0 = pf0;
        self.pf1 = pf1;
        self.pf2 = pf2;
        self.grp0 = grp0;
        self.grp0_old = grp0_old;
        self.grp1 = grp1;
        self.grp1_old = grp1_old;
        self.enam0 = enam0;
        self.enam1 = enam1;
        self.enabl = enabl;
        self.enabl_old = enabl_old;
        self.hmp0 = hmp0 as i8;
        self.hmp1 = hmp1 as i8;
        self.hmm0 = hmm0 as i8;
        self.hmm1 = hmm1 as i8;
        self.hmbl = hmbl as i8;
        self.vdelp0 = vdelp0;
        self.vdelp1 = vdelp1;
        self.vdelbl = vdelbl;
        self.resmp0 = resmp0;
        self.resmp1 = resmp1;
        true
    }
}
