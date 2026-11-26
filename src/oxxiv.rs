#![allow(dead_code)]

use std::{
    collections::VecDeque, time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]

pub enum LoperId {
    Incrementeel(u16),
    RNummer(u32), //r9999999 past in een u32
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Faculteit {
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
enum Gender {
    Man,
    Vrouw,
    Overige,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct LoperData {
    naam: String,
    faculteit: Option<Faculteit>,
    richting: Option<String>,
    gender: Option<Gender>,
}

impl LoperData {
    pub fn new(naam: impl ToString) -> Self {
        LoperData { naam: naam.to_string(), faculteit: None, richting: None, gender: None }
    }

    pub fn naam(&self) -> &String { &self.naam }
}

pub struct Ronde {
    loper: LoperId,
    begin: Instant,
    einde: Instant,
}

impl Ronde {
    pub fn loper(&self) -> LoperId { self.loper }

    pub fn duur(&self) -> Duration {
        self.einde - self.begin
    }
}

#[derive(Clone, Copy)]
pub struct HuidigeRonde {
    loper: LoperId,
    begin: Instant,
}

impl HuidigeRonde {
    pub fn new(loper: LoperId) -> Self {
        Self {
            loper,
            begin: Instant::now(),
        }
    }

    pub fn loper(&self) -> LoperId { self.loper }
    pub fn begin(&self) -> Instant { self.begin }

    pub fn eindig(self) -> Ronde {
        Ronde {
            loper: self.loper,
            begin: self.begin,
            einde: Instant::now(),
        }
    }
}

pub struct LopersQueue<const N: usize> {
    normaal: VecDeque<LoperId>,
    prio: VecDeque<LoperId>,
    vastgelegd: [Option<LoperId>; N],
}

impl<const N: usize> LopersQueue<N> {
    pub fn new() -> Self {
        LopersQueue {
            normaal: VecDeque::new(),
            prio: VecDeque::new(),
            vastgelegd: [None; N],
        }
    }

    pub fn push(&mut self, loper: LoperId, met_prioriteit: bool) {
        if let Some(none_idx) = self.vastgelegd.iter().position(Option::is_none) {
            self.vastgelegd[none_idx] = Some(loper);
        } else {
            if met_prioriteit {
                self.prio.push_back(loper);
            } else {
                self.normaal.push_back(loper);
            }
        }
    }

    pub fn pop(&mut self) -> Option<LoperId> {
        match self.vastgelegd[0] {
            None => None,
            Some(loper) => {
                self.vastgelegd.rotate_left(1);
                self.vastgelegd[N - 1] = self.prio.pop_front().or_else(|| self.normaal.pop_front());
                Some(loper)
            }
        }
    }

    pub fn vastgelegd(&self) -> [Option<LoperId>; N] { self.vastgelegd }
    pub fn prio(&self) -> Vec<LoperId> { self.prio.clone().into() }
    pub fn normaal(&self) -> Vec<LoperId> { self.normaal.clone().into() }
}

impl<const N: usize> Default for LopersQueue<N> {
    fn default() -> Self {
        Self::new()    
    }
}
