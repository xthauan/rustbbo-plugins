use plugins::prelude::*;

use crate::pattern::matches;

#[part]
pub struct InventoryView {
    #[skip]
    typed: String,
}

impl InventoryView {
    pub fn draw(&mut self, ui: &mut Ui) {
        if !Inventory.is_loaded(Belongings::Furni) {
            ui.text("Open your inventory once, so that THoolbox can read it.");
            if ui.button("Open the inventory").clicked() {
                Page::Inventory.open();
            }
            return;
        }
        ui.input("Look for", &mut self.typed).placeholder("Name. Wildcards: * and ?");
        let typed = self.typed.clone();
        let kinds: Vec<OwnedKind> = Inventory.kinds().into_iter().filter(|kind| matches(&typed, &kind.class.name)).collect();
        let total: u32 = kinds.iter().map(|kind| kind.count).sum();
        ui.text(Hotel.translate(format!("{total} furni, {} kinds", kinds.len()))).small();
        let is_trading = Trade.state().is_some();
        if is_trading {
            ui.text("A trade is open: Offer puts one in it.").small().color(Color::GREEN);
        }
        ui.list(300, |ui| {
            for kind in &kinds {
                ui.id(&kind.class.code, |ui| {
                    ui.row(|ui| {
                        ui.furni_icon(&kind.class.code);
                        ui.text(format!("{} ×{}", kind.class.name, kind.count));
                        if ui.link("Place").clicked()
                            && let Some(furni) = Inventory.find(&kind.class.name)
                        {
                            furni.place();
                        }
                        if is_trading
                            && ui.link("Offer").clicked()
                            && let Some(furni) = Inventory.find(&kind.class.name)
                        {
                            furni.offer();
                        }
                    });
                });
            }
        });
    }
}
