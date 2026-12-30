use std::collections::BTreeMap;

use plugins::prelude::*;

use crate::feedback::{switch, tell};
use crate::pattern::matches;

#[part]
pub struct View {
    hides_users: bool,
    hides_pets: bool,
    hides_bots: bool,
    hides_effects: bool,
    hides_furni: bool,
    hides_walls: bool,
    hides_floor: bool,
    clicks_through: bool,
    hides_on_ctrl_click: bool,
    #[skip]
    hidden_kinds: BTreeMap<String, String>,
    #[skip]
    hidden_furni: Vec<FurniId>,
    #[skip]
    typed: String,
}

impl View {
    pub fn apply(&self) {
        Scenery.clean_all();
        let mut users = Paint::new();
        if self.hides_users {
            users = users.hide();
        }
        if self.clicks_through {
            users = users.click_through();
        }
        if self.hides_effects {
            users = users.no_effect();
        }
        if self.hides_users || self.clicks_through || self.hides_effects {
            Things::Users.paint(&users);
        }
        if self.hides_bots {
            Things::Bots.hide();
        } else if self.hides_effects {
            Things::Bots.paint(&Paint::new().no_effect());
        }
        if self.hides_pets {
            Things::Pets.hide();
        }
        if self.hides_furni {
            Things::Furni.hide();
        }
        for code in self.hidden_kinds.keys() {
            Things::Class(code.clone()).hide();
        }
        for furni in &self.hidden_furni {
            Things::OneFurni(*furni).hide();
        }
        if self.hides_walls {
            Scenery.hide_walls();
        } else {
            Scenery.show_walls();
        }
        if self.hides_floor {
            Scenery.hide_floor();
        } else {
            Scenery.show_floor();
        }
    }

    pub fn is_hidden(&self, furni: &Furni) -> bool {
        self.hides_furni || self.hidden_kinds.contains_key(&furni.class.code) || self.hidden_furni.contains(&furni.id)
    }

    pub fn hide(&mut self, furni: &[Furni]) {
        for one in furni {
            if !self.hidden_furni.contains(&one.id) {
                self.hidden_furni.push(one.id);
            }
        }
        self.apply();
    }

    pub fn show(&mut self, furni: &[Furni]) {
        self.hidden_furni.retain(|id| !furni.iter().any(|one| one.id == *id));
        for one in furni {
            self.hidden_kinds.remove(&one.class.code);
        }
        self.apply();
    }

    fn hide_kinds(&mut self, pattern: &str) -> usize {
        let before = self.hidden_kinds.len();
        for furni in Furniture.all().into_iter().filter(|furni| matches(pattern, &furni.class.name)) {
            self.hidden_kinds.insert(furni.class.code, furni.class.name);
        }
        self.apply();
        self.hidden_kinds.len() - before
    }

    fn show_kinds(&mut self, pattern: &str) -> usize {
        let before = self.hidden_kinds.len();
        self.hidden_kinds.retain(|_, name| !matches(pattern, name));
        let room = Furniture.all();
        self.hidden_furni.retain(|id| !room.iter().any(|furni| furni.id == *id && matches(pattern, &furni.class.name)));
        self.apply();
        before - self.hidden_kinds.len()
    }

    fn show_everything(&mut self) {
        *self = Self::default();
        self.apply();
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.group("Hide, only for you", |ui| {
            ui.toggle("Everybody else", &mut self.hides_users);
            ui.toggle("Pets", &mut self.hides_pets);
            ui.toggle("Bots", &mut self.hides_bots);
            ui.toggle("The effects of people", &mut self.hides_effects);
            ui.toggle("Every furni", &mut self.hides_furni);
            ui.toggle("The walls and what hangs on them", &mut self.hides_walls);
            ui.toggle("The floor", &mut self.hides_floor).tip("You can still walk on it");
        });
        ui.group("Clicks", |ui| {
            ui.toggle("Click through people", &mut self.clicks_through).tip("Clicks reach the tile behind them");
            ui.toggle("Ctrl+click a furni to hide it", &mut self.hides_on_ctrl_click);
        });
        ui.group("Furni by name", |ui| {
            ui.input("Name", &mut self.typed).placeholder("Wildcards: * and ?").longest(60);
            ui.row(|ui| {
                if ui.button("Hide them").clicked() {
                    let typed = self.typed.clone();
                    self.hide_kinds(&typed);
                }
                if ui.button("Show them").clicked() {
                    let typed = self.typed.clone();
                    self.show_kinds(&typed);
                }
            });
            let hidden = self.hidden_kinds.len() + self.hidden_furni.len();
            if hidden > 0 {
                ui.text(Hotel.translate(format!("{hidden} hidden by name or one by one"))).small();
            }
        });
        if ui.button("Show everything again").clicked() {
            self.show_everything();
        }
    }
}

#[events]
impl Events for View {
    fn settings_changed(&mut self) {
        self.apply();
    }

    fn room_left(&mut self, _: &RoomLeft) {
        self.hidden_furni.clear();
        self.apply();
    }

    fn click(&mut self, click: &mut Click) {
        if let Target::Furni(furni) = &click.target
            && self.hides_on_ctrl_click
            && click.held.ctrl
        {
            let furni = furni.clone();
            self.hide(std::slice::from_ref(&furni));
            click.cancel();
        }
    }
}

#[actions]
impl View {
    /// Lets your clicks go through people to the tile behind them, or stops it.
    #[command("ct")]
    fn click_through(&mut self) {
        switch("Click through people", &mut self.clicks_through);
        self.apply();
    }

    /// Hides, only for you, the furni whose name matches. * and ? are wildcards.
    #[command("hf")]
    #[command("hidefurni")]
    fn hide_named(&mut self, name: String) {
        let hidden = self.hide_kinds(&name);
        tell(Hotel.translate(format!("{hidden} kinds of furni hidden")));
    }

    /// Shows again the furni whose name matches, or every one without a name.
    #[command("sf")]
    #[command("showfurni")]
    fn show_named(&mut self, name: String) {
        let shown = self.show_kinds(&name);
        tell(Hotel.translate(format!("{shown} kinds of furni shown again")));
    }
}
