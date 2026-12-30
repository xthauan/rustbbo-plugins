use plugins::prelude::*;

use crate::pattern::matches;

#[part]
pub struct FriendList {
    only_online: bool,
    #[skip]
    typed: String,
}

impl FriendList {
    pub fn draw(&mut self, ui: &mut Ui) {
        let friends = Friends.all();
        let online = friends.iter().filter(|friend| friend.is_online).count();
        ui.text(Hotel.translate(format!("{} friends, {online} online", friends.len()))).small();
        ui.input("Look for", &mut self.typed).placeholder("Name or motto");
        ui.toggle("Only those who are online", &mut self.only_online);
        let typed = self.typed.clone();
        let shown = friends
            .iter()
            .filter(|friend| !self.only_online || friend.is_online)
            .filter(|friend| matches(&typed, &friend.name) || matches(&typed, &friend.motto));
        ui.list(300, |ui| {
            for friend in shown {
                ui.id(friend.id, |ui| {
                    ui.row(|ui| {
                        ui.avatar(&friend.look).head();
                        let name = ui.text(&friend.name);
                        if friend.is_online {
                            name.bold()
                        } else {
                            name.color(Color::GREY)
                        };
                        if friend.is_online && friend.can_be_followed && ui.link("Follow").clicked() {
                            friend.follow();
                        }
                        if ui.link("Chat").clicked() {
                            friend.open_chat();
                        }
                        if ui.button("Remove").confirm(Hotel.translate(format!("Remove {} from your friends?", friend.name))).clicked() {
                            friend.remove();
                        }
                        ui.text(&friend.motto).small().color(Color::GREY);
                    });
                });
            }
        });
    }
}
