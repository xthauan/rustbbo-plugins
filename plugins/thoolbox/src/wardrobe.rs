use plugins::prelude::*;

const MOST_OUTFITS: usize = 100;

#[saved]
pub struct Outfit {
    name: String,
    look: Look,
}

#[part]
pub struct Wardrobe {
    outfits: Vec<Outfit>,
    #[skip]
    typed: String,
}

impl Wardrobe {
    fn keep(&mut self, look: Look) {
        let name = if self.typed.trim().is_empty() {
            Hotel.translate(format!("Look {}", self.outfits.len() + 1))
        } else {
            self.typed.trim().to_owned()
        };
        self.outfits.push(Outfit { name, look });
        self.typed.clear();
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.text("Looks kept on this computer, as many as you like up to 100. Only the ones you own can be worn.").small();
        ui.row(|ui| {
            ui.input("Name", &mut self.typed).placeholder("Party, work…").longest(40);
            if self.outfits.len() < MOST_OUTFITS
                && ui.button("Keep my look").clicked()
                && let Some(me) = Me.about()
            {
                self.keep(me.look);
            }
        });
        if self.outfits.is_empty() {
            ui.text("No looks kept yet.").small();
            return;
        }
        let mut thrown = None;
        ui.list(300, |ui| {
            for (at, outfit) in self.outfits.iter().enumerate() {
                ui.id(at, |ui| {
                    ui.row(|ui| {
                        ui.avatar(&outfit.look).head();
                        ui.text(&outfit.name);
                        if ui.link("Wear").clicked() {
                            Me.wear(&outfit.look);
                        }
                        if ui.button("Forget").confirm(Hotel.translate(format!("Forget {}?", outfit.name))).clicked() {
                            thrown = Some(at);
                        }
                    });
                });
            }
        });
        if let Some(at) = thrown {
            self.outfits.remove(at);
        }
    }
}
