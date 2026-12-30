use plugins::testing::Client;

use super::*;

const HPLUS: &[&str] = &[
    "hplus",
    "looks",
    "bcfloor",
    "furni",
    "chooser",
    "safetybook",
    "habboway",
    "calendar",
    "sit",
    "stand",
    "wincolor",
    "headercolor",
    "barcolor",
    "seasonal",
    "fx",
    "handitem",
    "friendhl",
    "ctrl",
    "shift",
    "dc",
    "nodc",
    "wcublock",
    "playing",
    "furnimark",
    "fmclear",
    "furnirem",
    "frclear",
    "walkblock",
    "turnblock",
    "tradeblock",
    "afk",
    "afkdebug",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
    "hkclear",
    "hkmode",
    "mpu",
    "mpuoffset",
    "nompu",
    "mpupos",
    "mpudebug",
    "showinfo",
    "copyid",
    "rr",
    "say",
    "shout",
    "whisper",
    "dance",
    "respect",
    "pass",
    "clickuser",
    "clickfurni",
    "usefurni",
    "movetofurni",
    "profile",
    "tplants",
    "questsids",
    "acceptquest",
    "navfilter",
    "roomlight",
    "bgcolor",
    "size",
    "zoomf",
    "rescam",
    "rotate",
    "changes",
    "adblock",
    "infostand",
    "spawn",
    "cspawn",
    "chatmute",
    "fmutepets",
    "fmutebots",
    "chatcolor",
    "typing",
    "chatalarm",
    "clearchat",
    "clearhist",
    "pingsay",
    "flood",
    "flooddelay",
    "totem",
    "clone",
    "saveclone",
    "savelook",
    "uselook",
    "removelook",
    "clearlooks",
    "figure",
];
const CLIENT: &[&str] = &[
    "67",
    "bcfloor",
    "cam",
    "camera",
    "chooser",
    "csmm",
    "d",
    "debug",
    "donate",
    "drop",
    "dropitem",
    "ejectall",
    "ejectpets",
    "flip",
    "floor",
    "fps",
    "fs",
    "fullscreen",
    "furni",
    "habnam",
    "hidemouse",
    "iddqd",
    "idle",
    "ignore",
    "inspect",
    "inspection",
    "jump",
    "kick",
    "kiss",
    "lang",
    "link",
    "mail",
    "moonwalk",
    "mpgame",
    "mute",
    "mutepets",
    "news",
    "pickall",
    "pickallbc",
    "ping",
    "playtest",
    "plugins",
    "reload",
    "resetscores",
    "rollback",
    "roomid",
    "screenshot",
    "shake",
    "showstats",
    "shutup",
    "sign",
    "ss",
    "uc",
    "unignore",
    "var",
    "variables",
    "visit",
    "wf",
    "wired",
    "wiredreset",
    "yyxxabxa",
    "zoom",
    "dev",
    "try",
];

fn names_of_commands(client: &Client<Thoolbox>) -> Vec<String> {
    let first_word = |line: &String| line.trim_start_matches(':').split_whitespace().next().unwrap_or_default().to_owned();
    client.commands().iter().map(first_word).collect()
}

fn ctrl_click(client: &mut Client<Thoolbox>, furni: &Furni) -> Click {
    let held = Held { ctrl: true, alt: false, shift: false };
    client.happens(Click::new(Target::Furni(furni.clone()), furni.tile, held))
}

#[test]
fn no_command_is_one_of_hplus_or_of_the_client() {
    let client = Client::with(Thoolbox::default());
    let names = names_of_commands(&client);
    assert!(names.len() > 10, "{names:?}");
    for name in &names {
        assert!(!HPLUS.contains(&name.as_str()) && !CLIENT.contains(&name.as_str()), ":{name} is already taken");
    }
}

#[test]
fn every_tool_has_its_tab() {
    let mut client = Client::with(Thoolbox::default());
    client.when(|| Trade.state(), None);
    let ct = CommandInfo { name: "ct".into(), description: "Clicks through people.".into(), plugin: Some(about::ID.into()) };
    let other = CommandInfo { name: "hplus".into(), description: String::new(), plugin: Some("hplus".into()) };
    client.when(|| Chat.commands(), vec![ct, other]);
    for tab in [GENERAL, HIDE, ARRIVALS, CHAT, ROOM, FRIENDS, INVENTORY, WARDROBE, COMMANDS, ABOUT] {
        client.open(Thoolbox::PANEL).tab(tab);
    }
    assert!(client.open(Thoolbox::PANEL).tab(ABOUT).shows("xabbo on GitHub"));
    let mut window = client.open(Thoolbox::PANEL);
    window.tab(COMMANDS);
    assert!(window.shows(":ct") && !window.shows(":hplus"));
}

#[test]
fn who_enters_is_shown_over_my_avatar_with_a_skull() {
    let mut client = Client::with(Thoolbox::default());
    client.enters("Pip");
    assert!(client.did(|| Bubble::NoticeSkull.notice("Pip")), "{:?}", client.done());
}

