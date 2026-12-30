use plugins::prelude::*;

pub const ID: &str = "thoolbox";
const XABBO: &str = "https://github.com/xabbo/xabbo";

pub fn draw_commands(ui: &mut Ui) {
    ui.text("Write them in the chat. Only you see what they answer.").small();
    let commands: Vec<CommandInfo> = Chat.commands().into_iter().filter(|command| command.plugin.as_deref() == Some(ID)).collect();
    ui.list(340, |ui| {
        for command in &commands {
            ui.id(&command.name, |ui| {
                ui.row(|ui| {
                    ui.text(format!(":{}", command.name)).bold();
                    ui.text(&command.description).small();
                });
            });
        }
    });
}

pub fn draw_credits(ui: &mut Ui) {
    ui.title("THoolbox");
    ui.text("Made by Thauan for Rustbbo.");
    ui.group("Thanks to xabbo", |ui| {
        ui.text(
            "Most of these tools follow xabbo, the extension for G-Earth made by the xabbo project and shared under the MIT License. \
             THoolbox is written anew for Rustbbo and uses none of its code.",
        )
        .small();
        if ui.link("xabbo on GitHub").clicked() {
            Web.open(XABBO);
        }
    });
    ui.group("Only for you", |ui| {
        ui.text("What it hides, mutes and shows changes only your screen. What it does in your name, such as moderating, picking up furni or letting friends in, is done like if you did it, and each tool can be turned off.").small();
    });
}
