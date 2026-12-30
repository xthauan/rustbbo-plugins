use plugins::prelude::*;

const NAME: &str = "{name}";
const ARRIVALS: &str = "Arrivals";

#[plugin]
struct Thoolbox {
    #[default(true)]
    tells_arrivals: bool,
    #[default(Bubble::NoticeSkull)]
    arrival_bubble: Bubble,
    #[default("{name}")]
    arrival_message: String,
}

impl Thoolbox {
    fn arrival(&self, name: &str) -> String {
        let message = if self.arrival_message.trim().is_empty() { NAME } else { self.arrival_message.as_str() };
        message.replace(NAME, name)
    }

    fn draw_arrivals(&mut self, ui: &mut Ui) {
        ui.group("Who enters the room", |ui| {
            ui.text("When somebody enters, your avatar shows a bubble with their name. Only you see it.").small();
            ui.toggle("Show who enters", &mut self.tells_arrivals);
            ui.enabled(self.tells_arrivals, |ui| {
                if ui.choice("Bubble", &mut self.arrival_bubble).changed() {
                    self.arrival_bubble.notice(self.arrival("Pip"));
                }
                ui.input("Message", &mut self.arrival_message).placeholder(NAME).longest(100);
                ui.text(format!("{NAME} is the name of who enters.")).small();
                if ui.button("Try it").clicked() {
                    self.arrival_bubble.notice(self.arrival("Pip"));
                }
            });
        });
    }
}

#[events]
impl Events for Thoolbox {
    fn user_entered(&mut self, user: &User) {
        if self.tells_arrivals && !user.is_me {
            self.arrival_bubble.notice(self.arrival(&user.name));
        }
    }
}

#[actions]
impl Thoolbox {
    /// Opens the tools of THoolbox.
    #[window("THoolbox", width = 360)]
    #[command("thoolbox")]
    #[toolbar("icon.png", "THoolbox")]
    fn panel(&mut self, ui: &mut Ui) {
        ui.tab(ARRIVALS, |ui| self.draw_arrivals(ui));
    }
}

#[cfg(test)]
mod tests {
    use plugins::testing::Client;

    use super::*;

    #[test]
    fn who_enters_is_shown_over_my_avatar_with_a_skull() {
        let mut client = Client::with(Thoolbox::default());
        client.enters("Pip");
        assert!(client.did(|| Bubble::NoticeSkull.notice("Pip")), "{:?}", client.done());
    }

    #[test]
    fn the_bubble_and_the_message_can_be_chosen() {
        let mut client = Client::with(Thoolbox::default());
        let mut window = client.open(Thoolbox::PANEL);
        window.tab(ARRIVALS).pick("Bubble", "Notice skull two").write("Message", "☠ {name} is here");
        client.enters("Pip");
        assert!(client.did(|| Bubble::NoticeSkullTwo.notice("☠ Pip is here")), "{:?}", client.done());
    }

    #[test]
    fn an_empty_message_still_says_the_name() {
        let thoolbox = Thoolbox { arrival_message: "  ".into(), ..Thoolbox::default() };
        assert_eq!(thoolbox.arrival("Pip"), "Pip");
    }

    #[test]
    fn nothing_is_shown_for_me_or_when_it_is_off() {
        let mut client = Client::with(Thoolbox::default());
        let name = client.me().name;
        client.enters(User { name, is_me: true, ..User::default() });
        client.open(Thoolbox::PANEL).tab(ARRIVALS).toggle("Show who enters");
        client.enters("Pip");
        assert!(!client.done().iter().any(|done| done.contains("notice")), "{:?}", client.done());
    }
}
