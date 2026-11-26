#![allow(dead_code)]

use std::{collections::HashMap, sync::atomic::{AtomicU16, Ordering}};

use crate::oxxiv::*;

static INC_ID: AtomicU16 = AtomicU16::new(0);

pub struct LoperIndex {
    lopers: HashMap<LoperId, LoperData>
}


impl LoperIndex {
    pub fn nieuw_incrementeel(&mut self, data: LoperData) -> LoperId {
        let id = LoperId::Incrementeel(
            INC_ID.fetch_add(1, Ordering::SeqCst)
        );
        assert!(!self.lopers.contains_key(&id));
        self.lopers.insert(id, data);
        id
    }

    pub fn nieuw_rnummer(&mut self, data: LoperData, rnummer: u32) -> LoperId {
        let id = LoperId::RNummer(rnummer);
        debug_assert!(!self.lopers.contains_key(&id));
        self.lopers.insert(id, data);
        id
    }

    pub fn get(&self, id: LoperId) -> Option<&LoperData> {
        self.lopers.get(&id)
    }
}

impl Default for LoperIndex {
    fn default() -> Self {
        LoperIndex { lopers: HashMap::new() }
    }
}