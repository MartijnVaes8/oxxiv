mod student_card_api;

use regex::Regex;
use std::sync::LazyLock;

use crate::{OXXIVMessage, schema::runner::{Faculty, Gender, Programme, RunnerId}, runner_index::RunnerIndex};

// Stuff for saving data into the state of the app

#[derive(Clone, Debug)]
pub struct NewRunnerData {
    pub student_id: u32,
    pub name: Option<String>,
    pub programme: Option<Programme>,
    pub faculty: Option<Faculty>,
    pub gender: Option<Gender>,
}

#[derive(Clone)]
pub enum NewRunnerField {
    StudentId(u32),
    Name(String),
    Programme(Programme),
    Faculty(Faculty),
    Gender(Gender),
}

// Call that get's made to check if a runner already exists

// This regex captures [0-9a-fA-F]{14} as "serial_nr" and [0-9]{10} as "card_id"
static CARD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<serial_nr>[0-9a-fA-F]{14});(?P<card_id>[0-9]{10})$").unwrap()
});

// This gregex captures [0-9]{7} as "num"
static RNUMBER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^r?(?P<num>[0-9]{7})$").unwrap()
});

pub async fn try_get_runner(input: String, runner_index: RunnerIndex) -> Result<OXXIVMessage, reqwest::Error> {

    // Checks if the input aligns with a student card scan
    // If this is the case, make an api call to get the student_id and name
    // If there is already a runner with this id, send a message to add this user to the queue
    // Otherwise Send a message with the id and name to ask for more data to create this runner
    if let Some(c) = CARD_RE.captures(&input) {

        let serial_nr = c.name("serial_nr").unwrap().as_str();
        let card_id = c.name("card_id").unwrap().as_str();
        let response: student_card_api::APIResponse = student_card_api::student_from_card(serial_nr, card_id).await?;

        let student_id = response.user_name.get(1..).unwrap().parse().unwrap();
        let runner_id = RunnerId::RNumber(student_id);
        
        if runner_index.exists(&runner_id) {
            Ok(OXXIVMessage::AddRunnerRaw(runner_id))
        } else {
            let name = response.first_name + " " + &response.last_name;
            Ok(OXXIVMessage::ExpectsNewRunnerData(student_id, Some(name)))
        }

    // Checks if the input aligns with an r-number
    // If there is already a runner with this id, send a message to add this user to the queue
    // Otherwise Send a message with the id to ask for more data to create this runner
    } else if let Some(c) = RNUMBER_RE.captures(&input) {
        let student_id = c.name("num").unwrap().as_str().parse().unwrap();
        let runner_id = RunnerId::RNumber(student_id);

        if runner_index.exists(&runner_id) {
            Ok(OXXIVMessage::AddRunnerRaw(runner_id))
        } else {
            Ok(OXXIVMessage::ExpectsNewRunnerData(student_id, None))
        }

    // Bullshit extra case: maybe we can search on names in the future...
    // Maybe we can throw this in the bin, but then we should some how have something else in the else statement that catches gibberish
    } else {
        todo!();
        Ok(OXXIVMessage::Nothing)
    }
}