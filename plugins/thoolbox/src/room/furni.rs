use std::collections::{BTreeMap, VecDeque};

use plugins::prelude::*;

use crate::feedback::tell;
use crate::pattern::matches;
use crate::view::View;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    PickUp,
    Use,
}

#[part]
pub struct RoomFurni {
    #[default(300)]
    interval_ms: u32,
    #[skip]
    typed: String,
    #[skip]
    queue: VecDeque<(Job, FurniId)>,
    #[skip]
    worker: Timer,
}

fn my_id() -> Option<i32> {
    Me.about().map(|me| me.id)
}

fn named(pattern: &str) -> Vec<Furni> {
    Furniture.all().into_iter().filter(|furni| matches(pattern, &furni.class.name) || matches(pattern, &furni.class.code)).collect()
}

fn kinds(furni: Vec<Furni>) -> BTreeMap<String, Vec<Furni>> {
    let mut kinds: BTreeMap<String, Vec<Furni>> = BTreeMap::new();
    for one in furni {
        kinds.entry(one.class.name.clone()).or_default().push(one);
    }
    kinds
}

impl RoomFurni {
    fn start(&mut self, job: Job, furni: &[Furni]) {
        if furni.is_empty() {
            return tell(Hotel.translate("No furni matches"));
        }
        self.queue.extend(furni.iter().map(|one| (job, one.id)));
        tell(Hotel.translate(format!("{} furni, one every {} ms. :cancel stops it", self.queue.len(), self.interval_ms)));
        if self.worker.is_stopped() {
            self.worker.automate(Duration::from_millis(u64::from(self.interval_ms)), |part: &mut Self| part.work());
        }
    }

    fn work(&mut self) {
        let Some((job, id)) = self.queue.pop_front() else {
            self.worker.stop();
            return tell(Hotel.translate("Done"));
        };
        let Some(furni) = Furniture.with_id(id) else { return };
        match job {
            Job::PickUp => furni.pick_up(),
            Job::Use => furni.use_it(),
        }
    }

    fn stop(&mut self) {
        self.queue.clear();
        self.worker.stop();
    }

    fn pick_up(&mut self, pattern: &str, is_mine: bool) {
        let me = my_id();
        let furni: Vec<Furni> = named(pattern).into_iter().filter(|furni| (Some(furni.owner_id) == me) == is_mine).collect();
        self.start(Job::PickUp, &furni);
    }

    pub fn draw(&mut self, ui: &mut Ui, view: &mut View) {
        ui.input("Look for", &mut self.typed).placeholder("Name or code. Wildcards: * and ?");
        let typed = self.typed.clone();
        let furni = named(&typed);
        let me = my_id();
        ui.text(Hotel.translate(format!("{} furni", furni.len()))).small();
        let kinds = kinds(furni.clone());
        ui.list(200, |ui| {
            for (name, all) in &kinds {
                ui.id(name, |ui| {
                    ui.row(|ui| {
                        ui.text(format!("{name} ×{}", all.len()));
                        let is_hidden = all.iter().all(|furni| view.is_hidden(furni));
                        if is_hidden {
                            if ui.link("Show").clicked() {
                                view.show(all);
                            }
                        } else if ui.link("Hide").clicked() {
                            view.hide(all);
                        }
                        if ui.link("Use").clicked() {
                            self.start(Job::Use, all);
                        }
                        let mine: Vec<Furni> = all.iter().filter(|furni| Some(furni.owner_id) == me).cloned().collect();
                        if !mine.is_empty()
                            && ui.button("Pick up").confirm(Hotel.translate(format!("Pick up {} {name}?", mine.len()))).clicked()
                        {
                            self.start(Job::PickUp, &mine);
                        }
                    });
                });
            }
        });
        ui.row(|ui| {
            if ui.button("Hide these").clicked() {
                view.hide(&furni);
            }
            if ui.button("Show these").clicked() {
                view.show(&furni);
            }
        });
        ui.number("Milliseconds between each", &mut self.interval_ms, 100..=2_000);
        if !self.queue.is_empty() {
            ui.row(|ui| {
                ui.text(Hotel.translate(format!("{} left", self.queue.len())));
                if ui.button("Stop").clicked() {
                    self.stop();
                }
            });
        }
    }
}

#[events]
impl Events for RoomFurni {
    fn room_left(&mut self, _: &RoomLeft) {
        self.stop();
    }
}

#[actions]
impl RoomFurni {
    /// Picks up, one by one, your furni whose name matches. * and ? are wildcards.
    #[command("pickup")]
    fn pick_up_mine(&mut self, name: String) {
        self.pick_up(&name, true);
    }

    /// Picks up, one by one, the furni of others whose name matches, in your own room.
    #[command("eject")]
    fn eject(&mut self, name: String) {
        if !Room.info().is_some_and(|room| room.is_mine()) {
            return tell(Hotel.translate("Only in your own room"));
        }
        self.pick_up(&name, false);
    }

    /// Stops picking up or using furni one by one.
    #[command("cancel")]
    fn cancel(&mut self) {
        self.stop();
        tell(Hotel.translate("Stopped"));
    }
}
