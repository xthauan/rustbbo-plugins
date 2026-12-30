use plugins::prelude::*;

#[part]
pub struct Bans {
    #[skip]
    banned: Option<Vec<BannedUser>>,
}

impl Bans {
    pub fn draw(&mut self, ui: &mut Ui, room: &RoomInfo) {
        if !room.is_mine() {
            ui.text("Only the owner of the room sees who may not enter it.");
            return;
        }
        if ui.button("Load who is banned").clicked() {
            MyRoom.ask_bans();
        }
        let Some(banned) = &mut self.banned else {
            ui.text("Press the button to see them.").small();
            return;
        };
        if banned.is_empty() {
            ui.text("Nobody is banned.").small();
            return;
        }
        let mut forgiven = None;
        ui.list(260, |ui| {
            for (at, user) in banned.iter().enumerate() {
                ui.id(user.id, |ui| {
                    ui.row(|ui| {
                        ui.text(&user.name);
                        if ui.link("Unban").clicked() {
                            user.unban();
                            forgiven = Some(at);
                        }
                    });
                });
            }
        });
        if let Some(at) = forgiven {
            banned.remove(at);
        }
    }
}

#[events]
impl Events for Bans {
    fn room_bans(&mut self, bans: &RoomBans) {
        self.banned = Some(bans.users.clone());
    }

    fn room_left(&mut self, _: &RoomLeft) {
        self.banned = None;
    }
}
