use std::{collections::HashMap, time::Duration};

use crate::{schema::{lap::Lap, runner::{RunnerData, RunnerId}}};

pub enum Filter<'a> {
    Runner(&'a RunnerId),
    Runners(&'a Vec<&'a RunnerId>),
}

pub trait LapIndex {
    fn filter_bool(&self, query: Filter, negate: bool) -> Vec<Lap>;
    fn filter(&self, query: Filter) -> Vec<Lap>;
    fn exclude(&self, query: Filter) -> Vec<Lap>;
    fn fastest_lap(&self) -> Option<&Lap>;
    fn most_laps(&self) -> Option<RunnerId>;
}

impl LapIndex for [Lap] {
    fn filter_bool(&self, query: Filter, negate: bool) -> Vec<Lap> {
        match query {
            Filter::Runner(runner) => self.iter().filter(|lap| &lap.runner() == runner && !negate).cloned().collect(),
            Filter::Runners(runners) => self.iter().filter(|lap| runners.contains(&&lap.runner()) && !negate).cloned().collect()
        }
    }

    fn filter(&self, query: Filter) -> Vec<Lap> {
        self.filter_bool(query, false)
    }

    fn exclude(&self, query: Filter) -> Vec<Lap> {
        self.filter_bool(query, true)
    }

    fn fastest_lap(&self) -> Option<&Lap> {
        self.iter().min_by(|a,b| a.duration().cmp(&b.duration()))
    }

    fn most_laps(&self) -> Option<RunnerId> {
        let mut counts: HashMap<RunnerId,usize> = HashMap::new();
        for lap in self {
            *counts.entry(lap.runner()).or_default() += 1;
        };

        self.iter()
            .fold(HashMap::<RunnerId,usize>::new(), |mut m, lap| {
                *m.entry(lap.runner()).or_default() += 1;
                m
            })
            .iter()
            .max_by_key(|(_, v)| *v)
            .map(|(k, _)| k)
            .cloned()
    }
}

#[derive(Default)]
pub struct LapStats {
    pub fastest_male: Option<(RunnerData,Duration)>,
    pub fastest_female: Option<(RunnerData, Duration)>,
    pub most_laps_male: Option<(RunnerData, usize)>,
    pub most_laps_female: Option<(RunnerData, usize)>,
    pub lap_count_wiskunde: usize,
    pub lap_count_fysica: usize,
    pub lap_count_informatica: usize,
    pub lap_count_other: usize,
}