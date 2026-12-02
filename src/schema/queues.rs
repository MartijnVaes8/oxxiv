use std::collections::VecDeque;

use crate::RunnerId;
use crate::runner_index::RunnerIndex;
use crate::ALLOW_RUNNERS_TO_QUEUE_MULTIPLE_TIMES;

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

    // Add the first priority runner to the fixzed queue, if there is no, add the first normal runner
    fn shift(&mut self) {
        if let Some(next_fixed_runner) 
            = self.priority.pop_front().or_else(|| self.normal.pop_front()) {
            self.fixed.push_back(next_fixed_runner);
        }
    }

    // Add a runner to the correct queue
    pub fn push(&mut self, runner: RunnerId, runner_index: &RunnerIndex, priority_active: bool) {
        if !ALLOW_RUNNERS_TO_QUEUE_MULTIPLE_TIMES && (self.fixed.contains(&runner) || self.normal.contains(&runner) || self.priority.contains(&runner)) {
            // Do nothing
        } else if self.fixed.len() < N {
            self.fixed.push_back(runner);
        } else if runner_index.get_expect(runner).has_priority() && priority_active {
            self.priority.push_back(runner);
        } else {
            self.normal.push_back(runner);
        }
    }

    // Pop the first runner of the fixed queue, 
    // calls self.shift(),
    // returns the popped runner
    pub fn pop(&mut self) -> Option<RunnerId> {
        let first_runner = self.fixed.pop_front();
        self.shift();
        first_runner
    }

    // Get mutable instance of a queue given the queue type
    fn get_queue_mut(&mut self, queue_type: QueueType) -> &mut VecDeque<RunnerId> {
        match queue_type {
            QueueType::Normal => &mut self.normal,
            QueueType::Priority => &mut self.priority,
            QueueType::Fixed => &mut self.fixed,
        }
    }

    // Swap runner between the fixed queue and another queue
    fn swap_between_queues(&mut self, next_fixed_runner: RunnerId, previous_fixed_runner: RunnerId, priority_active: bool, runner_index: &RunnerIndex) {
        if priority_active && runner_index.get_expect(previous_fixed_runner).has_priority() {
                self.priority.push_front(previous_fixed_runner);
            } else {
                self.normal.push_front(previous_fixed_runner);
            }
                
            self.fixed.push_back(next_fixed_runner);
    }

    // Swap an instance of runner in a queue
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

    pub fn swap2(&mut self, queue_type: QueueType, index_1: usize, index_2: usize) {
        self.get_queue_mut(queue_type.clone()).swap(index_1, index_2);
    }

    // Remove a runner from a queue
    pub fn remove(&mut self, queue_type: QueueType, index: usize) {
        self.get_queue_mut(queue_type.clone()).remove(index);
        if queue_type.clone() == QueueType::Fixed {
            self.shift();
        }
    }

    // give someone from the normal queue priority, placing them at the back of the priority queue
    pub fn give_priority(&mut self, index: usize) {
        if let Some(runner) = self.normal.remove(index) {
            self.priority.push_back(runner);
        }
    }

    pub fn remove_priority(&mut self, index: usize) {
        if let Some(runner) = self.priority.remove(index) {
            self.normal.push_back(runner);
        }
    }

    // Merge normal and priority queues by prepending the rpiority queue to the normal queue
    pub fn merge_queues(&mut self) {
        self.normal.reserve(self.priority.len());
        while let Some(item) = self.priority.pop_back() {
            self.normal.push_front(item);
        };
    }

    // Split the normal queue into a normal and priority queue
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

    // Getters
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