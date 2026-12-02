use std::time::Duration;

use iced::widget::{Container, column, container, row, text};
use iced::*;

use crate::OXXIVMessage;
use crate::lap_index::LapStats;
use crate::schema::runner::RunnerData;

pub fn statistics(stats: &LapStats) -> Container<'static, OXXIVMessage>{

    fn name<T>(data: Option<(RunnerData, T)>) -> String {
        data.map(|(runner,_)| runner.name).unwrap_or_default()
    }

    fn duration(data: Option<(RunnerData, Duration)>) -> String {
        data.map( |(_,duration)|
            format!(
                "{:02}:{:02}",
                duration.as_secs() / 60,
                duration.as_secs() % 60,
            )
        ).unwrap_or_default()
    }

    fn amount(data: Option<(RunnerData, usize)>) -> String {
        data.map( |(_,count)|
            count.to_string()
        ).unwrap_or_default()
    }

    let stats_iter: Vec<(&str, String, String)> = vec![
        ("Snelste man", name(stats.fastest_male.clone()), duration(stats.fastest_male.clone())),
        ("Snelste vrouw", name(stats.fastest_female.clone()), duration(stats.fastest_female.clone())),
        ("Meeste rondjes man", name(stats.most_laps_male.clone()), amount(stats.most_laps_male.clone())),
        ("Meeste rondjes vrouw", name(stats.most_laps_female.clone()), amount(stats.most_laps_female.clone())),
        ("Wiskunde", String::new(), stats.lap_count_wiskunde.to_string()),
        ("Fysica", String::new(), stats.lap_count_fysica.to_string()),
        ("Informatica", String::new(), stats.lap_count_informatica.to_string()),
        ("Andere", String::new(), stats.lap_count_other.to_string()),
    ];

    container(
        column![
            text("statistieken enzo"),
            column(
                stats_iter
                .into_iter()
                .map(|(title, runner, value)| {
                    container(row![
                        text(title.to_string()),
                        text(runner),
                        text(value)
                    ].spacing(4)
                    )
                    .padding(4)
                    .style(container::secondary)
                    .width(Fill)
                    .into()
                })
            ),
        ]
    )
    .padding(16)
    .height(FillPortion(1))
}