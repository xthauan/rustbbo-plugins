use plugins::prelude::*;

use crate::feedback::tell;

const MOST_MINUTES: u32 = 30_000;
const SIDES: [(&str, Direction); 8] = [
    ("n", Direction::North),
    ("ne", Direction::NorthEast),
    ("e", Direction::East),
    ("se", Direction::SouthEast),
    ("s", Direction::South),
    ("sw", Direction::SouthWest),
    ("w", Direction::West),
    ("nw", Direction::NorthWest),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
pub enum ClickAction {
    #[default]
    #[label("Mute")]
    Mute,
    #[label("Kick")]
    Kick,
    #[label("Ban for an hour")]
    BanForAnHour,
    #[label("Ban for a day")]
    BanForADay,
    #[label("Ban for ever")]
    BanForEver,
}

#[part]
pub struct General {
    stays_still: bool,
    turns_to_the_tile: bool,
    keeps_facing: bool,
    refuses_trades: bool,
    lets_friends_in: bool,
    moderates_on_click: bool,
    click_action: ClickAction,
    #[default(5)]
    mute_minutes: u32,
    #[default(true)]
    spares_friends: bool,
    blocks_using_furni: bool,
    tells_about_furni: bool,
    drops_hand_items: bool,
}

pub fn side_named(name: &str) -> Option<Direction> {
    SIDES.iter().find(|(short, _)| short.eq_ignore_ascii_case(name.trim())).map(|&(_, side)| side)
}

fn about(furni: &Furni) -> String {
    let place = furni.tile.map_or_else(|| Hotel.translate("on a wall"), |tile| tile.to_string());
    format!("{} · {} · #{} · {place} · {}", furni.class.name, furni.class.code, furni.id.number, furni.owner)
}

impl General {
    fn moderate(&self, user: &User) {
        let name = &user.name;
        let done = match self.click_action {
            ClickAction::Mute => {
                user.mute(self.mute_minutes);
                Hotel.translate(format!("Muted {name}"))
            }
            ClickAction::Kick => {
                user.kick();
                Hotel.translate(format!("Kicked {name}"))
            }
            ClickAction::BanForAnHour | ClickAction::BanForADay | ClickAction::BanForEver => {
                user.ban(match self.click_action {
                    ClickAction::BanForADay => BanTime::Day,
                    ClickAction::BanForEver => BanTime::Forever,
                    _ => BanTime::Hour,
                });
                Hotel.translate(format!("Banned {name}"))
            }
        };
        tell(done);
    }

    fn may_moderate(&self, user: &User) -> bool {
        self.moderates_on_click && !user.is_me && !user.is_staff && !(self.spares_friends && user.is_friend)
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.group("Moving", |ui| {
            ui.toggle("Do not walk when I click the floor", &mut self.stays_still);
            ui.enabled(self.stays_still, |ui| {
                ui.toggle("Turn to that tile instead", &mut self.turns_to_the_tile);
            });
            ui.toggle("Do not turn when I click somebody", &mut self.keeps_facing);
        });
        ui.group("Trades and the door", |ui| {
            ui.toggle("Refuse every trade", &mut self.refuses_trades);
            ui.toggle("Let my friends in when they ring", &mut self.lets_friends_in).tip("Where you may open the door");
        });
        ui.group("Moderate with a click", |ui| {
            ui.text("Clicking somebody does this to them at once, where you have the rights to. Staff are never touched.").small();
            ui.toggle("Moderate when I click somebody", &mut self.moderates_on_click);
            ui.enabled(self.moderates_on_click, |ui| {
                ui.choice("What it does", &mut self.click_action);
                if self.click_action == ClickAction::Mute {
                    ui.number("Minutes", &mut self.mute_minutes, 1..=MOST_MINUTES);
                }
                ui.toggle("Leave my friends alone", &mut self.spares_friends);
            });
        });
        ui.group("Furni", |ui| {
            ui.toggle("Do not use furni when I double-click them", &mut self.blocks_using_furni);
            ui.toggle("Ctrl+click a furni to see what it is", &mut self.tells_about_furni);
        });
        ui.group("Hand items", |ui| {
            ui.toggle("Drop what I am given", &mut self.drops_hand_items);
        });
    }
}

#[events]
impl Events for General {
    fn walk(&mut self, step: &mut Walk) {
        if self.stays_still {
            step.cancel();
            if self.turns_to_the_tile {
                Me.look_at(step.tile);
            }
        }
    }

    fn turn(&mut self, turn: &mut Turn) {
        if self.keeps_facing {
            turn.cancel();
        }
    }

    fn trade_asked(&mut self, asked: &mut TradeAsked) {
        if self.refuses_trades {
            asked.cancel();
            tell(Hotel.translate(format!("Trade of {} refused", asked.name)));
        }
    }

    fn doorbell(&mut self, bell: &mut Doorbell) {
        if self.lets_friends_in && Friends.named(&bell.name).is_some() {
            bell.let_in();
            bell.cancel();
            tell(Hotel.translate(format!("{} let in", bell.name)));
        }
    }

    fn click(&mut self, click: &mut Click) {
        match &click.target {
            Target::Furni(furni) if self.tells_about_furni && click.held.ctrl => {
                tell(about(furni));
                click.cancel();
            }
            Target::User(user) if self.may_moderate(user) => self.moderate(user),
            _ => {}
        }
    }

    fn use_furni(&mut self, used: &mut UseFurni) {
        if self.blocks_using_furni {
            used.cancel();
        }
    }

    fn user_hand_item(&mut self, change: &HandItemChange) {
        if self.drops_hand_items && change.user.is_me && change.item.is_some() {
            Me.drop_hand_item();
        }
    }
}

#[actions]
impl General {
    /// Turns your avatar to a side: n, ne, e, se, s, sw, w or nw.
    #[command("turn")]
    fn turn_to(&mut self, side: String) {
        let Some(side) = side_named(&side) else {
            return tell(Hotel.translate("Write n, ne, e, se, s, sw, w or nw"));
        };
        if let Some(tile) = Me.tile() {
            Me.look_at(side.from(tile));
        }
    }

    /// Changes your motto.
    #[command("motto")]
    fn change_motto(&mut self, motto: String) {
        Me.change_motto(&motto);
    }

    /// Goes to a room by its number.
    #[command("goto")]
    fn go_to(&mut self, room: i32) {
        Room.go(room);
    }

    /// Leaves the room.
    #[command("exit")]
    fn exit(&mut self) {
        Room.leave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sides_are_written_like_a_compass() {
        assert_eq!((side_named("NE"), side_named(" w "), side_named("up")), (Some(Direction::NorthEast), Some(Direction::West), None));
    }
}
