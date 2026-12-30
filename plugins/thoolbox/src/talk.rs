use std::collections::VecDeque;

use plugins::prelude::*;

use crate::feedback::clock;
use crate::pattern::matches;

const MOST_LINES: usize = 500;
const THUMB_WITHIN: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Said {
    Spoken,
    Shouted,
    Whispered,
    Happened,
}

#[derive(Debug, Clone)]
struct LogLine {
    number: u64,
    time: String,
    name: String,
    text: String,
    said: Said,
}

impl LogLine {
    fn written(&self) -> String {
        if self.name.is_empty() { format!("{} {}", self.time, self.text) } else { format!("{} {}: {}", self.time, self.name, self.text) }
    }
}

#[part]
pub struct Talk {
    hides_typing: bool,
    always_shouts: bool,
    mutes_everybody: bool,
    mutes_bots: bool,
    mutes_pets: bool,
    mutes_wired: bool,
    #[default(true)]
    logs_arrivals: bool,
    #[default(true)]
    tells_respects: bool,
    hides_respect_notices: bool,
    #[skip]
    thumb: Option<(String, Duration)>,
    #[skip]
    log: VecDeque<LogLine>,
    #[skip]
    counted: u64,
    #[skip]
    typed: String,
}

impl Talk {
    fn remember(&mut self, name: &str, text: &str, said: Said) {
        if self.log.len() == MOST_LINES {
            self.log.pop_front();
        }
        self.counted += 1;
        self.log.push_back(LogLine { number: self.counted, time: clock(), name: name.to_owned(), text: text.to_owned(), said });
    }

    fn is_muted(&self, line: &Line) -> bool {
        !line.is_mine
            && (self.mutes_everybody
                || (self.mutes_bots && line.speaker == Speaker::Bot)
                || (self.mutes_pets && line.speaker == Speaker::Pet)
                || (self.mutes_wired && line.bubble == Bubble::WiredSpeaker))
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.group("What you write", |ui| {
            ui.toggle("Others do not see that I am writing", &mut self.hides_typing);
            ui.toggle("Always shout", &mut self.always_shouts);
        });
        ui.group("Mute, keeping it in the history", |ui| {
            ui.toggle("Everybody", &mut self.mutes_everybody);
            ui.toggle("Bots", &mut self.mutes_bots);
            ui.toggle("Pets", &mut self.mutes_pets);
            ui.toggle("Wired", &mut self.mutes_wired);
        });
        ui.group("Respects", |ui| {
            ui.toggle("Say who gave respect to whom", &mut self.tells_respects);
            ui.toggle("Hide the notifications of respects", &mut self.hides_respect_notices);
        });
        ui.group("What was said since you opened the client", |ui| {
            ui.input("Look for", &mut self.typed).placeholder("Name or words");
            ui.toggle("Write who enters and leaves", &mut self.logs_arrivals);
            let typed = self.typed.clone();
            let shown: Vec<&LogLine> = self.log.iter().filter(|line| matches(&typed, &line.name) || matches(&typed, &line.text)).collect();
            if shown.is_empty() {
                ui.text("Nothing yet.").small();
            }
            ui.list(220, |ui| {
                for line in &shown {
                    ui.id(line.number, |ui| {
                        let text = ui.text(line.written()).small();
                        match line.said {
                            Said::Shouted => text.bold(),
                            Said::Whispered => text.italic(),
                            Said::Happened => text.color(Color::GREY),
                            Said::Spoken => text,
                        };
                    });
                }
            })
            .from_bottom();
            let all: Vec<String> = shown.iter().map(|line| line.written()).collect();
            ui.row(|ui| {
                if ui.button("Copy it").clicked() {
                    Clipboard.write(all.join("\n"));
                }
                if ui.button("Clear it").clicked() {
                    self.log.clear();
                }
            });
        });
    }
}

#[events]
impl Events for Talk {
    fn chat(&mut self, line: &mut Line) {
        let said = match line.voice {
            Voice::Shout => Said::Shouted,
            Voice::Whisper => Said::Whispered,
            _ => Said::Spoken,
        };
        let mut plain = line.clone();
        plain.forget_color();
        self.remember(&plain.name, &plain.text, said);
        if self.is_muted(line) {
            line.only_history = true;
        }
    }

    fn typing(&mut self, typing: &mut Typing) {
        if self.hides_typing {
            typing.cancel();
        }
    }

    fn speak(&mut self, speech: &mut Speech) {
        if self.always_shouts && speech.voice == Voice::Say && !speech.is_command() {
            speech.voice = Voice::Shout;
        }
    }

    fn user_expressed(&mut self, expressed: &Expressed) {
        if expressed.expression == Expression::ThumbUp {
            self.thumb = Some((expressed.user.name.clone(), Clock.open_for()));
        }
    }

    fn user_respected(&mut self, respected: &Respected) {
        if !self.tells_respects {
            return;
        }
        let now = Clock.open_for();
        let giver = self.thumb.take().filter(|(_, at)| now.saturating_sub(*at) <= THUMB_WITHIN).map(|(name, _)| name);
        let name = &respected.user.name;
        let total = respected.total;
        let said = match giver {
            Some(giver) => Hotel.translate(format!("{name} was respected by {giver} ({total})")),
            None => Hotel.translate(format!("{name} was respected ({total})")),
        };
        Bubble::NoticeUp.notice(said);
    }

    fn notification(&mut self, notification: &mut Notification) {
        if self.hides_respect_notices && notification.kind == NotificationKind::Respect {
            notification.cancel();
        }
    }

    fn room_entered(&mut self, entered: &RoomEntered) {
        if !entered.was_here {
            let room = Hotel.translate(format!("{} by {}", entered.room.name, entered.room.owner));
            self.remember("", &room, Said::Happened);
        }
    }

    fn user_entered(&mut self, user: &User) {
        if self.logs_arrivals {
            self.remember(&user.name, &Hotel.translate("entered"), Said::Happened);
        }
    }

    fn user_left(&mut self, user: &User) {
        if self.logs_arrivals {
            self.remember(&user.name, &Hotel.translate("left"), Said::Happened);
        }
    }
}
