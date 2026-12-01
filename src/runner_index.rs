use std::{collections::HashMap, sync::atomic::{AtomicU16, Ordering}};

use crate::schema::runner::{RunnerData, RunnerId};

static INC_ID: AtomicU16 = AtomicU16::new(0);

#[derive(Default, Clone)]
pub struct RunnerIndex {
    runners: HashMap<RunnerId, RunnerData>
}


impl RunnerIndex {
    pub fn new_incremental(&mut self, data: RunnerData) -> RunnerId {
        let id = RunnerId::Incremental(
            INC_ID.fetch_add(1, Ordering::SeqCst)
        );
        assert!(!self.runners.contains_key(&id));
        self.runners.insert(id, data);
        id
    }

    pub fn new_rnumber(&mut self, data: RunnerData, rnummer: u32) -> RunnerId {
        let id = RunnerId::RNumber(rnummer);
        debug_assert!(!self.runners.contains_key(&id));
        self.runners.insert(id, data);
        id
    }

    pub fn exists(&self, id: &RunnerId) -> bool {
        self.runners.contains_key(id)
    }

    pub fn get(&self, id: RunnerId) -> Option<&RunnerData> {
        self.runners.get(&id)
    }

    pub fn get_expect(&self, id: RunnerId) -> &RunnerData {
        self.get(id).expect("Invalid RunnerId")
    }
}