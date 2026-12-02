use std::time::{Duration, Instant};

use crate::RunnerId;

#[derive(Clone, Copy)]
pub struct Lap {
    pub runner: RunnerId,
    pub start: Instant,
    pub end: Instant,
}

impl Lap {
    pub fn runner(&self) -> RunnerId { self.runner }

    pub fn duration(&self) -> Duration {
        self.end - self.start
    }
}

#[derive(Clone, Copy)]
pub struct CurrentLap {
    runner: RunnerId,
    start: Instant,
}

impl CurrentLap {
    pub fn new(runner: RunnerId) -> Self {
        Self {
            runner,
            start: Instant::now(),
        }
    }

    pub fn runner(&self) -> RunnerId { self.runner }
    pub fn start(&self) -> Instant { self.start }

    pub fn end(self) -> Lap {
        Lap {
            runner: self.runner,
            start: self.start,
            end: Instant::now(),
        }
    }
}