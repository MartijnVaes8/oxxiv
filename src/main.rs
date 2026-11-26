mod loper_index;
mod oxxiv;
use std::time::Instant;

use crate::loper_index::*;
use crate::oxxiv::*;

use iced::Length::Fixed;
use iced::time::{every, milliseconds};
use iced::widget::button;
use iced::widget::scrollable;
use iced::widget::{column, container, row, rule, space, text};
use iced::*;

struct OXXIV {
    queue: LopersQueue<4>,
    ronden: Vec<Ronde>,
    loper_index: LoperIndex,
    huidige_ronde: Option<HuidigeRonde>,
}

impl Default for OXXIV {
    fn default() -> Self {
        // Normaal gezien kunnen we gewoon Default deriven op OXXIV.
        // Maar voor te testen is het nuttig om de lopers al te seeden.

        let mut loper_index = LoperIndex::default();
        loper_index.nieuw_incrementeel(LoperData::new("Jan Modaal")); // de eerste testloper wordt gebruikt om de niet-prio queue te testen
        loper_index.nieuw_incrementeel(LoperData::new("Snelle Jelle")); // de tweede testloper wordt gebruikt om de prio queue te testen

        OXXIV {
            queue: LopersQueue::new(),
            ronden: Vec::new(),
            huidige_ronde: None,
            loper_index,
        }
    }
}

#[derive(Clone, Copy)]
enum OXXIVMessage {
    VolgendeRonde,
    VoegLoperToe(LoperId, bool),
    StartEvenement,
    TimeTick,
}
use OXXIVMessage::*;

impl OXXIV {
    fn theme(&self) -> Theme {
        Theme::GruvboxDark
    }

    fn view(&self) -> Element<'_, OXXIVMessage> {
        let theme = self.theme();
        let palette = theme.extended_palette();

        let kleine_loper_preview = |pos: usize| -> Element<'_, OXXIVMessage> {
            container(
                row![
                    text(format!("{}.", pos + 1))
                        .size(16)
                        .color(palette.primary.weak.text)
                        .width(Fixed(48.0)),
                    if let Some(loper_id) = self.queue.vastgelegd()[pos] {
                        let loper_data = self.loper_index.get(loper_id).expect("ongeldige LoperId");
                        text(loper_data.naam()).size(32)
                    } else {
                        text("[niet opgevuld]").size(32)
                    }
                ]
                .align_y(Center),
            )
            .padding(4)
            .into()
        };

        let queue_component = |q: &Vec<LoperId>, naam: &'static str| -> Element<'_, OXXIVMessage> {
            container(
                column![
                    text(naam).color(palette.primary.weak.text).size(16),
                    scrollable(
                        column(q.iter().map(|loper_id| {
                            let loper_data =
                                self.loper_index.get(*loper_id).expect("ongeldige LoperId");
                            container(text(loper_data.naam()).size(24))
                                .padding(4)
                                .style(container::secondary)
                                .width(Fill)
                                .into()
                        }))
                        .spacing(4)
                    )
                ]
                .spacing(8),
            )
            .padding(16)
            .width(FillPortion(1))
            .into()
        };

        container(row![
            column![
                container({
                    if let Some(huidige_ronde) = self.huidige_ronde {
                        let loper_id = huidige_ronde.loper();
                        let loper_data = self
                            .loper_index
                            .get(loper_id)
                            .expect("ronde bevat ongeldige LoperId");

                        let ronde_duur = Instant::now() - huidige_ronde.begin();

                        Element::from(
                            row![
                                column![
                                    text(format!("ronde #{}", self.ronden.len() + 1)),
                                    text(loper_data.naam()).size(20),
                                ]
                                .spacing(4),
                                space().width(Fill),
                                text(format!(
                                    "{:02}:{:02}:{:03}",
                                    ronde_duur.as_secs() / 60,
                                    ronde_duur.as_secs() % 60,
                                    ronde_duur.subsec_millis()
                                ))
                                .size(40)
                            ]
                            .spacing(2),
                        )
                    } else {
                        Element::from(text("geen ronde actief"))
                    }
                })
                .padding(16)
                .style(container::secondary)
                .width(Fill)
                .height(Shrink),
                rule::horizontal(1),
                container(
                    column![
                        text("aankomende lopers").color(palette.primary.weak.text),
                        kleine_loper_preview(0),
                        kleine_loper_preview(1),
                        kleine_loper_preview(2),
                        kleine_loper_preview(3),
                    ]
                    .spacing(4)
                )
                .padding(16),
                rule::horizontal(1),
                container(
                    row![
                        queue_component(&self.queue.prio(), "prioriteit"),
                        rule::vertical(1),
                        queue_component(&self.queue.normaal(), "normaal"),
                    ]
                    .spacing(4)
                ),
                rule::horizontal(1),
                container(
                    row![
                        button(text("voeg normale loper toe")).on_press(VoegLoperToe(
                            LoperId::Incrementeel(0), // de eerste testloper
                            false
                        )),
                        button(text("voeg prio loper toe")).on_press(VoegLoperToe(
                            LoperId::Incrementeel(1), // de tweede testloper
                            true
                        )),
                        button(text("start evenement")).on_press(StartEvenement),
                        button(text("volgende ronde")).on_press(VolgendeRonde),
                    ]
                    .spacing(4)
                )
                .padding(4)
                .height(Shrink)
            ]
            .width(Length::FillPortion(2)),
            rule::vertical(1),
            container(column![
                container(column![
                    text("afgelopen rondes"),
                    scrollable(
                        column(self.ronden.iter().enumerate().rev().map(|(idx, r)| {
                            let duur = r.duur();

                            container(
                                row![
                                    text(format!("# {}", idx + 1)).size(12),
                                    text(
                                        self.loper_index
                                            .get(r.loper())
                                            .expect("ronde bevat ongeldige LoperId")
                                            .naam()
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
                container(text("statistieken enzo"))
                    .padding(16)
                    .height(FillPortion(1))
            ])
            .width(Length::FillPortion(1))
        ])
        .align_y(Alignment::Start)
        .into()
    }

    fn update(&mut self, message: OXXIVMessage) {
        match message {
            OXXIVMessage::VolgendeRonde => {
                self.ronden.push(
                    self.huidige_ronde
                        .take()
                        .expect("kan niet naar volgende ronde gaan; geen ronde is actief")
                        .eindig(),
                );

                if let Some(volgende_loper) = self.queue.pop() {
                    self.huidige_ronde = Some(HuidigeRonde::new(volgende_loper));
                }
            }
            OXXIVMessage::StartEvenement => {
                if let Some(volgende_loper) = self.queue.pop() {
                    self.huidige_ronde = Some(HuidigeRonde::new(volgende_loper));
                } else {
                    panic!("kan evenement niet starten met lege eerste loper")
                }
            }
            OXXIVMessage::VoegLoperToe(loper_id, met_prio) => {
                self.queue.push(loper_id, met_prio);
            }
            OXXIVMessage::TimeTick => {}
        }
    }

    fn subscription(&self) -> Subscription<OXXIVMessage> {
        every(milliseconds(11)).map(|_| OXXIVMessage::TimeTick)
    }
}

fn main() -> iced::Result {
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
