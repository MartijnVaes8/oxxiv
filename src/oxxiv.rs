#![allow(dead_code)]

use std::{
    collections::VecDeque, time::{Duration, Instant}
};

use crate::runner_index::RunnerIndex;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum RunnerId {
    Incremental(u16),
    RNumber(u32), //r9999999 past in een u32
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Faculty {
    TRW,
    RCW,
    LET,
    IRW,
    ARC,
    BRW,
    HIW,
    FEB,
    PPW,
    BIW,
    GNK,
    SOE,
    BKR,
    FSW,
    WET,
    IIW,
    FAR,
    Overige(String),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Programme {
    Wiskunde,
    Fysica,
    Informatica,
    Other(String),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ProgrammeFaculty {
    Programme(Programme),
    Faculty(Faculty),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Man,
    Vrouw,
    Overige,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RunnerData {
    pub name: String,
    pub programme_faculty: Option<ProgrammeFaculty>,
    pub gender: Option<Gender>,
}

impl RunnerData {
    pub fn new(name: impl ToString) -> Self {
        RunnerData { name: name.to_string(), programme_faculty: None, gender: None }
    }

    pub fn has_priority(&self) -> bool {
        self.name == "Snelle Jelle" || self.name == "Rappe Raf"
    }

    pub fn name(&self) -> &String { &self.name }
}

pub struct Lap {
    runner: RunnerId,
    start: Instant,
    end: Instant,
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

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum QueueType {
    Fixed,
    Normal,
    Priority,
}

pub struct Queues<const N: usize> {
    normal: VecDeque<RunnerId>,
    priority: VecDeque<RunnerId>,
    fixed: VecDeque<RunnerId>,
}

impl<const N: usize> Queues<N> {
    pub fn new() -> Self {
        Queues {
            normal: VecDeque::new(),
            priority: VecDeque::new(),
            fixed: VecDeque::with_capacity(N),
        }
    }

    fn shift(&mut self) {
        if let Some(next_fixed_runner) 
            = self.priority.pop_front().or_else(|| self.normal.pop_front()) {
            self.fixed.push_back(next_fixed_runner);
        }
    }

    pub fn push(&mut self, runner: RunnerId, runner_index: &RunnerIndex, priority_active: bool) {
        if self.fixed.len() < N {
            self.fixed.push_back(runner);
        } else if runner_index.get_expect(runner).has_priority() && priority_active {
            self.priority.push_back(runner);
        } else {
            self.normal.push_back(runner);
        }
    }

    pub fn pop(&mut self) -> Option<RunnerId> {
        let first_runner = self.fixed.pop_front();
        self.shift();
        first_runner
    }

    fn get_queue_mut(&mut self, queue_type: QueueType) -> &mut VecDeque<RunnerId> {
        match queue_type {
            QueueType::Normal => &mut self.normal,
            QueueType::Priority => &mut self.priority,
            QueueType::Fixed => &mut self.fixed,
        }
    }

    fn swap_between_queues(&mut self, next_fixed_runner: RunnerId, previous_fixed_runner: RunnerId, priority_active: bool, runner_index: &RunnerIndex) {
        if priority_active && runner_index.get_expect(previous_fixed_runner).has_priority() {
                self.priority.push_front(previous_fixed_runner);
            } else {
                self.normal.push_front(previous_fixed_runner);
            }
                
            self.fixed.push_back(next_fixed_runner);
    }

    pub fn swap(&mut self, queue_type: QueueType, index: usize, forward: bool, priority_active: bool, runner_index: &RunnerIndex) {
        if index == 0 && queue_type.clone() != QueueType::Fixed && forward 
            && let Some(previous_fixed_runner) = self.fixed.pop_back()
            && let Some(next_fixed_runner) = self.get_queue_mut(queue_type.clone()).pop_front()
        {
            self.swap_between_queues(next_fixed_runner, previous_fixed_runner, priority_active, runner_index);

        } else if index == N-1 && queue_type.clone() == QueueType::Fixed && !forward 
            && let Some(previous_fixed_runner) = self.fixed.pop_back() 
            && let Some(next_fixed_runner) = self.priority.pop_front().or_else(|| self.normal.pop_front())
        {
           self.swap_between_queues(next_fixed_runner, previous_fixed_runner, priority_active, runner_index);

        } else {
            // normal swap
            self.get_queue_mut(queue_type.clone()).swap(
                index, 
                match forward {
                    true => index - 1,
                    false => index + 1,
                },
            );
        }
    }

    pub fn remove(&mut self, queue_type: QueueType, index: usize) {
        self.get_queue_mut(queue_type.clone()).remove(index);
        if queue_type.clone() == QueueType::Fixed {
            self.shift();
        }
    }

    pub fn merge_queues(&mut self) {
        self.normal.reserve(self.priority.len());
        while let Some(item) = self.priority.pop_back() {
            self.normal.push_front(item);
        };
    }

    pub fn split_queues(&mut self, runner_index: &RunnerIndex) {
        for _ in 0..self.normal.len() {
            if let Some(runner) = self.normal.pop_front() {
                if runner_index.get_expect(runner).has_priority() {
                    self.priority.push_back(runner);
                } else {
                    self.normal.push_back(runner);
                }
            };
        }

    }

    pub fn fixed(&self) -> Vec<RunnerId> { self.fixed.clone().into() }
    pub fn priority(&self) -> Vec<RunnerId> { self.priority.clone().into() }
    pub fn normal(&self) -> Vec<RunnerId> { self.normal.clone().into() }
    pub const fn fixed_capacity(&self) -> usize { N }
}

impl<const N: usize> Default for Queues<N> {
    fn default() -> Self {
        Self::new()    
    }
}
