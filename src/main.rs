mod runner_index;
mod lap_index;
mod schema;
mod add_runner;
mod ui;

use std::time::{Duration, Instant};

use crate::add_runner::{NewRunnerData, NewRunnerField};
use crate::runner_index::{RunnerIndex, Filter::{Gender as QGender, Programme as QProgramme}};
use crate::lap_index::{Filter::{Runner as QRunner, Runners as QRunners}, LapIndex, LapStats};
use crate::schema::lap::{CurrentLap, Lap};
use crate::schema::queues::{Queues, QueueType};
use crate::schema::runner::{Gender::{Man, Vrouw, Overige}, Faculty, Programme::{Wiskunde, Fysica, Informatica, Other}, RunnerData, RunnerId};

use iced::Length::Fixed;
use iced::time::{every, milliseconds};
use iced::widget::{button, column, container, radio, Row, row, rule, scrollable, space, text, text_input, toggler};
use iced::*;


// Static Settings
static ALLOW_RUNNERS_TO_QUEUE_MULTIPLE_TIMES: bool = true;
static MINIMAL_LAP_TIME: u8 = 1;

// State
struct OXXIV {
    queues: Queues<4>,
    laps: Vec<Lap>,
    runner_index: RunnerIndex,
    current_lap: Option<CurrentLap>,
    priority_active: bool,
    input: String,
    new_runner_data: Option<NewRunnerData>,
    lap_stats: LapStats,
}

// Default impl for State
impl Default for OXXIV {
    fn default() -> Self {
        // Normaal gezien kunnen we gewoon Default deriven op OXXIV.
        // Maar voor te testen is het nuttig om de lopers al te seeden.

        let mut runner_index = RunnerIndex::default();
        runner_index.new_incremental(RunnerData::new("Jan Modaal", ));
        runner_index.new_incremental(RunnerData::new("Matige Maarten"));
        runner_index.new_incremental(RunnerData::new("Snelle Jelle"));
        runner_index.new_incremental(RunnerData::new("Rappe Raf"));

        OXXIV {
            queues: Queues::new(),
            laps: Vec::new(),
            current_lap: None,
            runner_index,
            priority_active: false,
            input: String::new(),
            new_runner_data: None,
            lap_stats: LapStats::default(),
        }
    }
}

// Messages
#[derive(Clone)] //removed Copy due to the Swap message
enum OXXIVMessage {
    StartEvent,
    TogglePriority(bool),
    NextLap,
    AddRunnerRaw(RunnerId),
    AddRunnerInput(String),
    AddRunnerSubmit,
    Swap(QueueType, usize, bool), // usize = position in the queue, bool determines wheter to swap with the element before or after it
    GivePriority(usize), // usize = position in the normal queue
    RemovePriority(usize), // usize = position in the priority queue
    Remove(QueueType, usize), // usize = position in the queue
    TimeTick,
    ExpectsNewRunnerData(u32, Option<String>), // u32 = student_id, Option<String> = name
    CreateRunnerInput(NewRunnerField),
    CreateRunnerSubmit,
    Nothing,
}
use OXXIVMessage::*;

// impl for the State with view, update, subscription and theme
impl OXXIV {
    fn theme(&self) -> Theme {
        Theme::GruvboxDark
    }

    fn view(&self) -> Element<'_, OXXIVMessage> {
        let theme = self.theme();
        let palette = theme.extended_palette();

        let current_lap_component: Element<'_, OXXIVMessage> = 
            container(
                if let Some(current_lap) = self.current_lap {
                    let runner_id = current_lap.runner();
                    let runner = self.runner_index.get_expect(runner_id);
                    let current_duration = Instant::now() - current_lap.start();

                    Element::from(
                        row![
                            column![
                                text(format!("ronde #{}", self.laps.len() + 1)),
                                text(runner.name()).size(20),
                            ]
                            .spacing(4),
                            space().width(Fill),
                            text(format!(
                                "{:02}:{:02}:{:03}",
                                current_duration.as_secs() / 60,
                                current_duration.as_secs() % 60,
                                current_duration.subsec_millis()
                            ))
                            .size(40)
                        ]
                        .spacing(2)
                    )
                } else {
                    text("geen ronde actief").into()
                }
            )
            .padding(16)
            .style(container::secondary)
            .width(Fill)
            .height(Shrink)
            .into();

