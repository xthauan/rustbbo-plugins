use plugins::prelude::*;

pub const NAME: &str = "{name}";

#[part]
pub struct Arrivals {
    #[default(true)]
    tells_arrivals: bool,
    #[default(Bubble::NoticeSkull)]
    bubble: Bubble,
    #[default("{name}")]
    message: String,
}

impl Arrivals {
    fn arrival(&self, name: &str) -> String {
        let message = if self.message.trim().is_empty() { NAME } else { self.message.as_str() };
        message.replace(NAME, name)
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.group("Who enters the room", |ui| {
            ui.text("When somebody enters, your avatar shows a bubble with their name. Only you see it.").small();
            ui.toggle("Show who enters", &mut self.tells_arrivals);
            ui.enabled(self.tells_arrivals, |ui| {
                if ui.choice("Bubble", &mut self.bubble).changed() {
                    self.bubble.notice(self.arrival("Pip"));
                }
                ui.input("Message", &mut self.message).placeholder(NAME).longest(100);
                ui.text(format!("{NAME} is the name of who enters.")).small();
                if ui.button("Try it").clicked() {
                    self.bubble.notice(self.arrival("Pip"));
                }
            });
        });
    }
}

#[events]
impl Events for Arrivals {
    fn user_entered(&mut self, user: &User) {
        if self.tells_arrivals && !user.is_me {
            self.bubble.notice(self.arrival(&user.name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_message_still_says_the_name() {
        let arrivals = Arrivals { message: "  ".into(), ..Arrivals::default() };
        assert_eq!(arrivals.arrival("Pip"), "Pip");
    }
}