#[test]
fn the_bubble_and_the_message_of_arrivals_can_be_chosen() {
    let mut client = Client::with(Thoolbox::default());
    client.open(Thoolbox::PANEL).tab(ARRIVALS).pick("Bubble", "Notice skull two").write("Message", "☠ {name} is here");
    client.enters("Pip");
    assert!(client.did(|| Bubble::NoticeSkullTwo.notice("☠ Pip is here")), "{:?}", client.done());
}

#[test]
fn nothing_is_shown_for_me_or_when_arrivals_are_off() {
    let mut client = Client::with(Thoolbox::default());
    let name = client.me().name;
    client.enters(User { name, is_me: true, ..User::default() });
    client.open(Thoolbox::PANEL).tab(ARRIVALS).toggle("Show who enters");
    client.enters("Pip");
    assert!(!client.done().iter().any(|done| done.contains("NoticeSkull")), "{:?}", client.done());
}

#[test]
fn everybody_else_can_be_hidden_and_the_furni_too() {
    let mut client = Client::with(Thoolbox::default());
    client.open(Thoolbox::PANEL).tab(HIDE).toggle("Everybody else").toggle("Every furni").toggle("The walls and what hangs on them");
    assert!(client.did(|| Things::Users.paint(&Paint::new().hide())), "{:?}", client.done());
    assert!(client.did(|| Things::Furni.hide()) && client.did(|| Scenery.hide_walls()));
    client.open(Thoolbox::PANEL).tab(HIDE).click("Show everything again");
    let throne = client.room_has("throne");
    assert!(!client.plugin().view.is_hidden(&throne));
}

#[test]
fn a_ctrl_click_hides_a_furni_and_a_command_hides_them_by_name() {
    let mut client = Client::with(Thoolbox::default());
    let throne = client.room_has("throne");
    let sofa = client.room_has("sofa");
    client.open(Thoolbox::PANEL).tab(HIDE).toggle("Ctrl+click a furni to hide it");
    assert!(ctrl_click(&mut client, &throne).is_cancelled());
    assert!(client.did(|| Things::OneFurni(throne.id).hide()));
    client.command(":hf so*");
    assert!(client.did(|| Things::Class(sofa.class.code.clone()).hide()), "{:?}", client.done());
}

#[test]
fn the_floor_can_be_clicked_without_walking() {
    let mut client = Client::with(Thoolbox::default());
    client.open(Thoolbox::PANEL).tab(GENERAL).toggle("Do not walk when I click the floor").toggle("Turn to that tile instead");
    assert!(client.walk((3, 4)).is_cancelled());
    assert!(client.did(|| Me.look_at(Tile { x: 3, y: 4 })));
}

#[test]
fn trades_are_refused_and_friends_let_in() {
    let mut client = Client::with(Thoolbox::default());
    client.has_friend("Pip");
    client.open(Thoolbox::PANEL).tab(GENERAL).toggle("Refuse every trade").toggle("Let my friends in when they ring");
    assert!(client.happens(TradeAsked::new("Bob".to_owned())).is_cancelled());
    client.rings("Pip");
    assert!(client.did(|| Room.let_in("Pip")), "{:?}", client.done());
}

#[test]
fn a_click_moderates_but_never_a_friend() {
    let mut client = Client::with(Thoolbox::default());
    let bob = client.is_here("Bob");
    client.has_friend("Pip");
    let pip = client.is_here(User { name: "Pip".to_owned(), is_friend: true, ..User::default() });
    client.open(Thoolbox::PANEL).tab(GENERAL).toggle("Moderate when I click somebody").pick("What it does", "Kick");
    client.click("Bob");
    client.click("Pip");
    assert!(client.did(|| Users.kick(bob.id)) && !client.did(|| Users.kick(pip.id)), "{:?}", client.done());
}

#[test]
fn the_chat_can_shout_mute_bots_and_be_read_again() {
    let mut client = Client::with(Thoolbox::default());
    client.open(Thoolbox::PANEL).tab(CHAT).toggle("Always shout").toggle("Bots");
    assert_eq!(client.say("hello").voice, Voice::Shout);
    let mut beep = Line::said("Robot", "beep");
    beep.speaker = Speaker::Bot;
    assert!(client.happens(beep).only_history);
    client.says("Pip", "the party is at 8");
    let mut window = client.open(Thoolbox::PANEL);
    window.tab(CHAT).write("Look for", "party");
    assert!(window.shows("Pip: the party is at 8") && !window.shows("beep"));
}

#[test]
fn furni_of_a_kind_are_used_one_by_one() {
    let mut client = Client::with(Thoolbox::default());
    let first = client.room_has("lamp");
    let second = client.room_has("lamp");
    client.open(Thoolbox::PANEL).tab(ROOM).tab(room::FURNI).click("Use");
    client.wait(Duration::from_secs(1));
    assert!(client.did(|| Furniture.use_it(first.id)) && client.did(|| Furniture.use_it(second.id)), "{:?}", client.done());
}

#[test]
fn looks_are_kept_and_worn_again() {
    let mut client = Client::with(Thoolbox::default());
    let look = client.me().look;
    client.open(Thoolbox::PANEL).tab(WARDROBE).write("Name", "Party").click("Keep my look");
    client.open(Thoolbox::PANEL).tab(WARDROBE).click("Wear");
    assert!(client.did(|| Me.wear(&look)), "{:?}", client.done());
}
