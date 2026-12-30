# THoolbox

A box of tools for the hotel, each in its own tab on the left of its window. Open it with `:thoolbox` or its icon in the bottom
bar. Most tools follow [xabbo](https://github.com/xabbo/xabbo), the G-Earth extension of the xabbo project (MIT License).
THoolbox is written anew for Rustbbo and uses none of its code.

## Tabs

- **General**
  - Do not walk when you click the floor, and turn to that tile instead.
  - Do not turn when you click somebody.
  - Refuse every trade, and let your friends in when they ring.
  - Moderate with a click: mute, kick or ban whoever you click, leaving your friends and the staff alone.
  - Do not use furni with a double click, and Ctrl+click a furni to see its name, code, number, tile and owner.
  - When you are given a hand item: keep it, drop it, or give it back to who gave it.
- **Hide**: everybody else, pets, bots, the effects of people, every furni, the walls and what hangs on them, and the floor. Click
  through people, hide a furni with Ctrl+click, or hide and show furni by name. Show everything again undoes it all.
- **Arrivals**: a bubble over your avatar with the name of who enters, a skull at first. Choose the bubble and the message, in
  which `{name}` is the name.
- **Chat**: hide that you are writing, always shout, and mute everybody, bots, pets or wired (the lines stay in the history).
  Say who gave respect to whom, with their total, and hide the notifications of respects. The log keeps the last 500 lines since
  the client opened, with who enters and leaves, and can be searched and copied.
- **Room**
  - Info: name, owner, number, score and your rights. In your own room, open it, close it with a doorbell, make it invisible,
    and choose who may trade in it.
  - Users: everybody, the bots and the pets. Click a name to open the profile, copy the name or the look, ask to trade, mute,
    kick or ban.
  - Visitors: who entered since you came in, when, and how many times.
  - Furni: the furni of the room by kind, to hide, show, use or pick up one by one, at the pace you choose.
  - Bans: in your own room, who is banned, to unban them.
- **Friends**: search them, see who is online, follow, chat or remove.
- **Inventory**: your furni by kind, to place one or offer it in an open trade. Open the inventory once so that it can be read.
- **Wardrobe**: keep up to 100 looks with a name and wear them again.
- **Game data**: look up the furni of the hotel by name or code (size, whether you can sit, lie or walk on it), and its texts and
  variables by their key.
- **Commands** and **About**: the commands below, and the credits.

## Commands

None of them is used by HPlus or by the client.

| Command | What it does |
|---|---|
| `:thoolbox` | opens the window |
| `:ct` | clicks through people, or stops |
| `:hf name`, `:hidefurni name` | hides the furni whose name matches (`*` and `?` are wildcards, `^` and `$` anchor it) |
| `:sf name`, `:showfurni name` | shows them again |
| `:pickup name` | picks up your furni that match, one by one |
| `:eject name` | in your own room, picks up the furni of others that match |
| `:cancel` | stops picking up or using furni |
| `:ban name hour`, `day` or `perm` | bans somebody, for an hour when nothing is said |
| `:lock`, `:lock password` | closes your room with a doorbell, or with that password |
| `:open` | opens your room to everybody |
| `:access open`, `bell`, `hide` or `password text` | changes who may enter your room |
| `:trading on`, `rights` or `off` | changes who may trade in your room |
| `:turn n` | turns your avatar: n, ne, e, se, s, sw, w or nw |
| `:motto text` | changes your motto |
| `:goto number` | goes to that room |
| `:exit` | leaves the room |

## What only you see

Hiding, muting, the bubbles of Arrivals and the logs change only your screen. What it does in your name (moderating, picking up
and using furni, letting friends in, dropping or giving back hand items, changing your room, trading, shouting) is done as if you did it, and each tool can be turned
off. What it repeats by itself has the permission `automation`, and `:cancel` stops a row of furni.

## Code

Each tool is a `#[part]` in its own file under `src/`, with its settings, events, commands and a `draw` for its tab; `lib.rs` only
puts the tabs together. A new tool is a new file, a field in `Thoolbox` and a `ui.tab`. The test
`no_command_is_one_of_hplus_or_of_the_client` fails if a command is already taken.
