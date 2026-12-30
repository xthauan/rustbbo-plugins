mod about;
mod arrivals;
mod feedback;
mod friends;
mod game_data;
mod general;
mod inventory;
mod pattern;
mod room;
mod talk;
mod view;
mod wardrobe;

use plugins::prelude::*;

use arrivals::Arrivals;
use friends::FriendList;
use game_data::GameData;
use general::General;
use inventory::InventoryView;
use room::{Bans, Parts, RoomAccess, RoomFurni, RoomUsers, Visitors};
use talk::Talk;
use view::View;
use wardrobe::Wardrobe;

const GENERAL: &str = "General";
const HIDE: &str = "Hide";
const ARRIVALS: &str = "Arrivals";
const CHAT: &str = "Chat";
const ROOM: &str = "Room";
const FRIENDS: &str = "Friends";
const INVENTORY: &str = "Inventory";
const WARDROBE: &str = "Wardrobe";
const GAME_DATA: &str = "Game data";
const COMMANDS: &str = "Commands";
const ABOUT: &str = "About";

#[plugin]
struct Thoolbox {
    #[part]
    general: General,
    #[part]
    view: View,
    #[part]
    arrivals: Arrivals,
    #[part]
    talk: Talk,
    #[part]
    users: RoomUsers,
    #[part]
    visitors: Visitors,
    #[part]
    furni: RoomFurni,
    #[part]
    bans: Bans,
    #[part]
    access: RoomAccess,
    #[part]
    friends: FriendList,
    #[part]
    inventory: InventoryView,
    #[part]
    wardrobe: Wardrobe,
    #[part]
    game_data: GameData,
}

#[actions]
impl Thoolbox {
    /// Opens the tools of THoolbox.
    #[window("THoolbox", width = 680, height = 520)]
    #[command("thoolbox")]
    #[toolbar("icon.png", "THoolbox")]
    fn panel(&mut self, ui: &mut Ui) {
        ui.tab(GENERAL, |ui| self.general.draw(ui));
        ui.tab(HIDE, |ui| self.view.draw(ui));
        ui.tab(ARRIVALS, |ui| self.arrivals.draw(ui));
        ui.tab(CHAT, |ui| self.talk.draw(ui));
        ui.tab(ROOM, |ui| {
            let parts = Parts {
                users: &mut self.users,
                visitors: &mut self.visitors,
                furni: &mut self.furni,
                bans: &mut self.bans,
                access: &mut self.access,
                view: &mut self.view,
            };
            room::draw(ui, parts);
        });
        ui.tab(FRIENDS, |ui| self.friends.draw(ui));
        ui.tab(INVENTORY, |ui| self.inventory.draw(ui));
        ui.tab(WARDROBE, |ui| self.wardrobe.draw(ui));
        ui.tab(GAME_DATA, |ui| self.game_data.draw(ui));
        ui.tab(COMMANDS, about::draw_commands);
        ui.tab(ABOUT, about::draw_credits);
    }
}

#[cfg(test)]
mod tests;
