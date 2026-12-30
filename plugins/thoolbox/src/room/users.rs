use plugins::prelude::*;

use crate::feedback::tell;
use crate::pattern::matches;

const MOST_MINUTES: u32 = 30_000;

#[part]
pub struct RoomUsers {
    #[default(true)]
    shows_bots: bool,
    #[default(true)]
    shows_pets: bool,
    #[default(5)]
    mute_minutes: u32,
    #[skip]
    typed: String,
    #[skip]
    chosen: Option<i32>,
}

fn ban_time(word: Option<&str>) -> Option<BanTime> {
    match word.map(str::trim).unwrap_or_default().to_lowercase().as_str() {
        "" | "hour" | "h" => Some(BanTime::Hour),
        "day" | "d" => Some(BanTime::Day),
        "perm" | "ever" | "forever" => Some(BanTime::Forever),
        _ => None,
    }
}

impl RoomUsers {
    fn draw_chosen(&mut self, ui: &mut Ui, user: &User) {
        ui.group(&user.name, |ui| {
            if !user.motto.is_empty() {
                ui.text(&user.motto).small().italic();
            }
            ui.row(|ui| {
                if ui.button("Profile").clicked() {
                    user.open_profile();
                }
                if ui.button("Copy the name").clicked() {
                    Clipboard.write(&user.name);
                }
                if ui.button("Copy the look").clicked() {
                    Clipboard.write(&user.look.figure);
                }
                if !user.is_me && ui.button("Ask to trade").clicked() {
                    user.trade();
                }
            });
            if user.is_me || user.is_staff {
                return;
            }
            ui.row(|ui| {
                ui.number("Minutes", &mut self.mute_minutes, 1..=MOST_MINUTES);
                if ui.button("Mute").clicked() {
                    user.mute(self.mute_minutes);
                }
                if ui.button("Kick").confirm(Hotel.translate(format!("Kick {}?", user.name))).clicked() {
                    user.kick();
                }
            });
            ui.row(|ui| {
                let ask = Hotel.translate(format!("Ban {}?", user.name));
                if ui.button("Ban for an hour").confirm(&ask).clicked() {
                    user.ban(BanTime::Hour);
                }
                if ui.button("Ban for a day").confirm(&ask).clicked() {
                    user.ban(BanTime::Day);
                }
                if ui.button("Ban for ever").confirm(&ask).clicked() {
                    user.ban(BanTime::Forever);
                }
            });
        });
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let users = Users.all();
        let (bots, pets) = (Room.bots(), Room.pets());
        ui.input("Look for", &mut self.typed).placeholder("Name or motto");
        ui.row(|ui| {
            ui.toggle("Bots", &mut self.shows_bots);
            ui.toggle("Pets", &mut self.shows_pets);
        });
        let typed = self.typed.clone();
        let wanted = |name: &str, motto: &str| matches(&typed, name) || matches(&typed, motto);
        ui.text(Hotel.translate(format!("{} people, {} bots, {} pets", users.len(), bots.len(), pets.len()))).small();
        ui.list(200, |ui| {
            for user in users.iter().filter(|user| wanted(&user.name, &user.motto)) {
                ui.id(user.index, |ui| {
                    ui.row(|ui| {
                        ui.avatar(&user.look).head();
                        if ui.link(&user.name).clicked() {
                            self.chosen = Some(user.id);
                        }
                        if user.is_me {
                            ui.text("you").small();
                        } else if user.is_friend {
                            ui.text("friend").small().color(Color::GREEN);
                        }
                        if user.is_staff {
                            ui.text("staff").small().color(Color::RED);
                        }
                        ui.text(&user.motto).small().color(Color::GREY);
                    });
                });
            }
            if self.shows_bots {
                for bot in bots.iter().filter(|bot| wanted(&bot.name, &bot.motto)) {
                    ui.id(("bot", bot.index), |ui| {
                        ui.row(|ui| {
                            ui.text(&bot.name);
                            ui.text("bot").small().color(Color::GREY);
                        });
                    });
                }
            }
            if self.shows_pets {
                for pet in pets.iter().filter(|pet| wanted(&pet.name, &pet.owner)) {
                    ui.id(("pet", pet.index), |ui| {
                        ui.row(|ui| {
                            ui.text(&pet.name);
                            ui.text(Hotel.translate(format!("pet of {}", pet.owner))).small().color(Color::GREY);
                        });
                    });
                }
            }
        });
        if let Some(user) = self.chosen.and_then(|id| users.iter().find(|user| user.id == id)) {
            let user = user.clone();
            self.draw_chosen(ui, &user);
        } else {
            ui.text("Click a name to see what you can do.").small();
        }
    }
}

#[actions]
impl RoomUsers {
    /// Bans somebody from the room: hour, day or perm.
    #[command("ban")]
    fn ban(&mut self, user: User, time: Option<String>) {
        let Some(time) = ban_time(time.as_deref()) else {
            return tell(Hotel.translate("Write hour, day or perm"));
        };
        user.ban(time);
        tell(Hotel.translate(format!("Banned {}", user.name)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ban_lasts_an_hour_unless_it_says_otherwise() {
        assert_eq!(ban_time(None), Some(BanTime::Hour));
        assert_eq!((ban_time(Some("DAY")), ban_time(Some("perm"))), (Some(BanTime::Day), Some(BanTime::Forever)));
        assert_eq!(ban_time(Some("week")), None);
    }
}
