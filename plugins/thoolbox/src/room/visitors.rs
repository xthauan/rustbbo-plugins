use plugins::prelude::*;

use crate::feedback::clock;
use crate::pattern::matches;

#[derive(Debug, Clone)]
struct Visitor {
    name: String,
    entered: String,
    left: Option<String>,
    visits: u32,
}

#[part]
pub struct Visitors {
    #[skip]
    seen: Vec<Visitor>,
    #[skip]
    typed: String,
}

impl Visitors {
    pub fn draw(&mut self, ui: &mut Ui) {
        ui.text("Who entered since you came in. It starts again in each room.").small();
        ui.input("Look for", &mut self.typed).placeholder("Name");
        let typed = self.typed.clone();
        let shown: Vec<&Visitor> = self.seen.iter().filter(|visitor| matches(&typed, &visitor.name)).collect();
        if shown.is_empty() {
            ui.text("Nobody yet.").small();
        }
        ui.list(260, |ui| {
            for visitor in shown {
                ui.id(&visitor.name, |ui| {
                    ui.row(|ui| {
                        ui.text(&visitor.name).bold();
                        ui.text(Hotel.translate(format!("entered {}", visitor.entered))).small();
                        match &visitor.left {
                            Some(time) => ui.text(Hotel.translate(format!("left {time}"))).small().color(Color::GREY),
                            None => ui.text("is here").small().color(Color::GREEN),
                        };
                        if visitor.visits > 1 {
                            ui.text(Hotel.translate(format!("{} times", visitor.visits))).small();
                        }
                    });
                });
            }
        });
    }
}

#[events]
impl Events for Visitors {
    fn room_entered(&mut self, entered: &RoomEntered) {
        if !entered.was_here {
            self.seen.clear();
        }
    }

    fn user_entered(&mut self, user: &User) {
        if user.is_me {
            return;
        }
        match self.seen.iter_mut().find(|visitor| visitor.name == user.name) {
            Some(visitor) => {
                visitor.visits += 1;
                visitor.entered = clock();
                visitor.left = None;
            }
            None => self.seen.push(Visitor { name: user.name.clone(), entered: clock(), left: None, visits: 1 }),
        }
    }

    fn user_left(&mut self, user: &User) {
        if let Some(visitor) = self.seen.iter_mut().find(|visitor| visitor.name == user.name) {
            visitor.left = Some(clock());
        }
    }
}
