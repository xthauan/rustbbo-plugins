use plugins::prelude::*;

use crate::feedback::tell;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Door(Door, Option<String>),
    Trading(Trading),
}

#[part]
pub struct RoomAccess {
    #[skip]
    wanted: Option<Change>,
}

fn trading_named(word: &str) -> Option<Trading> {
    match word.trim().to_lowercase().as_str() {
        "on" | "everybody" | "all" => Some(Trading::Everybody),
        "off" | "nobody" | "none" => Some(Trading::Nobody),
        "rights" => Some(Trading::WithRights),
        _ => None,
    }
}

fn door_named(word: &str) -> Option<Door> {
    match word.trim().to_lowercase().as_str() {
        "open" => Some(Door::Open),
        "bell" | "doorbell" | "lock" => Some(Door::Doorbell),
        "hide" | "invisible" => Some(Door::Invisible),
        "password" => Some(Door::Password),
        _ => None,
    }
}

pub fn applied(settings: &RoomSettings, change: &Change) -> RoomSettings {
    let mut changed = settings.clone();
    match change {
        Change::Door(door, password) => {
            changed.door = *door;
            if *door == Door::Password {
                changed.password = password.clone();
            }
        }
        Change::Trading(trading) => changed.trading = *trading,
    }
    changed
}

impl RoomAccess {
    pub fn ask(&mut self, change: Change) {
        if !Room.info().is_some_and(|room| room.is_mine()) {
            return tell(Hotel.translate("Only in your own room"));
        }
        if let Change::Door(Door::Password, None) = change {
            return tell(Hotel.translate("Write the password after the command"));
        }
        self.wanted = Some(change);
        MyRoom.ask_settings();
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.group("Your room", |ui| {
            ui.row(|ui| {
                if ui.button("Open it").clicked() {
                    self.ask(Change::Door(Door::Open, None));
                }
                if ui.button("Doorbell").clicked() {
                    self.ask(Change::Door(Door::Doorbell, None));
                }
                if ui.button("Invisible").clicked() {
                    self.ask(Change::Door(Door::Invisible, None));
                }
            });
            ui.row(|ui| {
                ui.text("Trading:");
                if ui.button("Everybody").clicked() {
                    self.ask(Change::Trading(Trading::Everybody));
                }
                if ui.button("With rights").clicked() {
                    self.ask(Change::Trading(Trading::WithRights));
                }
                if ui.button("Nobody").clicked() {
                    self.ask(Change::Trading(Trading::Nobody));
                }
            });
            ui.text("A password is set with :lock and the password.").small();
        });
    }
}

#[events]
impl Events for RoomAccess {
    fn room_settings(&mut self, settings: &RoomSettings) {
        let Some(change) = self.wanted.take() else { return };
        if Room.info().is_some_and(|room| room.id == settings.room) {
            applied(settings, &change).save();
            tell(Hotel.translate("The room is changed"));
        }
    }
}

#[actions]
impl RoomAccess {
    /// Closes your room with a doorbell, or with a password when you write one.
    #[command("lock")]
    fn lock(&mut self, password: Option<String>) {
        match password.filter(|password| !password.trim().is_empty()) {
            Some(password) => self.ask(Change::Door(Door::Password, Some(password.trim().to_owned()))),
            None => self.ask(Change::Door(Door::Doorbell, None)),
        }
    }

    /// Opens your room to everybody.
    #[command("open")]
    fn open(&mut self) {
        self.ask(Change::Door(Door::Open, None));
    }

    /// Lets everybody, those with rights or nobody trade in your room: on, rights or off.
    #[command("trading")]
    fn trading(&mut self, who: String) {
        match trading_named(&who) {
            Some(trading) => self.ask(Change::Trading(trading)),
            None => tell(Hotel.translate("Write on, rights or off")),
        }
    }

    /// Changes who may enter your room: open, bell, hide, or password and the password.
    #[command("access")]
    fn access(&mut self, how: String) {
        let mut words = how.split_whitespace();
        let Some(door) = words.next().and_then(door_named) else {
            return tell(Hotel.translate("Write open, bell, hide, or password and the password"));
        };
        let password = words.next().map(str::to_owned);
        self.ask(Change::Door(door, password));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_the_commands_are_understood() {
        assert_eq!(
            (trading_named("ON"), trading_named("rights"), trading_named("maybe")),
            (Some(Trading::Everybody), Some(Trading::WithRights), None)
        );
        assert_eq!((door_named("hide"), door_named("lock"), door_named("x")), (Some(Door::Invisible), Some(Door::Doorbell), None));
    }
}
