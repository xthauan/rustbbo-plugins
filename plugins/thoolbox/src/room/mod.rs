mod access;
mod bans;
mod furni;
mod users;
mod visitors;

use plugins::prelude::*;

pub use access::RoomAccess;
pub use bans::Bans;
pub use furni::RoomFurni;
pub use users::RoomUsers;
pub use visitors::Visitors;

use crate::view::View;

pub const INFO: &str = "Info";
pub const USERS: &str = "Users";
pub const VISITORS: &str = "Visitors";
pub const FURNI: &str = "Furni";
pub const BANS: &str = "Bans";

pub struct Parts<'a> {
    pub users: &'a mut RoomUsers,
    pub visitors: &'a mut Visitors,
    pub furni: &'a mut RoomFurni,
    pub bans: &'a mut Bans,
    pub access: &'a mut RoomAccess,
    pub view: &'a mut View,
}

fn rights(rights: RoomRights) -> String {
    match rights {
        RoomRights::Rights => Hotel.translate("You have rights"),
        RoomRights::Member => Hotel.translate("You may decorate it as a member of its group"),
        RoomRights::Admin => Hotel.translate("You are an administrator of its group"),
        RoomRights::Owner => Hotel.translate("It is your room"),
        RoomRights::Moderator => Hotel.translate("You are a moderator of the hotel"),
        _ => Hotel.translate("You are a visitor"),
    }
}

fn draw_info(ui: &mut Ui, room: &RoomInfo, access: &mut RoomAccess) {
    ui.title(&room.name);
    ui.text(Hotel.translate(format!("By {}", room.owner)));
    if !room.description.is_empty() {
        ui.text(&room.description).small();
    }
    ui.text(Hotel.translate(format!("Room number: {}", room.id))).small();
    ui.text(Hotel.translate(format!("Up to {} people", room.most_users))).small();
    ui.text(Hotel.translate(format!("Score: {}", room.score))).small();
    if !room.tags.is_empty() {
        ui.text(Hotel.translate(format!("Tags: {}", room.tags.join(", ")))).small();
    }
    ui.text(rights(room.rights));
    ui.row(|ui| {
        if ui.button("Copy its number").clicked() {
            Clipboard.write(room.id.to_string());
        }
        if ui.button("Enter it again").clicked() {
            Room.reload();
        }
    });
    if room.is_mine() {
        access.draw(ui);
    }
}

pub fn draw(ui: &mut Ui, parts: Parts<'_>) {
    let Some(room) = Room.info() else {
        ui.text("Enter a room to see it here.");
        return;
    };
    ui.tab(INFO, |ui| draw_info(ui, &room, parts.access));
    ui.tab(USERS, |ui| parts.users.draw(ui));
    ui.tab(VISITORS, |ui| parts.visitors.draw(ui));
    ui.tab(FURNI, |ui| parts.furni.draw(ui, parts.view));
    ui.tab(BANS, |ui| parts.bans.draw(ui, &room));
}