        let fixed_queue_runner = |pos| -> Element<'_, OXXIVMessage> {
            let runner_row: Row<'_, OXXIVMessage> = row![
                text(format!("{}.", pos + 1))
                    .size(16)
                    .color(palette.primary.weak.text)
                    .width(Fixed(48.0)),
            ];

            let runner_row: Row<'_, OXXIVMessage> = {
                if let Some(runner_id) = self.queues.fixed().get(pos) {
                    let runner = self.runner_index.get_expect(*runner_id);

                    runner_row.push(
                            text(runner.name())
                        ).push(
                            if pos != 0 { 
                                button(ui::utils::bold("↑")).on_press(Swap(QueueType::Fixed, pos, true))
                            } else { 
                                button(ui::utils::bold("↑"))
                            }
                        ).push(
                            if self.queues.fixed().get(pos+1).is_some()
                                || (self.priority_active && runner.has_priority() && !self.queues.priority().is_empty())
                                || !self.queues.normal().is_empty()
                            {
                                button(ui::utils::bold("↓")).on_press(Swap(QueueType::Fixed, pos, false))
                            } else {
                                button(ui::utils::bold("↓"))
                            }
                        ).push(
                            button(ui::utils::bold("❌")).on_press(Remove(QueueType::Fixed, pos))
                        )
                } else {
                    runner_row.push(text("[niet opgevuld]").size(32))
                }
            }.spacing(4);
            
            container(runner_row)
            .padding(4)
            .into()
        };
        
        let fixed_queue_component: Element<'_, OXXIVMessage> = {
            let range = 0..self.queues.fixed_capacity();
            container(
                column![
                    text("aankomende lopers").color(palette.primary.weak.text),
                    column(
                        range.map(|pos| { fixed_queue_runner(pos) })
                    )
                ]
                .spacing(4)
            )
            .padding(16)
            .into()
        };

        let queue_component = |q: &Vec<RunnerId>, name: &'static str, queue_type: QueueType| -> Element<'_, OXXIVMessage> {
            container(
                column![
                    text(name).color(palette.primary.weak.text).size(16),
                    scrollable(
                        column(q.iter().enumerate().map(|(pos, runner_id)| {
                            let runner = self.runner_index.get(*runner_id).expect("Invalid RunnerId");
                            container(
                                row![
                                    text(runner.name()).size(24),
                                    button(text("↑").font(iced::Font{weight: font::Weight::Bold, ..Default::default()})).on_press(Swap(queue_type.clone(), pos, true)),
                                    if pos != q.len() -1 { button(ui::utils::bold("↓")).on_press(Swap(queue_type.clone(), pos, false))} else { button(ui::utils::bold("↓")) },
                                    button(ui::utils::bold("❌")).on_press(Remove(queue_type.clone(), pos)),
                                    if queue_type.clone() == QueueType::Normal && self.priority_active {
                                        Some(button(ui::utils::bold("←")).on_press(GivePriority(pos)))
                                    } else if queue_type.clone() == QueueType::Priority {
                                        Some(button(ui::utils::bold("→")).on_press(RemovePriority(pos)))
                                    } else {
                                        None
                                    }
                                ]
                            ).padding(4)
                            .style(container::secondary)
                            .width(Fill)
                            .into()
                        }))
                        .spacing(4)
                    )
                ]
            ).padding(16)
            .width(FillPortion(1))
            .into()
        };

        let side_panel =
            container(column![
                container(column![
                    text("afgelopen rondes"),
                    scrollable(
                        column(self.laps.iter().enumerate().rev().map(|(idx, r)| {
                            let duur = r.duration();

                            container(
                                row![
                                    text(format!("# {}", idx + 1)).size(12),
                                    text(
                                        self.runner_index
                                            .get(r.runner())
                                            .expect("ronde bevat ongeldige RunnerId")
                                            .name()
                                    )
                                    .size(24),
                                    space().width(Fill),
                                    text(format!(
                                        "{:02}:{:02}:{:03}",
                                        duur.as_secs() / 60,
                                        duur.as_secs() % 60,
                                        duur.subsec_millis()
                                    ))
                                    .size(18)
                                ]
                                .spacing(8)
                                .align_y(Center),
                            )
                            .padding(4)
                            .style(container::secondary)
                            .into()
                        }))
                        .spacing(8)
                    )
                ])
                .padding(16)
                .height(FillPortion(1)),
                rule::horizontal(1),
                ui::statistics::statistics(&self.lap_stats)
            ]);

        let button_panel: Element<'_, OXXIVMessage> = 
            container(
                row![
                    button(text("Jan Modaal")).on_press(AddRunnerRaw(
                        RunnerId::Incremental(0),
                    )),
                    button(text("Matige Maarten")).on_press(AddRunnerRaw(
                        RunnerId::Incremental(1),
                    )),
                    button(text("Snelle Jelle")).on_press(AddRunnerRaw(
                        RunnerId::Incremental(2),
                    )),
                    button(text("Rappe Raf")).on_press(AddRunnerRaw(
                        RunnerId::Incremental(3),
                    )),
                    if self.current_lap.is_none() && !self.queues.fixed().is_empty() { 
                        button(text("start evenement")).on_press(StartEvent) 
                    } else { 
                        button(text("start evenement")) 
                    },
                    if let Some(current_lap) = self.current_lap && !self.queues.fixed().is_empty() 
                        && (Instant::now()-current_lap.start() >= Duration::from_secs(MINIMAL_LAP_TIME.into()))
                    { 
                        button(text("volgende ronde")).on_press(NextLap) 
                    } else { 
                        button(text("volgende ronde")) 
                    },
                    toggler(self.priority_active).label("prioriteit").on_toggle(TogglePriority),
                    text_input("r-nummer, studentenkaart, naam", &self.input)
                        .on_input(AddRunnerInput)
                        .on_submit(AddRunnerSubmit),
                ]
                .spacing(4)
            )
            .padding(4)
            .height(Shrink)
            .into();

        if let Some(new_runner_data) = &self.new_runner_data {
            container(
                column![
                    current_lap_component,
                    rule::horizontal(1),
                    text("r-nummer"),
                    text_input("r-nummer", &new_runner_data.student_id.to_string()).on_input(|value| CreateRunnerInput(NewRunnerField::Name(value.parse().unwrap()))),
                    text("Naam"),
                    text_input("Naam", new_runner_data.name.as_deref().unwrap_or("")).on_input(|value| CreateRunnerInput(NewRunnerField::Name(value))),
                    row![
                        radio("Man", Man, new_runner_data.gender, |value| CreateRunnerInput(NewRunnerField::Gender(value))),
                        radio("Vrouw", Vrouw, new_runner_data.gender, |value| CreateRunnerInput(NewRunnerField::Gender(value))),
                        radio("Overige", Overige, new_runner_data.gender, |value| CreateRunnerInput(NewRunnerField::Gender(value))),
                    ],
                    button("Loper aanmaken").on_press(CreateRunnerSubmit),
                ]
            ).align_y(Alignment::Start)
            .into()
        } else {
            container(
                column![
                    row![
                        column![
                            current_lap_component,
                            rule::horizontal(1),
                            fixed_queue_component,
                            rule::horizontal(1),
                            container(
                                row![
                                    queue_component(&self.queues.priority(), "prioriteit", QueueType::Priority),
                                    rule::vertical(1),
                                    queue_component(&self.queues.normal(), "normaal", QueueType::Normal),
                                ]
                                .spacing(4)
                            ),
                        ].width(Length::FillPortion(2)),
                        rule::vertical(1),
                        side_panel
                        .width(Length::FillPortion(1)),
                    ],
                rule::horizontal(1),
                button_panel
            ])
            .align_y(Alignment::Start)
            .into()
        }
    }

    fn update(&mut self, message: OXXIVMessage) -> Task<OXXIVMessage> {
        match message {

            // Next lap
            NextLap => {
                self.laps.push(
                    self.current_lap
                        .take()
                        .expect("kan niet naar volgende ronde gaan; geen ronde is actief")
                        .end(),
                );

                if let Some(next_runner) = self.queues.pop() {
                    self.current_lap = Some(CurrentLap::new(next_runner));
                }

                // Stats, The reason this is called here, is to prevent the app of calculating all these things every tick, and only when a lap is finished
                // TODO maybe this should be somewhere else, also maybe its better to filter on the runner types such as gender and programme
                // inside the fimter function of the LapIndex Trait, but then runner_index should be passed as an argument with this filter function
                let male_runners:        Vec<&RunnerId> = self.runner_index.filter(QGender(Man));
                let female_runners:      Vec<&RunnerId> = self.runner_index.filter(QGender(Vrouw));
                let wiskunde_runners:    Vec<&RunnerId> = self.runner_index.filter(QProgramme(Wiskunde));
                let fysica_runners:      Vec<&RunnerId> = self.runner_index.filter(QProgramme(Fysica));
                let informatica_runners: Vec<&RunnerId> = self.runner_index.filter(QProgramme(Informatica));
                let other_runners:       Vec<&RunnerId> = self.runner_index.filter(QProgramme(Other));

                let fastest_lap_info = 
                    |lap: &Lap| (self.runner_index.get_expect(lap.runner()).clone(), lap.duration());

                self.lap_stats.fastest_male = 
                    self.laps
                        .filter(QRunners(&male_runners))
                        .fastest_lap()
                        .map(fastest_lap_info);

                self.lap_stats.fastest_female = 
                    self.laps
                        .filter(QRunners(&female_runners))
                        .fastest_lap()
                        .map(fastest_lap_info);

                let most_laps_info = 
                    |runner| (self.runner_index.get_expect(runner).clone(), self.laps.filter(QRunner(&runner)).len());

                self.lap_stats.most_laps_male = 
                    self.laps
                        .filter(QRunners(&male_runners))
                        .most_laps()
                        .map(most_laps_info);

                self.lap_stats.most_laps_female = 
                    self.laps
                        .filter(QRunners(&female_runners))
                        .most_laps()
                        .map(most_laps_info);

                self.lap_stats.lap_count_wiskunde    = self.laps.filter(QRunners(&wiskunde_runners   )).len();
                self.lap_stats.lap_count_fysica      = self.laps.filter(QRunners(&fysica_runners     )).len();
                self.lap_stats.lap_count_informatica = self.laps.filter(QRunners(&informatica_runners)).len();
                self.lap_stats.lap_count_other       = self.laps.filter(QRunners(&other_runners      )).len();

                Task::none()
            }

            // Start the event
            StartEvent => {
                if let Some(next_runner) = self.queues.pop() {
                    self.current_lap = Some(CurrentLap::new(next_runner));
                } else {
                    panic!("kan evenement niet starten met lege eerste loper")
                }
                Task::none()
            }

            // Adds a runner from it's runner_id into the queue
            AddRunnerRaw(runner_id) => {
                self.queues.push(runner_id, &self.runner_index, self.priority_active);
                Task::none()
            }

            // Gets and saves the input from the text field
            AddRunnerInput(input) => {
                self.input = input;
                Task::none()
            }

            // Sends a request to check if a user with this id already exists, 
            // if it exists the runner gets added to the queue,
            // elet _ = lse see ExpectsNewRunnerData
            AddRunnerSubmit => {
                let input = self.input.clone();
                let runner_index = self.runner_index.clone();
                self.input = String::new();
                Task::perform(
                    add_runner::try_get_runner(input, runner_index),
                    |result| result.unwrap()
                )
            }

            // This will display a view to enter the nessacary information to create a new runner
            ExpectsNewRunnerData(student_id, name ) => {
                self.new_runner_data = Some(NewRunnerData {
                    student_id,
                    name,
                    programme: None,
                    faculty: None,
                    gender: None,
                });
                Task::none()
            }

            // Gets and saves the input from the create runner form
            CreateRunnerInput(field) => {
                if let Some(new_runner_data) = &mut self.new_runner_data {
                    match field {
                        NewRunnerField::StudentId(id) => { new_runner_data.student_id = id; }
                        NewRunnerField::Name(name) => { new_runner_data.name = Some(name); }
                        NewRunnerField::Gender(gender) => { new_runner_data.gender = Some(gender) }
                        _ => {}
                    };
                }

                println!("{:#?}", self.new_runner_data);
                Task::none()
            }

            // Creates a new runner from the data provided with the message calls, pushes the new runner to the queue
            CreateRunnerSubmit => {

                if let Some(new_runner_data) = self.new_runner_data.clone() {    
                    let faculty: Option<Faculty> = new_runner_data.faculty.or(new_runner_data.programme.is_some().then_some(Faculty::WET));
                    
                    // creates runner data instance
                    let runner_data: RunnerData = RunnerData {
                        name: new_runner_data.name.unwrap(),
                        programme: new_runner_data.programme,
                        faculty,
                        gender: new_runner_data.gender,
                    };

                    // Creates runner in the index
                    let runner_id = self.runner_index.new_rnumber(runner_data, new_runner_data.student_id);

                    // Push runner to the queue
                    self.queues.push(runner_id, &self.runner_index, self.priority_active);

                    // clear new_runner_initial_data and set new_runer_window to false
                    self.new_runner_data = None;
                }
                Task::none()
            }

            // Swap two runners in the queue
            Swap(queue_type, position, forward) => {
                self.queues.swap(queue_type, position, forward, self.priority_active, &self.runner_index);
                Task::none()
            }

            GivePriority(index) => {
                self.queues.give_priority(index);
                Task::none()
            }

            RemovePriority(index) => {
                self.queues.remove_priority(index);
                Task::none()
            }

            // Remove a runner from the queue
            Remove(queue_type,position) => {
                self.queues.remove(queue_type, position);
                Task::none()
            }

            // Toggles priority
            TogglePriority(new_state) => {
                self.priority_active = new_state;
                if new_state {
                    self.queues.split_queues(&self.runner_index);
                } else {
                    self.queues.merge_queues();
                }
                Task::none()
            }

            TimeTick
            | Nothing => { Task::none() }
        }
    }

    fn subscription(&self) -> Subscription<OXXIVMessage> {
        every(milliseconds(11)).map(|_| TimeTick)
    }
}

fn main() -> iced::Result {
    dotenvy::dotenv().ok();

    iced::application(OXXIV::default, OXXIV::update, OXXIV::view)
        .subscription(OXXIV::subscription)
        .title("OXXIV")
        .theme(OXXIV::theme)
        .font(include_bytes!(
            "IBMPlexSans/IBMPlexSans_Condensed-Regular.ttf"
        ))
        .default_font(Font::with_name("IBM Plex Sans Condensed"))
        .run()
}
