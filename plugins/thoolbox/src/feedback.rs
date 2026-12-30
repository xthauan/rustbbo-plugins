use plugins::prelude::*;

pub fn tell(text: impl ToString) {
    Bubble::NoticeInfo.notice(text);
}

pub fn switch(what: &str, value: &mut bool) {
    *value = !*value;
    let now = if *value { Hotel.translate("on") } else { Hotel.translate("off") };
    tell(format!("{}: {now}", Hotel.translate(what)));
}

pub fn clock() -> String {
    let now = Clock.now();
    format!("{:02}:{:02}", now.hour, now.minute)
}
