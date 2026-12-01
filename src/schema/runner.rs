// Data types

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

// RunnerData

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