use plugins::prelude::*;

pub const FURNI: &str = "Furni";
pub const TEXTS: &str = "Texts";
pub const VARIABLES: &str = "Variables";

#[part]
pub struct GameData {
    #[skip]
    words: String,
    #[skip]
    text_key: String,
    #[skip]
    variable: String,
}

fn what_it_is(class: &FurniClass) -> String {
    let mut traits = vec![format!("{}×{}", class.width, class.length)];
    if class.on_wall {
        traits.push(Hotel.translate("on the wall"));
    }
    if class.can_sit {
        traits.push(Hotel.translate("to sit"));
    }
    if class.can_lie {
        traits.push(Hotel.translate("to lie"));
    }
    if class.can_walk {
        traits.push(Hotel.translate("to walk on"));
    }
    traits.join(" · ")
}

fn draw_found(ui: &mut Ui, found: Option<String>, what: &str) {
    match found {
        Some(value) => {
            ui.text(&value);
            if ui.button("Copy it").clicked() {
                Clipboard.write(&value);
            }
        }
        None if !what.trim().is_empty() => {
            ui.text("The hotel has nothing with this name.").small().color(Color::GREY);
        }
        None => {}
    }
}

impl GameData {
    fn draw_furni(&mut self, ui: &mut Ui) {
        ui.input("Look for", &mut self.words).placeholder("Name or code").longest(60);
        if self.words.trim().is_empty() {
            ui.text("Write a name or a code of a furni of the hotel.").small();
            return;
        }
        let found = Furniture.search_classes(self.words.trim());
        ui.text(Hotel.translate(format!("{} found", found.len()))).small();
        ui.list(320, |ui| {
            for class in &found {
                ui.id(&class.code, |ui| {
                    ui.row(|ui| {
                        ui.furni_icon(&class.code);
                        ui.text(&class.name).bold();
                        ui.text(&class.code).small();
                        ui.text(what_it_is(class)).small().color(Color::GREY);
                        if ui.link("Copy the code").clicked() {
                            Clipboard.write(&class.code);
                        }
                    });
                });
            }
        });
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.tab(FURNI, |ui| self.draw_furni(ui));
        ui.tab(TEXTS, |ui| {
            ui.text("The texts of the hotel, by their key, such as navigator.title.").small();
            ui.input("Key", &mut self.text_key).longest(120);
            let found = Some(self.text_key.trim()).filter(|key| !key.is_empty()).and_then(|key| Hotel.text(key));
            draw_found(ui, found, &self.text_key);
        });
        ui.tab(VARIABLES, |ui| {
            ui.text("The variables of the hotel, by their name.").small();
            ui.input("Name", &mut self.variable).longest(120);
            let found = Some(self.variable.trim()).filter(|name| !name.is_empty()).and_then(|name| Hotel.external_variable(name));
            draw_found(ui, found, &self.variable);
        });
    }
}
