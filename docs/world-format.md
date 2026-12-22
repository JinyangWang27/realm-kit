# World package format

This guide describes the current package format, `"format_version": 20`.
Combat stays optional. The level table and combat prose live in an
optional `combat` block in `world.json`; a world without that block has no
fighting, no XP and no levels, and its saves carry no combat state. Authors
should not insert dummy combat content into non-combat worlds. The roadmap treats
combat and other genre mechanics as source-grounded capabilities.

### Versions

`format_version` in `world.json` and `save_format_version` in a save share
one number (`FORMAT_VERSION` and `SAVE_FORMAT_VERSION`). A package or save of
another version is rejected with a message naming it; there is no migration.
To bring an older package up to date, edit it against this guide until
`realmkit validate` accepts it; old saves cannot be carried over. Format 19
saves made before the player's vitals moved out of the stance into
`combat.vitals` are refused by name.
While the format is in active development the number stays put: new optional
fields, new condition, effect and event kinds, and other growth that leaves
older content valid land without a bump. Two other checks already reject what
no longer fits: unknown or missing fields fail to parse, and a save names the
[rules revision](#translations) of its package, so any rule edit refuses it.
The number rises only when an older package or save would still load and then
behave differently without either check noticing, or when a release that
others depend on fixes the format.

The format represents one fixed player-controlled character and one playable
route. For persistence/API identity, RealmKit exposes this implicit route under the
stable logical route ID `default`; the format does not serialize a route collection
or route field. Future formats may package a canonical route, an
original-character route, or both over the same shared world and canonical
timeline. When both are
present, New Game selects between them directly; one route does not unlock the
other. Each route has its own player binding, start state, main questline, outcomes and
mutable save while reusing shared locations, NPCs, factions and other world
definitions where appropriate. Shared `Character` definitions already exist;
a future multi-route format only needs the small `PlayerSpec` route binding that
identifies which shared character the human controls. Do not duplicate a
canonical person as separate player and NPC entities merely because control
differs by route.

In an original-character route, the canonical protagonist remains in the package
as a canonical world character/NPC rather than being replaced by the player.

The format also requires item and quest tables because they serve the current demo.
Inventory is not a long-term universal requirement, but quest progression is:
quests marked `main` form the route's main questline and the rest are side
quests. A non-combat player route still has a main questline whose objectives may use
dialogue, exploration, investigation or other capabilities instead of combat. Investigation evidence is independent state and may optionally
reference a physical entity/item without being stored "inside" inventory or
inferred from possession.

A package is a directory containing these required UTF-8 JSON files:

| File | Content |
| --- | --- |
| `world.json` | Format version, world ID/name/language and translations, starting location, player character ID, declared flags, optional `combat`, `time` and `economy` blocks, optional `roads`, `events`, `start_questions`, `evidence`, `phases`, `outcomes`, `factions`, `diplomacy` and `standing` |
| `locations.json` | Array of locations with descriptions, directional exits, placed character IDs, optional map positions and when the player knows of them |
| `characters.json` | Array of characters (people or features) with descriptions, availability conditions, and optional dialogue, combat profile and faction |
| `items.json` | Array of items with names and descriptions |
| `quests.json` | Array of quests with giver, defeat or flag objective, prose, rewards and completion flags |
| `dialogues.json` | Array of dialogue trees with nodes, choices, conditions and effects |

Empty content tables are `[]`; files must still exist. A package with
[translations](#translations) also holds `text/<tag>.json` for each. A host
without a filesystem, such as a browser, hands the same six files, and any
overlays, to `WorldSpec::from_files` from memory; `PACKAGE_FILES` lists the six. Extra files such as
author notes or future provenance sidecars are ignored by the runtime loader.
Unknown fields inside the defined JSON structures are rejected to catch typos.

IDs use ASCII letters, digits, `_` and `-`, with uniqueness within each entity
table and within each dialogue's node list. IDs are machine handles; displayed
names and prose are unrestricted Unicode and retain the source language.
`language` is the author-declared language tag, for example `en` or `zh-Hans`.
The validator requires a nonempty value; it is not a BCP 47 registry validator.

The package language is also the presentation language for play. A client loading
a source-backed world must display its own fixed labels, help, prompts, status
messages and player-visible errors in that language rather than falling back to
English. Stable schema keys, IDs, enum values and typed-command aliases are
machine-facing and may remain language-neutral ASCII. The format does not yet carry
client locale strings; the M0 CLI therefore only fully satisfies this requirement
for English worlds.

### Translations

A package's prose may come in more languages than its own. `translations` in
`world.json` lists their tags, and each has an overlay at `text/<tag>.json`:

```json
"language": "en",
"translations": ["zh-Hans"]
```

```json
{
  "world.name": "寂静档案馆",
  "locations.reading_room.name": "阅览室",
  "dialogues.pell.nodes.greeting.choices.0.text": "出什么事了吗？",
  "dialogues.pell.nodes.questions.choices.founders.text": "档案馆是谁建的？",
  "world.evidence.stitched_map.facts.0": "地图在吸墨板下面，不在地图库里。"
}
```

- Every prose field has a stable key: its JSON path in the package, joined by
  `.`, where an element of a list is named by its `id` when it has one and by
  its position otherwise. Prose fields are `name`, `description`, `text`,
  `blocked_text`, `special_name`, `introduction`, `progress`, `completion`,
  `source`, `facts`, `attack`, `hurt`, `victory`, `death`, `format` and
  `clock`, wherever they appear; every other string is an ID or a rule.
  `realmkit text <world-directory>` prints the package's own text by key,
  which is where an overlay starts.
- An overlay is complete (`missing_translation` for each key it lacks, or
  for a listed tag with no file) and exact (`unused_translation` for a key the
  package does not have, or for an overlay `translations` does not list).
  Two texts may not share a key (`ambiguous_text_key`), as an element whose
  `id` is a number could with another element's position. A tag is ASCII letters, digits and `-`, differs from
  `language`, and is listed once (`invalid_translation`).
- Each language is validated with its text in place, so a malformed template
  or an empty name in one language is reported with the usual code and a
  message starting `in <tag>:`.
- A client picks the language when it loads the package
  (`WorldSpec::in_language`; `realmkit play --language zh-Hans`). Saves bind to
  a revision of the rules alone, which leaves out every prose field and the
  language, so a save made in one language loads in another, and a prose fix
  or an added language keeps saves loadable. How many facts, readings, prose
  variants and choices there are, and whether a choice has blocked text, are
  rules.

## Locations and conditions

Exits are directed. To return along a path, author a separate reverse exit.
Directions are `north`, `south`, `east`, `west`, `up`, `down`.

The presentation model distinguishes **spatial placement** from **traversal
connectivity**. The explicit exit and road graph is authoritative movement
state. A location may give a `map` position for drawing an overland map:

```json
"map": { "x": 1180, "y": 840, "kind": "castle" }
```

- `x` grows east and `y` south, as on a screen, each from 0 to `MAP_BOUND`
  (10 000; `map_bounds`). Only relative positions matter: a client scales
  them to fit.
- `kind` is `town`, `castle`, `village` or `waypoint`. It chooses the glyph
  and how soon a label appears as the map zooms in; in that order, earlier
  kinds win when labels compete for room.
- Either every location has a position or none does (`map_partial`), and no
  two share one (`map_duplicate`).
- Positions never create, block or time a road or exit: adjacent places need
  not be connected, and a road or exit may join places far apart. A road is
  drawn as a line between its ends, and an exit as a line with an arrow
  towards its destination.

With positions, the engine offers a `Map` panel and answers a map query with
the places the player knows of, the roads with their travel minutes (the
shortest and longest, for one whose time varies) and the exits between those places, and the player's place. A place is known while
its optional `known_when` condition holds, and always while the player
stands there:

```json
"known_when": { "kind": "evidence", "evidence": "wheel_ruts" }
```

An unknown place is off the map, and no road or compass exit to it is shown,
offered or taken (`NoRoad`, `NoExit`), so a hidden branch is no spoiler.
Knowledge is derived from conditions, usually evidence or flags, and is not
saved, so a condition that can stop holding, such as a quest being `active`
or an item carried, makes the player forget the place and lose the road back;
validation warns (`forgettable_place`). Flags, evidence, phases, technique and
proficiency ranks and completed quests are never lost. `known_when` needs map positions (`map_disabled`). Characters who
move are not shown, since the map would reveal where they are now. Long roads can be split at waypoints (bridges, fords,
camps) whose legs' minutes add up to the whole.

Future formats may also group locations into Areas (for example a city, one
building floor or a wilderness region) with area-local positions; for an
initial grid layout, one coordinate should identify at most one location.

Clients decide how much of an area to show. A compact 5×5 city or building may be
shown in full; a larger area may use a scrolling viewport/minimap; a graph-only
area needs no grid at all. Viewport size is not package semantics. Opening a map
must not be required for ordinary movement through explicit exits.

An enterable building may be represented as a location on a city area whose exit
leads into another Area for the interior. Vertical `up`/`down` traversal remains
explicit and does not require a universal z-axis.

```json
{
  "id": "courtyard",
  "name": "Courtyard",
  "description": "Rain darkens the stone.",
  "exits": {
    "north": {
      "destination": "hall",
      "requires": { "kind": "flag", "flag": "hall_open" },
      "blocked_text": "The hall is locked."
    }
  }
}
```

A `requires` condition can appear on exits, characters and dialogue choices;
left out, it always holds. A condition is one typed leaf predicate, or a
composition of others:

```json
{ "kind": "flag", "flag": "hall_open" }
{ "kind": "quest", "quest": "quiet_the_track", "status": "ready" }
{ "kind": "technique", "technique": "azure_breath", "rank": 2 }
{ "kind": "item", "item": "pen", "quantity": 1 }
{ "kind": "all", "of": [ ... ] }
{ "kind": "any", "of": [ ... ] }
{ "kind": "at_least", "count": 2, "of": [ ... ] }
{ "kind": "not", "condition": { ... } }
```

- `flag` holds once the declared flag is set.
- `quest` holds while the quest has that status: `available`, `active`,
  `ready` or `completed`.
- `technique` holds once the player has learned the technique at least to
  that rank (see [Techniques](#techniques)), so a realm can gate an exit, a
  dialogue choice or a character.
- `item` holds while the player carries at least `quantity` (1 or more) of a
  counted item; equipment pieces are individuals and cannot be counted.
- `time_of_day` holds during part of each day; see
  [World time](#world-time-roads-and-events).
- `currency` (`{ "kind": "currency", "amount": 150 }`) holds while the player
  has at least that much; see [Economy](#economy).
- `workshop` (`{ "kind": "workshop", "workshop": "weavery", "location":
  "vellmarket" }`) holds while the player owns a workshop of that kind, in
  that town if `location` is given, which must be a town market
  (`invalid_town`); see [Workshops](#workshops).
- `proficiency` (`{ "kind": "proficiency", "proficiency": "trading", "rank":
  2 }`) holds once the player's rank is at least `rank` (1 to the
  proficiency's `max`); see
  [Proficiencies](#proficiencies).
- `evidence` (`{ "kind": "evidence", "evidence": "wheel_ruts" }`) holds once
  the player has discovered that evidence; see [Evidence](#evidence).
- `phase` (`{ "kind": "phase", "phase": "leads" }`) holds once the story
  has reached that phase or a later one; see
  [Story phases](#story-phases-main-quests-and-outcomes).
- `standing` (`{ "kind": "standing", "track": "favour", "faction": "keep",
  "at_least": 20 }`) holds while the player's value on that track, with that
  faction on a faction track, is at least `at_least`; `at_war` (`{ "kind":
  "at_war", "factions": ["keep", "fen"] }`) holds while the two are at war, in
  either order. See [Factions](#factions-diplomacy-and-standing).
- `companion` (`{ "kind": "companion", "character": "wren" }`) holds while
  that named companion travels in the player's party; see
  [Named companions](#named-companions).
- `all` holds when every condition in `of` does, `any` when at least one
  does, and `not` when its `condition` does not. `of` must not be empty.
- `at_least` holds when at least `count` of the conditions in `of` do, so
  "any two of these four" needs no list of pairs. `count` must be at least 1
  (`at_least_zero`) and at most the number of conditions (`at_least_exceeds`).
  `count` 1 reads like `any`, and `count` equal to the length like `all`.

All flags start unset. Dialogue `set_flag` effects and quest completion flags
set them; flags are monotonic in this version. Evaluating a condition is pure:
showing a menu or a choice never changes state. Predicates stay typed: there
are no property paths, formula strings or generic numeric comparisons.

## World time, roads and events

A world may keep a clock. The optional `time` block in `world.json` counts
minutes from an authored epoch; the clock moves only when the player travels a
road, waits or rests, never on its own and never for other commands. A world
without it has no time at all, and its saves carry none.

```json
"time": {
  "start": 480,
  "clock": "Day {day}, {hour}:{minute}",
  "wait": 60,
  "rest": 480
}
```

- `start` is the minute a new game begins at (here 08:00 on day 1), at most
  1,000,000,000.
- `clock` is how clients show the time: `{day}` counts from 1, `{hour}` and
  `{minute}` have two digits. A day has 1,440 minutes.
- `wait`, if present, lets the player wait; the menu offers this many minutes
  at a time and `wait <minutes>` (or `wait 2h`, `wait 1d`) any length from 1
  to 43,200 minutes. Without it there is no waiting.
- `rest`, if present, is how long resting at a safe place takes; it needs the
  combat block.
- `hosted: true` hands every duration to the host: the world authors no
  `wait`, no `rest` and no road `minutes` or `durations` (`hosted_duration`),
  travel and rest take no time of their own, and time passes only by the
  host's `PassTime` and `Timed` commands. See
  [hosted worlds](#hosted-worlds-the-host-decides-every-duration).

A world may also date its time with the proleptic Gregorian calendar:

```json
"time": {
  "start": 480,
  "clock": "{year}-{month}-{day_of_month} {hour}:{minute}",
  "calendar": { "epoch": { "year": 742, "month": 1, "day": 1 } }
}
```

- `calendar.epoch` is the date at minute 0, midnight. `start` stays minutes
  after it, so this game begins at 742-01-01 08:00.
- The epoch must be a real date (no 742-02-29 or 742-04-31), and minute
  1,000,000,000 after it must still fall in the years -9999 to 9999
  (`invalid_calendar`). Year 0 and earlier years are allowed.
- With a calendar, `clock` may also use `{year}`, `{month}` and
  `{day_of_month}`, the last two with two digits. Without one these are
  rejected (`calendar_disabled`). `{day}` keeps counting elapsed days from 1
  either way.
- WorldTime remains elapsed minutes. Calendar position is derived from the
  epoch and the minute, never saved, so there is one time source of truth.
  Calendar support is optional; a world without it behaves as before. The
  epoch is a rule, so moving it changes the revision and older saves no
  longer load.

`roads` join locations, in either direction:

```json
"roads": [
  { "id": "greyford-ashmere", "between": ["greyford", "ashmere"], "minutes": 120 },
  {
    "id": "fen-causeway",
    "between": ["ashmere", "vellmarket"],
    "minutes": 180,
    "requires": { "kind": "flag", "flag": "thaw" },
    "blocked_text": "Meltwater still covers the fen causeway."
  }
]
```

A road joins two different locations, and at most one road joins any pair.
`travel <location-id>` (or `go <location-id>`) takes the road from the
player's location: the player arrives, then its `minutes` (up to 43,200) pass.
A road without minutes takes no time and needs no clock. A road may have a
`requires` condition, and then needs a `blocked_text` shown when it does not
hold. Roads and compass exits can be mixed, even at one location; exits stay
directed and take no time. Clients list roads in authored order.

A road whose time varies authors `durations` in place of `minutes`:

```json
{
  "id": "old-fen-road",
  "between": ["ashmere", "hollin_keep"],
  "durations": [
    { "minutes": 90, "weight": 1 },
    { "minutes": 120, "weight": 6 },
    { "minutes": 240, "weight": 1 }
  ]
}
```

Each journey takes one of its travel times, drawn when the player sets out,
each as likely as its `weight` against the others: here 2 h six times in
eight. A road has `durations` or `minutes`, never both; its `durations` are
two or more different travel times, each with a weight of at least 1
(`invalid_travel_times`), each taking 1 to 43,200 minutes
(`invalid_duration`), and it needs the time block like any road that takes
time. The draw comes from the world's `travel` random stream, which a world
keeps only while some road varies, so movers, prices and battles never
shift it, and nothing but a successful `travel` along such a road draws:
listing roads, the map and a refused journey draw nothing. The time it took
reaches the client as the usual `TimePassed`, and the scheduled occurrences
it crosses happen on the way as on any road. Before setting out, a client
knows only the shortest and longest time (`MapRoad::minutes` and
`MapRoad::longest`); the CLI shows `1 h 30 min–4 h` and, on arrival, how
long the journey took. A later travel speed would scale the drawn time as it
scales a fixed one.

`events` happen on a schedule:

```json
"events": [
  { "id": "thaw", "schedule": { "at": 2280 }, "effects": [{ "kind": "set_flag", "flag": "thaw" }] },
  { "id": "bell", "schedule": { "at": 1800, "every": 1440 }, "requires": { ... }, "effects": [ ... ] }
]
```

A `schedule` first falls at minute `at`, which must be after `start`, and then,
if it has one, every `every` minutes (at least 1). An occurrence applies the
event's `effects` in order when its optional `requires` holds, and does nothing
otherwise. An occurrence whose effects cannot all apply, such as a grant past
a bound, is skipped whole, so it never holds time back. Events may `set_flag`, `grant_items`, `grant_currency`,
`grant_technique` (a recurring event without XP), `change_standing`,
`declare_war` and `make_peace`; they cannot accept or
complete quests, take items or take payment, which belong to conversations.

A character may move among locations on a schedule:

```json
{
  "id": "wenna",
  "name": "Old Wenna",
  "dialogue": "wenna",
  "moves": { "among": ["greyford", "ashmere", "vellmarket"], "schedule": { "at": 1800, "every": 1440 } }
}
```

At each occurrence it goes to one of `among` (two or more locations), drawn
from the world's seeded random stream; it may stay where it is. It starts
where it is placed, which must be exactly one location of `among`, and is
present only where it is now. A mover has no combat profile. The client is
told when it arrives at or leaves the player's location, while it is present
under its conditions; nobody is seen coming or going while the player is on
the road, and the destination shows who is there on arrival.

When time passes, every occurrence it crosses happens in chronological order,
with the clock at that occurrence's minute. Occurrences at the same minute go
in schedule order: midnight in a world with a bank or monthly wages (the
day's bank close and any month-end settlement, see [Banking](#banking)),
events in authored order, movers in character order, the economy's
schedules, the troops' upkeep, then recruiting pools refilling.
Because every first occurrence is after `start`, nothing is due when play
begins, and an occurrence can never schedule another at its own minute. Saves
keep the minute and each mover's location; the next occurrence of every
schedule follows from the minute, so nothing else is saved.

A `time_of_day` condition holds while the minute of the day is in
`from..to`, wrapping past midnight when `from` is larger:

```json
{ "kind": "time_of_day", "from": 480, "to": 1200 }
```

It needs the time block, as do events, movers and roads with minutes
(`time_disabled` otherwise).

### Host-driven time

WorldTime remains the **only** in-world time source. Travel, wait and rest advance it as before. A continuous host (a graphical client whose player stands in the world while time goes by) commits elapsed in-world time with `Command::PassTime(minutes)`:

- **Integer minutes only.** The engine never reads a wall clock, frame count or real duration. How much real time is worth a minute, how often the host samples, and when its game counts as paused are the host's policy, decided and documented by the game, not by RealmKit.
- **Bounds.** 1 to `DURATION_BOUND` (43,200) minutes per command, else `InvalidDuration`; past `WORLD_TIME_BOUND`, `NumericLimit`. A world without a clock refuses it with `NoWorldTime`. Like every command it runs on a staged copy, so a refusal changes no state and draws nothing from any random stream.
- **Same rules as waiting.** It runs the shared time advance: every scheduled occurrence crossed, in chronological then schedule order (midnights and month ends, events, movers, the price tick, prosperity, restocking, workshops, upkeep, refills), with MP recovery and Rage decay for the player and companions at their fixed minute boundaries. It emits `TimePassed` and whatever the occurrences report.
- **What it does not do.** It needs no authored `time.wait`, is never listed by `Engine::actions()` and is not a CLI command. It does not move the player and does not end a conversation itself: an open dialogue ends only if the time removes its speaker or its last choice.
- **Fights.** Refused with `InEncounter` during a turn-based encounter, a real-time fight and a mass battle, like Wait and Travel: a fight's clock never overlaps world time.
- **Minute by minute.** What every command settles after it runs (technique breakthroughs, a conversation with no speaker or nothing left to say, evidence discovered or read anew, the first outcome reached) is settled after every minute of the span, and not again at its end, since a condition can hold for only part of it: a speaker away for an hour, an outcome that needs a time of day, a reading a flag unlocks before the next. `PassTime(n)` is therefore exactly `n` commands of `PassTime(1)`.
- **Batching.** Passing N minutes in one command or in any split gives the same `GameState`, the same random streams and the same events apart from the `TimePassed` reports, because occurrences and recovery boundaries are counted from absolute minutes and every minute settles as its own command would. The one difference is `GameState::turn`, which counts accepted commands: a host committing a minute at a time adds one per commit. `turn` only picks which authored narration variant a turn-based encounter shows; no rule outcome depends on it.
- **Replay.** It serializes as `{"pass_time": n}`, saves and restores mid-history, and replays exactly from the same committed commands, whatever the host's frame rate was.

There is no reason or context field: the engine would not interpret one, and a host that keeps a journey already records the command. Worlds whose hosts never send it behave exactly as before.

### Hosted worlds: the host decides every duration

A world may opt in with `"time": { …, "hosted": true }`. RealmKit still keeps the one canonical clock and resolves everything it brings; it no longer decides how long anything takes:

- **No authored durations.** Validation refuses `wait`, `rest`, a road's `minutes` and a road's `durations` in a hosted world (`hosted_duration`). So `Travel` arrives at once, `Rest` restores at once, `Wait` is refused (`NoWaiting`) and never offered, and no travel time is drawn.
- **Time passes only by the host.** `PassTime(n)` for time spent where the player is (exploring, walking a road the host models physically, waiting); `Timed { action, minutes }` for an action that changes location or state *and* takes time.
- **`Timed`** wraps a `Travel` or a `Rest` with the host's `minutes` (1 to `DURATION_BOUND`) and runs as one command on the staged copy, so the action and its time are applied together or not at all. Anything else inside it is refused with `Untimed`; a world that is not hosted refuses it with `NotHosted`; it is refused in every kind of fight with `InEncounter`, and checks its action's own conditions (a road that exists and is open, a safe place to rest) before any time passes. It serializes as `{"timed":{"action":{"travel":"ashmere"},"minutes":120}}`.
- **Order during an abstracted journey.** `Timed { Travel(to), n }` runs exactly as an authored road of `n` minutes does: the road's condition is checked; the player's location becomes `to` and any conversation ends; `Moved` is reported; then the `n` minutes pass *on the road*, with every scheduled occurrence crossed resolved in chronological then schedule order (as listed above) against state in which the player is already at `to`, and MP recovery and Rage decay at their boundaries, but without reporting who comes and goes at `to` minute by minute; `TimePassed` is reported; then `LocationViewed` for `to` shows who is there on arrival. Breakthroughs, lapsed conversations, evidence and outcomes settle once, after the journey, as for any command. `Timed { Rest, n }` restores the player and party, reports `Rested`, mends the retinue, then passes `n` minutes where the player is, and settles once.
- **Equivalence.** A hosted world given the authored times produces exactly the events and state of the same world authoring them: `Timed { Travel(to), n }` is `Travel(to)` on a road of `n` minutes, `Timed { Rest, n }` is `Rest` with a rest of `n` minutes, and `PassTime(n)` is `Wait(n)` apart from `TimePassed`'s `eventful` report (`engine/tests/hosted_time.rs`).
- **Compatibility.** `hosted` is an optional field left out when false: every existing package and save is unchanged, keeps its rules revision and behaves as before. Turning it on is a rule change, so it changes that world's revision.

Still open: background progression while the player is elsewhere, real-time mass battles and journey-progress modelling along a road (a host that wants partial journeys needs a different command, not `PassTime` during a `Travel`).

### Host-reported presence

A host that models locations as regions of continuous ground (its player walks off any road between them) commits each arrival with `Command::Enter(location)`. The host decides from its own geometry when the player has entered a region; RealmKit commits the consequences:

- **An arrival without a road.** The player's location becomes `location`, the place left and the place reached are kept in `visited`, any conversation ends, and `Moved` then `LocationViewed` are reported, as for a road. Schedules, evidence, outcomes and breakthroughs settle once afterwards, as for any command.
- **No time, no conditions.** No time passes: walking is the host's `PassTime`. A road's or an exit's `requires` is not consulted: it restricts that itinerary, not the ground beside it. `known_when` is not either: being there makes a place known while there, as at the start.
- **Refusals.** An unknown location ID (`UnknownLocation`), the location the player already stands in (`AlreadyThere`), and any kind of fight (`InEncounter`). It is never offered as an action.
- **Compatibility.** Nothing in a package or a save changes. A host that never sends it sees no difference.

## Economy

The optional `economy` block in `world.json` gives the player currency and
lets locations be markets. Prices are not authored as prices: each market
keeps a price index per good, in thousandths of the good's base price, and
the index moves with what the market makes and needs.

```json
"economy": {
  "currency": { "format": "{amount} silver", "start": 100 },
  "goods": [
    { "item": "wool", "price": 40, "demand": { "town": 2 } },
    { "item": "cloth", "price": 120, "demand": { "town": 6, "village": 1 }, "input": "wool" }
  ],
  "producers": [
    { "id": "flocks", "name": "Sheep runs", "yields": { "wool": 4 } },
    { "id": "looms", "name": "Looms", "yields": { "cloth": 2 }, "consumes": { "wool": 3 } }
  ],
  "markets": [
    {
      "location": "vellmarket",
      "kind": "town",
      "merchant": "maddoc",
      "producers": { "flocks": 6, "looms": 6 },
      "prices": { "wool": 745, "cloth": 712 }
    }
  ],
  "links": [{ "between": ["greyford", "ashmere"], "percent": 10 }],
  "index_bounds": [100, 10000],
  "spread_percent": 15,
  "trade_step": 26,
  "tick": {
    "schedule": { "at": 1440, "every": 1440 },
    "supply_step": 8,
    "damp_below": 900,
    "revert_percent": 3,
    "input_pull_percent": 10
  }
}
```

- **Currency.** `format` shows an amount through `{amount}`, in the world's
  language; `start` is what a new game begins with. The player holds at most
  10^12.
- **Goods** are counted items, each listed once, traded at every market. A
  good has a base `price` (1 to 1,000,000), the units each kind of market
  (`town` or `village`) consumes on a tick as `demand`, and optionally the
  good it is made from as `input`.
- **Producers** are kinds such as fields, flocks or looms, named in the
  world's language: what one unit `yields` and `consumes` on a tick.
- **Markets** are locations, at most one each. A market's `kind` chooses its
  demand, its `producers` say how many of each it has, and its starting
  `prices` are indices (1,000 when left out) within `index_bounds`. A market
  with a `merchant` trades only while that character is present and
  undefeated, so a merchant's hours or travels close it. The merchant must
  be placed at the market or move among locations that include it. A market may replace the economy's
  `spread_percent`.
- **Links** join two markets whose prices pull together; one market's links
  share at most 100 percent in total.
- **Wares** are items a market sells at a fixed price, listed as
  `"wares": [{ "item": "healing_draught", "price": 8 }]`. They are buy-only,
  never run out and never move the market's prices. Equipment bought this
  way arrives as separate pieces. A ware's price is 1 to 1,000,000
  (`invalid_price`), and it is sold once per market and is not also a good
  (`invalid_ware`). Wares follow the market's merchant: no merchant, no sale.

Markets may author `levies: [{ "id": "handling", "text": "League handling charge",
"requires": { "kind": "controls", "location": "ford", "faction": "league" },
"percent": 10, "goods": ["grain"] }]`. Each levy needs a unique market-local ASCII
`id`, nonblank translatable `text`, any valid `Condition` as `requires`, and positive
integer `percent`. `goods` is optional (all trade goods); when present it must be a
nonempty list of distinct trade-good IDs. Wares are excluded. Invalid percentages,
empty text/filters, or an authored total above 100% use `invalid_levy`; IDs and
references use `invalid_id`, `duplicate_id`, and `missing_reference` as usual.
The total bound includes inactive and disjoint levies, keeping all combinations safe.

Active matching percentages add to `L`. Conditions are evaluated against the
pre-trade state, once per command, including multi-unit trades. Buying one unit is
`max(1, floor(price × index × (100 + spread) × (100 + L) / 10,000,000))`;
selling is `floor(price × index × (100 - L) / (1,000 × (100 + spread)))`.
There is one final rounding per unit, before summing the command's units; 100%
levies pay zero on sales. Levies do not narrow with trading proficiency.
They are derived at quote/command time: no state, ticks, RNG draws or changes to
index evolution. All existing checked totals, stock/purse limits and atomic refusal
still apply. Rule edits bind saves through the revision; editing levy `text` does not.
`Engine::quote()` includes `levies: [{ id, text, percent }]` in authored order,
already included in its current/next prices. Next prices project the next index
with the same facts (the next unit in a batch); a new command re-evaluates conditions.
`actions()` uses these charged prices
for availability. `Bought`/`Sold` events include the same applied charges (empty for
wares). A client can pair a buy/sell action with `quote(good)` to explain the cost.
The CLI prints the charges in both market rows and completed trade lines.

Buying one unit costs `price × index × (100 + spread) / 100,000`, at least 1;
selling one fetches `price × index × 100 / (1,000 × (100 + spread))`, each
rounded down once. Units trade one at a time: each bought unit raises the
market's index by `trade_step` and each sold one lowers it by the same,
within the bounds, so dumping a whole cargo in one town stops paying.
`buy <item> [units]` and `sell <item> [units]` trade up to 1,000 units at
once, all or nothing; `market` shows the prices here.

Trading back and forth never pays, in either order. One step moves the index
both ways, so trades that end holding what the player started with leave the
index where it was. Validation requires every spread (the economy's and each
market's) to satisfy (100 + spread)² × lowest index ≥ 10,000 × (lowest index
+ `trade_step`) (`invalid_spread`). With bounds from 100 and a step of 26,
that is a spread of at least 13%. Separate buy and sell steps would let a
large stack bought or sold at one price come back at a profit, so there is
one step.

With a `tick` (which needs the time block), prices move on its schedule in
four phases, each finished for every market before the next:

1. **Supply.** Production is the market's producers' yields; consumption is
   its kind's demand plus what its producers consume. Producers make do with
   less of a dear good: while its index is above 1,000, what they consume of
   it is scaled by 1,000 ÷ index, rounded down once, so an industry short of
   its input does not drive the price to the bound. A surplus lowers the
   index by a draw below `supply_step` × the surplus, multiplied by index ÷
   `damp_below` while the index is below `damp_below`; a shortage raises it by
   a draw below `supply_step` × the shortage. The result stays within the
   bounds. Draws come from the economy's own `market` random stream, in market
   order, then goods order, only where supply is unbalanced.
2. **Revert.** The gap between the index and 1,000 shrinks by
   `revert_percent`, rounded towards zero.
3. **Inputs.** A good whose input is dearer moves `input_pull_percent` of the
   gap up towards it, measured on the phase-2 prices.
4. **Links.** Both markets of a link move `percent` of their gap towards each
   other, measured on the phase-3 prices and applied together.

Without a tick, only trade moves prices, and the world draws nothing for
them. The engine never warms prices up: the package authors starting indices.
`python3 -m scripts.combat_sim economy <world> --ticks 30 --prices` runs the
tick offline and prints indices to author, and the engine's tests pin numbers
that simulator produces. Saves keep the currency and every index; trade goods
may be carried in any number.

Validation keeps every authored number small enough that no tick or trade
can overflow: at most 10,000 producers of a kind, units per producer and
demand; at most 100,000,000 of a good made or used by one market per tick
(counted at the base price, where producers use the most, with a town's
villages and the highest demand percentage);
index bounds that contain 1,000 within 1 to 100,000.

The parts below are each optional and independent: a world authors only the
blocks it wants, and without one there is no state, menu entry or event for
it. Prosperity, stock and workshops each need the time block and run on
their own schedule, and banking needs a calendar. When several fall due at
the same minute, they go in this order: a bank's midnight, the price tick,
prosperity, restocking, then workshop settlement.

### Villages and their town

A village market may name its market town with `"town": "greyford"`. On
the price tick the village's production and demand count towards the town's
supply as well as its own, each at its own index and prosperity. Only a
village names a town, and the town must be a town market (`invalid_town`).
The two converge only through an authored link.

### Prosperity

```json
"prosperity": {
  "schedule": { "at": 1440, "every": 1440 },
  "base": 50,
  "scarce_above": 1200,
  "scarcity": 10,
  "demand_percent": [80, 120]
}
```

Every market has a prosperity from 0 to 100, starting at its own
`"prosperity"` value or at `base`. On each occurrence it moves one point
towards an ideal: `base`, lowered by `scarcity` for every good the market
needs whose index is at or above `scarce_above`, and never below 0. A market
needs a good that its kind demands or its producers consume. Prosperity
draws nothing.

`demand_percent` scales the market kind's demand on the price tick. It is
the percentage at prosperity 0 and at prosperity 100, linear in between:
`demand × (lo × (100 − p) + hi × p) ÷ 10,000`, rounded down once.
Producers' own consumption is not scaled. Left out, it is `[100, 100]`.

### Stock

```json
"stock": {
  "schedule": { "at": 1440, "every": 1440 },
  "units": 40,
  "currency": 600,
  "prosperity_percent": [50, 150]
}
```

With stock, each market holds units of every good and a purse:

- Buying takes units from the stock and refuses more than it holds. The
  menu marks an empty good `[sold out]`.
- Selling is paid from the purse and refuses a sale it cannot cover.
- A ware's price goes into the purse.
- A purse holds at most the currency bound; what would pass it is let go,
  so a full purse never stops the player buying.

On each occurrence every market is restocked, in market order:

- The purse becomes `currency`.
- Each good's target is a share of `units` by weight. A good's weight is
  what the market (and its villages) makes of it × 1,000 ÷ its index,
  rounded down, so cheap local goods fill the shelves.
- Each good with a target `t` draws its stock below `2t + 1` from its own
  `stock` random stream. A good with no target gets none and draws nothing.

With prosperity, `units` and `currency` are scaled by `prosperity_percent`
like demand; without it, that field is ignored with a warning
(`unused_percent`). A new game starts every market at its targets, drawing
nothing. The scaled units stay within 500,000 and the scaled purse within
the currency bound. Restocking never moves prices, and the price tick's
draws are the same with or without stock.

### Workshops

```json
"workshops": {
  "schedule": { "at": 10080, "every": 10080 },
  "limit": 1,
  "kinds": [
    { "id": "weavery", "name": "Weavery", "good": "cloth", "output": 6,
      "inputs": { "wool": 9 }, "overhead": 120, "price": 150, "resale": 75 }
  ]
}
```

The player buys workshops through dialogue:

- `buy_workshop` pays the kind's `price` for one in the town market where the
  player stands. It is refused in a village or elsewhere, past `limit`
  workshops of any kinds in that town, or without the money.
- `sell_workshop` sells one back for its `resale`.

On each occurrence, every workshop settles at its town's current indices,
with no spread:

- Its net is the value of `output` units of `good`, minus the value of its
  `inputs`, minus `overhead`.
- The value of `n` units is `price × index × n ÷ 1,000`, rounded down once.
- All nets are summed. A gain is received up to the currency bound, and
  anything past it is reported as forgone; a loss is paid from what the
  player holds, and anything left over is reported as a shortfall.
- Workshops never move prices.

Validation:

- `good` and `inputs` must be trade goods, each 1 to 10,000 units.
- The limit is 1 to 100 (`invalid_limit`).
- `resale` is at most `price` (`invalid_resale`), so buying and selling
  back never pays.

### Banking

A world with a calendar may keep one bank:

```json
"banking": { "branches": ["greyford", "vellmarket"], "monthly_interest_basis_points": 25 }
```

- **Carried cash and the bank.** The player's currency is what they carry,
  as before. The bank account is held apart: it is not carried, and it
  starts at zero. There is one account, reached at every branch.
- **Branches.** `deposit <amount>` moves carried currency into the bank
  and `withdraw <amount>` takes it out, only at a branch, at once and
  without passing time. Zero, more than is there or a total past the
  currency bound on either side is refused, and changes nothing. A branch
  offers depositing all that is carried and withdrawing the whole balance.
- **Interest** is paid into the bank at each Gregorian month end, on the
  average of that month's daily closing balances:
  `sum of the closes × monthly_interest_basis_points ÷ (days in the month ×
  10,000)`, rounded down once, and credited up to the currency bound, with
  any rest reported as forgone. Each calendar day closes at the balance
  held at its last minute, so only a day's end counts however much moves
  that day, and a day before any deposit closes at nothing. The divisor is
  every day of the month: 28 to 31.
- **Midnight comes first.** Every midnight the day closes before anything
  else due at that minute. On the first of a month the month before then
  settles: its interest is credited, then [monthly wages](#troops-and-battles) are
  paid, and the month's sum starts again. A deposit, event or anything
  else at the new month's midnight belongs to the new month and cannot
  change the old one's closes. Events report `MonthEnded` (the month that
  ended), `InterestCredited` (the average, the interest and anything
  forgone) and then the wages.
- **Saves** keep the balance and the sum of this month's closes so far;
  how many days that covers follows from the date. A save is refused with
  a bank in a world without one, a balance past the currency bound, or a
  sum larger than the days closed this month could hold.

Validation:

- Banking needs world time with a calendar (`time_disabled`,
  `calendar_disabled`).
- There is at least one branch, each a real location, named once
  (`invalid_banking`, `missing_reference`, `duplicate_id`).
- `monthly_interest_basis_points` is a hundredth of a percent a month, 0
  to 10,000 (`invalid_banking`); 25 is 0.25%.
- Only one bank exists. Loans, debt, other currencies and banks of rival
  powers are not part of the format.

### Proficiencies

A proficiency is a rank the player gains, used by the capability that
defines it. The economy defines `trading`:

```json
"trading": { "name": "Trade", "max": 3, "narrow_percent": 4 }
```

- Each rank takes `narrow_percent` off every spread: `spread × (100 −
  narrow_percent × rank) ÷ 100`, rounded down. With 15% and rank 1, that is
  14%.
- `max` is 1 to 100, and `narrow_percent × max` is at most 100.
- The round-trip check above applies to the narrowest spread, at `max`.

Ranks come from two places:

- **Points.** A level entry may grant `"proficiency_points"`, the first
  level's being the starting pool. The player spends them with
  `train trading [points]`. Levels that grant points in a world with no
  proficiency are `proficiencies_disabled`, and levels that grant more in
  all than the proficiencies' `max` ranks add up to are `invalid_points`.
- **Effects.** `raise_proficiency` teaches ranks without using points; its
  `ranks` is 1 to `max`. Like a technique grant, it teaches only the ranks
  that fit under `max` and nothing once there, so a lesson is never
  refused.

Taught ranks can take the place of points: points that no proficiency has
a rank left for can never be spent, and are not shown as unspent. Saves
keep each rank's trained and taught parts. Unspent points are derived from
the level, and a save holds taught ranks only in a world with an effect
that teaches them, and workshops only of kinds an effect sells.

## Characters

Everyone in the world, including the player, is one entry in `characters.json`.
Talking and fighting are optional components:

```json
[
  { "id": "you", "name": "You", "description": "A stranger in Ashbell." },
  { "id": "elder", "name": "Elder Mara", "description": "…", "dialogue": "mara" },
  {
    "id": "wolf",
    "name": "The Ash Wolf",
    "description": "…",
    "combat": {
      "stats": { "hp": 20, "patk": 8, "pdef": 4, "satk": 0, "sdef": 4, "speed": 110 },
      "xp": 10,
      "loot": [{ "item": "ash_pelt", "quantity": 1 }]
    }
  }
]
```

`world.player` names the player character. It has no dialogue or combat profile
and is placed nowhere; in a combat world its numbers come from the level table.
A location's `characters` list places the others. A placed character is present
while its `requires` condition holds; the player can talk to it if it has a
`dialogue` and attack it if it has a `combat` profile: its `stats` (see
[Stats](#stats-damage-and-skills)), the `xp` granted on defeat, optional `loot`,
optional `skills` (skill IDs, usable once the profile's `level` reaches each
skill's unlock level), `basic_channel` (`physical` by default), `level`
(default 1; it also scales the XP the character grants), an optional
`group`, an optional `resources` choice (see [MP and Rage](#mp-and-rage)), and
the real-time-only `ally`, `targeting`, `guard_hold` and `reaction` (see
[Real-time fights](#real-time-fights)). A defeated character is gone: it is no longer listed and cannot be
talked to. A character with a combat profile is one instance: it may be placed
at most once, and its defeat is permanent (no respawns) unless its group is
repeatable. Other
characters may appear at several locations. Combat profiles require the world's
`combat` block.

A character with `"kind": "feature"` is a thing rather than a person, such as
an abandoned camp or a ring of stones. Examining it opens its dialogue, whose
lines describe what is seen; clients offer "Examine" instead of "Talk to".
A feature needs a dialogue and has no combat profile, army or movement
(`invalid_feature`). `kind` defaults to `person`.

A character may name the `faction` it belongs to, which must exist
(`missing_reference`). Clients show it beside the name; nothing in the
rules follows from it yet.

A character with a `companion` block is a named companion who can travel in
the player's party; see [Named companions](#named-companions).

## Factions, diplomacy and standing

Three optional, separate parts of `world.json`. A world may author factions
alone, as political entities that characters belong to, with no mutable
state; diplomacy and standing each add state only when authored.

```json
"factions": [
  { "id": "keep", "name": "Hollin Keep" },
  { "id": "fen", "name": "the fen bands" },
  { "id": "guild", "name": "the Vellmarket wool guild" }
],
"diplomacy": { "at_war": [["keep", "fen"]] },
"standing": [
  {
    "id": "renown",
    "name": "Renown",
    "min": 0,
    "max": 1000,
    "thresholds": [{ "at": 10, "name": "Known on the fen roads" }]
  },
  {
    "id": "favour",
    "name": "Favour",
    "scope": "faction",
    "min": -100,
    "max": 100,
    "starts": { "fen": -40 },
    "thresholds": [{ "at": -40, "name": "Distrusted" }, { "at": 20, "name": "Trusted" }]
  }
]
```

- **Factions** have unique IDs and a non-blank `name`, which is prose and so
  translatable. A faction owns, decides and fields nothing by itself.
- **Diplomacy** is war or peace between each unordered pair of factions.
  `at_war` lists the pairs at war at the start, each once in either order
  (`duplicate_pair`), between two different (`self_relation`), existing
  factions; every other pair starts at peace. Only the `declare_war` and
  `make_peace` effects change it afterwards, and they and the `at_war`
  condition need the `diplomacy` block (`diplomacy_disabled`), which may be
  `{}` when every pair starts at peace. Saves keep the pairs at war now, each
  in one canonical order; loading checks only that each is a canonical pair
  of two different, existing factions in a world with diplomacy.
- **Standing** tracks are bounded integers the world measures the player
  by; there are no built-in tracks such as renown or honour. A track runs
  from `min` to `max` (`min` below `max`, both within ±`STANDING_BOUND`,
  1,000,000: `invalid_bounds`). Its `scope` is `global` (the default), one
  value for the world, or `faction`, one value per faction, which needs
  factions (`standing_scope`). It starts at `start` (default 0), and a faction
  track at `starts` for the factions it names (only faction tracks have
  `starts`: `standing_scope`); starts lie within the bounds
  (`invalid_start`). `thresholds` name ranges for presentation, in strictly
  rising order within the bounds (`invalid_threshold`): a value shows the
  name of the highest threshold it has reached, and none below the first.
  Saves keep every value; loading checks only that every track, and every
  faction on a faction track, has one within the bounds. War, peace and
  standing move freely both ways, so a save is not checked for how they got
  there; the package revision binds the rules that move them.

```json
{ "kind": "change_standing", "track": "renown", "by": 10 }
{ "kind": "change_standing", "track": "favour", "faction": "fen", "by": -20 }
{ "kind": "declare_war", "factions": ["fen", "guild"] }
{ "kind": "make_peace", "factions": ["keep", "fen"] }
```

`change_standing` moves the value by `by` and then clamps it to the track's
bounds, so it never refuses; a change the bound absorbs entirely, such as
renown gained at its maximum, reports nothing. `by` is non-zero and at most
`max - min` in size (`invalid_change`). A faction track's conditions and
effects name a `faction`, and a global track's never do (`standing_scope`).
A `standing` condition's `at_least` lies above `min` and at most `max`, or
it would always or never hold (`invalid_standing`). Declaring a war already
fought or making a peace already kept changes nothing and reports nothing.
These effects work in dialogue choices and events; start answers may
change standing but not diplomacy, which `at_war` authors directly.

## Start questions

`start_questions` in `world.json` are asked at New Game, before the first
turn, such as the player's background. Every question is asked, in order, and
an answer never skips or adds a question.

```json
"start_questions": [
  {
    "id": "errand",
    "name": "Errand",
    "text": "What brings you to the archive?",
    "options": [
      {
        "id": "scholar",
        "text": "I study the old river and its maps.",
        "effects": [{ "kind": "set_flag", "flag": "river_scholar" }]
      },
      { "id": "reader", "text": "Only to read." }
    ]
  }
]
```

- `name` is a short label for the answer once given; the status panel shows
  `Errand: Only to read.`
- Each question needs at least one option (`empty_start_question`); question
  IDs, and option IDs within a question, are unique.
- An option's `effects` apply in order to the starting state: `set_flag`,
  `grant_items`, `grant_currency`, `grant_technique` (with XP, since an answer
  is given once), `raise_proficiency` and `change_standing`. Quests,
  `take_items`, `pay_currency`, workshops, evidence, phases and diplomacy are
  refused (`invalid_effect`): no giver or market is at hand before play
  begins, and the authored start already fixes who is at war. The starting currency plus the
  largest currency grant of each question must stay within `CURRENCY_BOUND`
  (`start_overflow`).
- Later conditions and text read what an answer produced like any other
  state. Saves keep the chosen option IDs, and a save must answer every
  question with one of its options.

Start questions shape the initial state; they are not identity editing, and
nothing re-runs them once play begins.

## Evidence

`evidence` in `world.json` defines what the player can find out in an
investigation: observations, testimony or physical clues.

```json
"evidence": [
  {
    "id": "displaced_cargo",
    "name": "Displaced cargo",
    "description": "The bandits' crates carry the lost wagons' seal.",
    "source": "The bandits' camp",
    "facts": [
      "The crates bear the lost wagons' seal.",
      "They were found beyond the fork, with no wagons near.",
      {
        "text": "The fork they lay past is paved with old stone.",
        "when": { "kind": "evidence", "evidence": "impossible_fork" }
      }
    ],
    "interpretations": [
      { "text": "The bandits robbed the wagons and are lying about it." },
      {
        "when": { "kind": "evidence", "evidence": "impossible_fork" },
        "text": "The cargo went where the wagons went, by no road anyone knows."
      }
    ],
    "item": "caravan_seal"
  }
]
```

- The `discover_evidence` effect makes evidence known for good, reported as
  `EvidenceDiscovered`; discovering it again does nothing. The `evidence`
  condition reads it.
- `item` optionally links the evidence to a physical item. Carrying the item
  does not make the evidence known, nor does knowing the evidence give the
  item: possession and recognition are separate transitions.
- `source` names where the player learns it, and `facts` what was observed
  or said; both are fixed prose. A fact written as a bare string is known
  from discovery; one written as `{ "text", "when" }` becomes known once the
  evidence is known and its `when` holds, so evidence can be discovered at
  the first observation and fill in as the investigation goes on. The known
  facts are derived, never saved (`Engine::evidence_facts`, indices in
  authored order). When a command reveals a fact of evidence already known,
  the engine reports `EvidenceFactLearned` with its index, once; facts that
  hold when the evidence is discovered arrive with `EvidenceDiscovered`. A
  fact's `when` follows the reading rule below (`fleeting_fact`), so a fact
  once known is never removed or rewritten. `interpretations` are ways of reading those
  facts, in the order understanding deepens. The current reading is the last
  whose optional `when` holds (`Engine::evidence_reading`); it is derived,
  never saved. When a command changes the reading of evidence already known,
  the engine reports `EvidenceReinterpreted` with the new reading's index;
  evidence found by the same command reports only `EvidenceDiscovered`. The
  facts never change: only the player's understanding does.
- A reading's `when` may use only evidence, flag and phase conditions under
  `all`, `any` and `at_least`, never `not`, so an understanding once reached is never
  lost (`fleeting_interpretation`).
- Authored conditions decide what a combination of evidence supports, such as
  two readings out of three under `at_least`; there is no inference
  engine.
- A condition on evidence that no effect discovers is an error
  (`undiscoverable_evidence`). Start answers and scheduled events cannot
  discover evidence (`invalid_effect`).

## Story phases, main quests and outcomes

`phases` in `world.json` lists the story's phases in order. The first is
current at the start; the `enter_phase` effect moves the story on to a later
phase, passing any between, and is ignored for the current or an earlier
one. A phase changes only through story effects: world time, waiting and
resting never move it. Every phase after the first must be entered by some
effect (`unreachable_phase`); start answers and events cannot enter phases.

```json
"phases": [
  { "id": "road", "name": "The Road to Thornwick" },
  { "id": "leads", "name": "The Buried Road" }
]
```

A quest with `"main": true` belongs to the route's main questline; others are
side quests. A quest's optional `requires` condition must hold to take it up
(refused with `QuestLocked`), which is how quests chain and how side quests
unlock in waves by phase. Validation rejects a quest that waits on itself
through its prerequisites (`quest_cycle`) and a main quest that requires a side
quest's progress on every branch (`main_requires_side`); a side quest may still
be one alternative under `any`. Unchosen quests simply stay available: there
is no failure for a lead not taken.

`outcomes` are the route's authored endings:

```json
"outcomes": [
  {
    "id": "first_chapter",
    "name": "The first chapter closes",
    "text": "You have chosen your road.",
    "when": { "kind": "flag", "flag": "lead_chosen" }
  }
]
```

After each command, if no outcome has been recorded, the outcome whose `when`
now holds is recorded for good and reported as `OutcomeReached`; play goes on.
Outcomes must exclude each other provably, or two could hold at once
(`ambiguous_outcomes`): of every pair, one must require a condition the
other requires under `not`, or the two must require different statuses of
one quest. So at most one ever holds, whatever order things happen in. No outcome may
hold at the start: each `when` must require, on every branch, something no
start provides, such as a quest taken up, evidence, a workshop, a phase after
the first, a flag no start answer sets, standing beyond what the authored
start and the start answers could give (above the most, or under `not`,
below the least), or a war or peace the start does not have
(`outcome_at_start`). A war between two factions and its negation exclude
each other whichever order names the pair, and so do standing of at least
one value and, under `not`, standing of at least a lower one on the same
track and faction. Terminal and failure
endings are not yet modelled.

The journal (`Engine::journal`, the CLI's Quests panel) shows the current
phase, main quests then side quests, leaving out available quests whose
`requires` does not hold yet, the evidence known and the outcome reached.

## Dialogue and quests

Each dialogue has a `start` node ID and a `nodes` array. A node has authored
`text` and optional `choices`. Each choice has authored `text`, an optional
`requires` condition, optional `next`, and an optional list of typed
`effects`:

```json
{ "kind": "accept_quest", "quest": "quiet_the_track" }
{ "kind": "complete_quest", "quest": "quiet_the_track" }
{ "kind": "set_flag", "flag": "hall_open" }
{ "kind": "grant_technique", "technique": "cloud_palm", "rank": 1, "xp": 0 }
{ "kind": "grant_items", "items": [{ "item": "pen", "quantity": 1 }] }
{ "kind": "take_items", "items": [{ "item": "pen", "quantity": 1 }] }
{ "kind": "grant_currency", "amount": 60 }
{ "kind": "pay_currency", "amount": 150 }
{ "kind": "buy_workshop", "workshop": "weavery" }
{ "kind": "sell_workshop", "workshop": "weavery" }
{ "kind": "raise_proficiency", "proficiency": "trading", "ranks": 1 }
{ "kind": "discover_evidence", "evidence": "wheel_ruts" }
{ "kind": "enter_phase", "phase": "lost_wagons" }
{ "kind": "change_standing", "track": "favour", "faction": "keep", "by": 20 }
{ "kind": "declare_war", "factions": ["fen", "guild"] }
{ "kind": "make_peace", "factions": ["keep", "fen"] }
{ "kind": "join_party", "character": "wren" }
{ "kind": "join_party", "character": "oake", "summon": true }
{ "kind": "leave_party", "character": "wren" }
{ "kind": "move_player", "to": "ruins" }
```

Effects apply in authored order to the staged state, and the choice commits
or fails as a whole: if any effect is refused, such as taking items the player
does not carry or completing a quest that is not ready, nothing the earlier
effects did is kept. `grant_items` gives items as quest rewards do (equipment
arrives as individual pieces); `take_items` hands over counted items only.
`grant_currency` and `pay_currency` need the economy; paying more than the
player has refuses the choice. `buy_workshop` and `sell_workshop` act in the
town where the player stands ([Workshops](#workshops)), and
`raise_proficiency` teaches ranks without spending points, up to the top
rank ([Proficiencies](#proficiencies)). Events cannot
use these three. `change_standing`, `declare_war` and `make_peace` are
described under [Factions](#factions-diplomacy-and-standing), and
`join_party` and `leave_party` under [Named companions](#named-companions);
only dialogue choices may change the party.
`move_player` puts the player at `to`, an authored location
(`missing_reference` otherwise), with no road between: a scripted arrival,
such as a crossing at the end of a story. Like `Enter`, it ignores roads,
exits and their `requires`, and whether the place is known; the place left
and the place reached both count as visited, the party comes along, and no
world time passes. A place already reached changes nothing. The client sees
the same `Moved` and `LocationViewed` events a journey ends with. If the
speaker is not at the new place (a companion in the party is), the
conversation ends there instead of going on to `next`. A choice moves the
player at most once (`multiple_moves`). Only dialogue
choices may move the player (`invalid_effect` in an event or a start
option), and none can while a fight is on, as no choice can.
A choice can be taken again while its condition holds, so a one-time gift
pairs `grant_items` with `set_flag` under a `not` condition on that flag.

A choice may also carry:

- `id`: names the choice within its node, unique there (`duplicate_id`).
- `once: true`: once taken, the choice is never offered again, such as a
  question asked. It needs an `id` (`once_without_id`): saves remember taken
  choices by dialogue, node and choice ID, so reordering a node's choices
  keeps them valid, while removing a taken choice's ID makes the save
  unloadable.
- `back: true`: the choice returns to its `next` node, typically a hub of
  questions. Where it is the only choice its node lists, what the hub lists
  stands in its place, with the hub's own text, conditions, effects and `once`:
  an answer is read over the questions still to ask, and none costs a step
  back. Beside other choices (a follow-up question) it is listed as authored
  while the hub still lists one that leads on (one with a `next`), even a
  locked one shown with its `blocked_text`; once the hub lists only choices
  that end the conversation, those replace it there too. The hub's own text is
  not shown again unless the player goes back to it, so write nothing there
  that is not also said on the way in. With nothing listed at the hub, the
  back choice disappears. A back choice needs a `next` and has no effects of
  its own (`invalid_back`).

```json
{
  "id": "questions",
  "text": "Pell sets down her pen. 'Briefly.'",
  "choices": [
    { "id": "founders", "text": "Who built the archive?", "next": "founders", "once": true },
    { "id": "quiet", "text": "Why must it be so quiet?", "next": "quiet", "once": true },
    { "text": "That is all. Thank you." }
  ]
},
{
  "id": "founders",
  "text": "'The river guilds.'",
  "choices": [{ "text": "Let me ask something else.", "next": "questions", "back": true }]
}
```

A choice whose `requires` fails is hidden, unless it has `blocked_text`: then
it is listed as unavailable with that reason, the way a locked exit is, so a
player with seven copper learns that the toll is eight. `blocked_text` needs a
`requires` to explain (`unconditional_blocked_text`).

```json
{
  "text": "Two silver for what you know.",
  "next": "talks",
  "requires": { "kind": "item", "item": "silver", "quantity": 2 },
  "blocked_text": "You do not have two silver to offer.",
  "effects": [{ "kind": "take_items", "items": [{ "item": "silver", "quantity": 2 }] }]
}
```

Choices are filtered and then numbered contiguously from one, unavailable
ones included, so `ChooseDialogue(n)` and `Engine::dialogue_choices` (each a
`DialogueOption` with its text and, when unavailable, its `blocked` reason)
always agree. Choosing an unavailable choice is refused with `ChoiceBlocked`
and changes nothing. Omitting `next` ends the conversation. A node with no
listed choices displays its text and ends the conversation; one whose
choices are all unavailable stays open so they can explain themselves, until
the player moves on or talks to someone else. Moving, attacking, using a skill or resting also closes
the conversation.

A quest's `giver` must be a character with a dialogue. Its objective is one of:

```json
{ "kind": "defeat", "character": "wolf" }
{ "kind": "flag", "flag": "map_found" }
```

A `defeat` objective needs the world's `combat` block and a placed character
with a combat profile; an active quest becomes ready when that character is
defeated. A `flag` objective names a declared flag; an active quest becomes
ready when the flag is set, so a world without combat can still have a main
questline. Accepting after the defeat or flag makes the quest ready immediately.
`reward_xp` defaults to 0 and must stay 0 in a world without combat.
`reward_techniques` lists technique grants (see [Techniques](#techniques)). Accept/complete actions require the available
giver in the player's current location, whether invoked by dialogue or a direct
command. Completion grants rewards once, sets flags, and emits stored completion
prose. A quest's own `requires` is its prerequisite: a dialogue choice that
accepts the quest is hidden while taking it would be refused for that reason,
counting the effects before it in the list (completing one quest may open
the next), so the choice need not repeat the condition.

## Combat block, numeric rules and templates

The optional `combat` object in `world.json` holds the level table, skills and
combat prose. Everything in it except the `timeline` and `realtime` describes
characters however a fight is run; the `timeline` enables turn-based
encounters and [`realtime`](#real-time-fights) real-time fights. See
[Combat architecture](combat.md) for which rules belong to which layer:

```json
"combat": {
  "special_name": "Witchcraft",
  "cross_share": 25,
  "timeline": { "action_cost": 100000, "speed_cap": 200 },
  "resources": { "mp_regen_percent": 3, "rage_per_action": 1, "rage_per_max_hp": 20 },
  "levels": [
    { "xp": 0, "stats": { "hp": 34, "mp": 24, "patk": 3, "pdef": 4, "satk": 10, "sdef": 6, "speed": 100 } },
    { "xp": 12, "stats": { "hp": 40, "mp": 30, "patk": 3, "pdef": 5, "satk": 12, "sdef": 7, "speed": 100 } }
  ],
  "skills": [
    {
      "id": "bolt",
      "name": "Bolt",
      "power": 170,
      "channel": "special",
      "cost": 12,
      "text": "{attacker} loose a bolt of witchlight. {target} takes {damage} damage."
    }
  ],
  "player_skills": ["bolt"],
  "player_basic_channel": "physical",
  "narrative": {
    "attack": ["{attacker} swing the staff. {target} takes {damage} damage."],
    "hurt": ["{attacker} rakes {target} with a cold touch: {damage} damage."],
    "victory": "{target} concedes.",
    "death": "The duel is lost."
  }
}
```

### Stats, damage and skills

Every level entry and combat profile has seven `stats`: `hp`, `mp` (optional,
default 0), physical attack and defence `patk`/`pdef`, special attack and
defence `satk`/`sdef`, and `speed`. Each is at most 9,999, and HP and speed are
at least 1. Speed is how quickly a character acts: the turn-based timeline
turns it into the delay between turns.

Level entries supply cumulative `xp` and the player's stats at that level. The
first entry requires zero XP; thresholds strictly increase; no stat decreases
between levels. Saves hold only current HP and MP, XP, level and spent stat
points; every other stat is derived. Levelling up restores HP and MP fully, to
the effective maxima.

### MP and Rage

Every fighter can use two resources: **MP**, a reserve that starts full and
is kept between fights, and **Rage**, momentum that starts at 0 and builds
from fighting. `resources` sets their rules; every field is optional, and zero
or absent leaves a rule out:

```json
"resources": {
  "mp_regen_percent": 3,
  "rage_per_action": 1,
  "rage_per_max_hp": 20,
  "rage_cap": 100,
  "rage_carries": true,
  "mp_recovery": { "percent": 10, "every": 60 },
  "rage_decay": { "points": 5, "every": 30 }
}
```

| Field | Meaning |
| --- | --- |
| `mp_regen_percent` | Turn-based only: percent of maximum MP regained per baseline turn of [encounter](#encounters) time. |
| `rage_per_action` | Rage for each attack or skill the character resolves, credited after it. |
| `rage_per_max_hp` | Rage for taking damage equal to maximum HP, proportionally and cumulatively. |
| `rage_cap` | The most Rage anyone holds (1 to 9,999); at the cap nothing is banked toward the next point. Absent, Rage saturates. |
| `rage_carries` | Rage stays with the character after a fight. Absent or false, it clears when a fight ends. |
| `mp_recovery` | `percent` (1–100) of maximum MP, rounded down but at least 1, each time world time reaches a multiple of `every` minutes (1 to 43,200). |
| `rage_decay` | `points` (1 to 9,999) of Rage lost each time world time reaches a multiple of `every` minutes. Rage drained to 0 keeps no part of a point. |

Recovery and decay count fixed minutes of the clock from minute 0, so a
wait, a rest or a journey crosses the same boundaries however it is split.
They apply before anything else scheduled at the same minute. Fights never
pass world time, and encounter time is not world time, so MP never
regenerates twice for the same span. Without a world clock they never apply
(`unused_resource`), and decay without `rage_carries` has nothing to drain.

Which resources a character uses is chosen with `player_resources` in the
combat block and `resources` in a [combat profile](#characters), each
`{ "mp": true, "rage": false }` with both fields given. Without a choice, a
character uses MP when its maximum MP is above 0 and Rage when the world has
`rage_per_action` or `rage_per_max_hp`. A resource a character does not use
stays at 0 and gains, regains and pays for nothing; clients show it as absent
rather than empty. Characters may use MP only, Rage only, both or neither.

A skill costs `cost` from its `resource` (`mp` by default), or `costs` in
both at once:

```json
{ "id": "storm", "name": "Storm Cut", "power": 200, "channel": "physical",
  "costs": { "mp": 6, "rage": 3 }, "text": "{attacker} cut a storm at {target}: {damage} damage." }
```

A skill gives one form or the other (`conflicting_costs`). It is usable only
when every cost is covered; MP is checked and spent first. A refused skill
changes nothing. A character's skills may not cost a resource it was chosen
not to use (`inactive_resource`), and a Rage cost above `rage_cap` can never
be paid (`unaffordable_skill`).

A world may name Rage in its prose as momentum or fighting spirit; it stays
the same resource.

### Stat points

A level entry may grant `points` on reaching it (the first level's are the
starting pool), and the combat block's `stat_points` says what they buy:

```json
"stat_points": {
  "values": { "hp": 5, "patk": 1, "pdef": 1, "speed": 2 },
  "caps": { "speed": 10 },
  "respec": "safe"
}
```

`values` lists every stat that accepts points and what one point adds; `caps`
optionally limits the points one stat may take; `respec` is `never` (the
default) or `safe`, which refunds every point at a safe location. Points and
`stat_points` come together, and even every point in one stat, up to its cap,
must keep that stat within 9,999 at every level. The player spends points
outside encounters (`allocate <stat> [points]`); a gained maximum HP or MP is
gained now too. Effective stats are the level table plus spent points, derived
whenever needed and never saved.
HP/damage use `u32`; XP and item counts use `u64`. Overflow refuses the whole
command with no partial rewards or state.

There are two damage channels, physical and special. `special_name` (required,
non-empty) is the world's name for special — magic, 内力, mana — and clients
show it wherever "special" would appear. A hit uses the combined attack `A` and
combined defence `D` of its channel: 100 × the channel's stat plus
`cross_share` (0–100, default 25) × the other channel's stat. Then

```text
damage = max(1, floor(A × power × A / (100 × 100 × (A + D))))
```

capped at the target's remaining HP. Defence equal to the combined attack
halves damage; no scale constant or character level enters.

A skill has an `id`, `name`, `power` (1–1,000; a basic attack is 100), a
`channel`, a `cost` (default 0, spent exactly as authored) in its `resource`
(`mp`, the default, or `rage`) or [`costs`](#mp-and-rage) in both, an action
`time` in percent of a basic attack (default 100; the turn-based timeline
delays the user's next turn by it), the `level` at which the player can use it (default 1), an
optional `cross_share` overriding the world's, its own `text` template
(`{attacker}`, `{target}`, `{damage}`), and the real-time-only `impact` and
`poise` (see [Weapon handling and timed defence](#weapon-handling-and-timed-defence)). `player_skills` lists the player's skills; `player_basic_channel`
and a profile's `basic_channel` set the channel of each character's basic
attack. Every usable skill and basic attack needs attack in its channel, and
every MP skill must be affordable with the MP its user has when it unlocks;
rage builds up during a fight, so rage costs have no ceiling but `rage_cap`.

### Techniques

A technique is mastered rank by rank, and the author names every rank in the
source's own terms; players see that name, never a number:

```json
"techniques": [
  {
    "id": "azure_breath",
    "name": "Azure Breath",
    "xp_share_percent": 20,
    "ranks": [
      { "name": "First Layer", "xp": 0, "passive": { "mp": 10, "satk": 2 } },
      { "name": "Second Layer", "xp": 10, "passive": { "mp": 20, "satk": 4 } },
      { "name": "Third Layer", "xp": 30, "passive": { "mp": 35, "satk": 7 },
        "requires": { "kind": "flag", "flag": "scripture_found" } }
    ]
  },
  {
    "id": "cloud_palm",
    "name": "Cloud Palm",
    "ranks": [
      { "name": "Drifting Cloud", "xp": 0, "skill": "palm_drifting" },
      { "name": "Gathering Storm", "xp": 30, "skill": "palm_storm" }
    ]
  }
],
"player_techniques": [{ "technique": "azure_breath" }],
"core_art": "azure_breath",
"technique_xp_per_use": 10
```

- **Ranks** have cumulative technique-XP thresholds starting at 0. A rank may
  name the `skill` the technique is used as at that rank (an ordinary skill,
  which then joins the player's usable skills) and a `passive` stat bonus: the
  technique's whole bonus at that rank, replacing the previous rank's. An
  internal art is a technique with passives and no skill.
- **Training.** Each use of a technique's skill in an encounter earns
  `technique_xp_per_use` (default 10), with the same level falloff as character
  XP. Each victory also gives every learned technique its `xp_share_percent` of
  the character XP earned; keep it small so internal arts deepen slowly.
- **Gates.** A rank's `requires` condition is a breakthrough gate: technique
  XP waits at that rank's threshold until they hold, and the technique rises
  as soon as they do.
- **Grants** (`player_techniques`, the `grant_technique` dialogue effect and
  quest `reward_techniques`) teach a technique if unknown, raise it to at least
  `rank` (teaching passes gates), then add `xp`. A dialogue choice can be taken
  again, so dialogue grants carry no XP; one-time XP comes from quest rewards.
  A skill belongs to at most one technique.
- **Realm.** `core_art` names the technique whose current rank name is shown as
  the player's realm.

Effective stats are the level table, spent stat points and learned
techniques' current rank bonuses, derived whenever needed. Even every rank's
largest bonus together with every stat point must keep each stat within 9,999.

### Equipment

The combat block declares the world's `slots` and the player's starting gear;
an item with an `equipment` part can be worn:

```json
"slots": ["main_hand", "off_hand", "body", "neck"],
"player_equipment": ["practice_sword", "buckler", "leather_vest"]
```

```json
{
  "id": "greatsword",
  "name": "Greatsword",
  "description": "It needs both hands and a moment to swing.",
  "equipment": {
    "slots": ["main_hand", "off_hand"],
    "bonuses": { "patk": 8 },
    "basic_time": 130
  }
}
```

- `slots` lists the slots a piece occupies (a two-handed weapon takes two);
  `capabilities` names what wielding it allows (see below);
  `bonuses` adds to stats while worn; `speed_penalty` subtracts from speed;
  a weapon's `basic_channel` and `basic_time` replace the wearer's basic attack
  (pieces that set either must share a slot, so only one is ever worn);
  `modifiers` scale damage taken on a channel by `num / den` (0–10 over 1–10:
  `0/1` immunity, `1/2` resistance, `2/1` vulnerability).
- Each piece obtained (starting gear, loot, quest rewards) is an individual
  item with its own number; other items keep counts. Starting gear is worn in
  order while its slots are free.
- The player wears pieces outside encounters (`equip <#>`); whatever held the
  slots returns to the pack. Worn bonuses are part of effective stats, derived
  and never saved.
- `drop <#>` leaves a piece from the pack behind for good, outside fights
  only; a worn piece must be taken off first (`DropWorn`). Its number is never
  reused, and the save keeps each dropped piece's record under its old number
  (`dropped`, tier and enchantment included), so the checks that tie held
  items, spent materials and crafting lessons to recorded progress stay exact.
- Several modifiers on one channel multiply, any immunity means no damage at
  all, and the product stays within 1/10 to 10. Speed penalties add up and
  apply before the speed cap; speed never drops below 1. The best piece for
  every slot, with levels, points and technique bonuses, must keep each stat
  within 9,999.

### Mass

Any item, counted or wearable, may give the mass of one unit or one piece in
whole grams:

```json
{ "id": "iron_mail", "name": "Iron mail", "description": "Heavy rings.", "mass_g": 9000, "equipment": { "slots": ["body"] } }
```

- `mass_g` is 1 to 1,000,000 (`invalid_mass`); an item without one is not
  weighed. Currency is a ledger and weighs nothing.
- `Engine::carried_mass` derives what the player carries, never saved: each
  counted unit at its mass, plus every owned piece exactly once, worn or
  packed. Wearing, taking off and improving a piece change nothing; gaining,
  using, selling, giving or dropping an item does. Sums use checked integer
  arithmetic, and a save whose total would not fit 64 bits is refused.
- The engine applies no rule of its own to mass: what load does (movement,
  cargo limits) is the host's. `speed_penalty` stays a separate, worn-only
  stat effect.

### Consumables

An item with a `consumable` part restores HP and MP when used:

```json
{
  "id": "healing_draught",
  "name": "Healing draught",
  "description": "Bitter, green, and better than bleeding.",
  "consumable": { "hp": 30 }
}
```

- `hp` and `mp` each default to 0. At least one is positive, both are at
  most 9,999, a consumable is not also equipment, and it restores MP only
  where some level, stat point, technique or piece can give the player MP
  (`invalid_consumable`).
  A world without combat has no HP or MP to restore (`combat_disabled`).
- `use <item>` spends one unit and restores up to the effective maxima. A
  use that would restore nothing is refused, and nothing is spent.
- In an encounter a use is the player's turn: it takes one basic action's
  time and the opponents act before the player's next turn. It earns no rage
  and no technique XP.
- A consumable may also be a trade good or a ware, so food bought cheaply in
  one place heals in another.

### Forging and improvement

A location can offer crafting `stations`, and the combat block lists
`recipes` that forge a wearable item at one of them:

```json
"stations": ["anvil"]
```

```json
{
  "id": "iron_sword",
  "station": "anvil",
  "inputs": [{ "item": "iron_ingot", "quantity": 2 }],
  "output": "iron_sword",
  "known_when": { "kind": "flag", "flag": "taught_forging" },
  "requires": { "kind": "technique", "technique": "smithing", "rank": 1 },
  "trains": { "technique": "smithing", "xp": 10 }
}
```

An item's `equipment` can list improvement `tiers`, in order:

```json
"tiers": [{
  "name": "Fine {item}",
  "bonuses": { "patk": 6 },
  "speed_penalty": 5,
  "station": "anvil",
  "cost": [{ "item": "iron_ingot", "quantity": 1 }],
  "requires": { "kind": "technique", "technique": "smithing", "rank": 2 }
}]
```

- A recipe is hidden until `known_when` holds (a teacher, a found plan or a
  quest sets its flag), then listed; it can be used once `requires` holds,
  and the menu says what is missing. Proficiency is an ordinary technique,
  such as Smithing with named ranks; `trains` gives it XP on each success,
  and teaches it if unknown. It may not set a rank.
- `forge <recipe>` at the station spends the inputs and makes one new piece.
  `improve <#>` raises a piece one tier at that tier's station. A tier's
  `bonuses` replace the item's (or the previous tier's) whole, and its
  `speed_penalty`, when set, replaces the penalty; slots, weapon overrides
  and modifiers stay. The piece is named by the tier's template, where
  `{item}` is the item's name, so word order can follow the world's language.
- Every check (station, requirements, materials) runs before anything
  changes; a refusal spends nothing. Results are guaranteed, with no rolls.
  Nothing is forged during a fight.
- Materials are ordinary counted items, each listed once per recipe or tier;
  equipment cannot be a material. The best tier of every piece counts toward
  the 9,999 worst case, and a weapon's basic-attack channel must keep an
  attack at every tier. Stations need a combat block.

### Enchanting

The combat block can list `enchantments`, each laid on a piece at a station:

```json
{
  "id": "keenness",
  "name": "{item} of Keenness",
  "slots": ["hand"],
  "bonuses": { "patk": 2 },
  "station": "altar",
  "catalyst": [{ "item": "ember_shard", "quantity": 1 }],
  "known_when": { "kind": "flag", "flag": "taught_enchanting" },
  "requires": { "kind": "technique", "technique": "enchanting", "rank": 1 },
  "trains": { "technique": "enchanting", "xp": 10 }
}
```

- An enchantment fits any piece occupying one of its `slots`. `enchant <#>
  <enchantment>` at the station spends the catalyst and lays it on the piece
  for good: a piece takes one enchantment, never replaced or removed.
- Its `bonuses` add to the piece's at whatever tier it is, and improving the
  piece keeps them. The name template applies after the tier's, so `{item}`
  is "Fine Iron sword" and the piece becomes "Fine Iron sword of Keenness".
- Knowledge, requirements, training and the order of checks work as for
  recipes. Effects are passive stat bonuses only. The best enchantment that
  fits each piece counts toward the 9,999 worst case.

### Encounters

`engage` starts an encounter with a fighter at the player's location, in a
world whose combat block has a `timeline`; without one, fighters are listed but
cannot be engaged. The player brings their own vitals into the encounter and
keeps them; each opponent's vitals belong to the encounter and are whole again
next time. Each participant acts on a paused
initiative timeline: an action of `time` percent delays its actor's next turn
by

```text
delay = max(1, ceil(action_cost × time / (100 × min(speed, speed_cap))))
```

ticks (speed at least 1). Everyone's first turn follows one opening delay, so a
faster opponent may act before the player's first command, and a much faster
one may act several times in a row. Ties go to the player's side, then to
participant order. Each command resolves the player's attack or skill, then
every opponent's turn until the player's next turn or the end; an opponent uses
its strongest affordable skill (equal power prefers the cheaper one, then the
later tier), else its basic attack. Only attacks, skills and panels work during
a fight. `action_cost` (1 to 10^12) only sets integer precision; 100,000 gives
every speed up to 255 its own delay. Clients may show the next few turns, labelled
as a projection that assumes basic-action times.

MP regenerates during encounters at `mp_regen_percent` of maximum MP per
baseline turn (one basic action at speed 100) of elapsed time, carrying the
fraction; time at full MP banks nothing. Rage starts at 0 in every encounter,
grows by `rage_per_action` after each of the actor's own actions (so an actor
one point short cannot spend what its own action earns), and by
`rage_per_max_hp` for taking damage equal to its maximum HP, proportionally and
cumulatively. Unless the world sets `rage_carries`, Rage never outlasts the
encounter. See [MP and Rage](#mp-and-rage) for caps, resource choices and costs
in both resources.

The combat block's `groups` shape encounters:

```json
"groups": [
  { "id": "pack" },
  { "id": "warren", "repeatable": true },
  { "id": "spar", "yield_share": 50, "victory_flags": ["spar_won"], "defeat_flags": ["spar_lost"] },
  { "id": "pit", "no_flee": true }
]
```

Engaging a fighter whose profile names a `group` brings in every member placed
at the location, present under its conditions and not defeated, in the
location's order; an ungrouped fighter comes alone. Opponents target the first
opponent still fighting.

`flee` spends the player's turn: opponents act until the player's next turn,
and if the player is still alive then, the encounter ends with nothing granted
or recorded; the opponents are whole again next time. A `no_flee` group
forbids it.

In a group with a `yield_share` (1–100), nobody dies: a hit stops at 1 HP, and a
participant at or below `max(1, ⌊max HP × share / 100⌋)` yields and leaves the
schedule alive. The player yielding ends the encounter as a loss: the group's
`defeat_flags` are set and play continues with the HP left. A defeat objective
cannot target a member of a yielding group.

The encounter is won when every opponent has died or yielded. The player
returns to exploring with the HP and MP left, and each opponent that died grants its loot and XP
and advances defeat objectives. Its XP scales by level difference: ±10% per
level of the opponent's level above or below the player's, capped at ±40% and
rounded down, and nothing from an opponent five or more levels below. It is
recorded as defeated unless its group is `repeatable`, which can be fought
again at once and rewards every victory (a defeat objective counts the first).
Yielded opponents grant and record nothing. A victory sets the group's
`victory_flags`. The player dying is ordinary death.

### Real-time fights

A combat block with `realtime` lets the player fight in real time on a
fixed-step clock inside the engine: one opponent or a group, with allies and
foes who can join while the fight runs. It is optional and may sit beside a
`timeline`; each fighter can then be engaged turn-based or fought in real time.
See [Real-time fights](combat.md#real-time-fights) for the step order, teams,
joins, the host's contact reports and their limits.

```json
"realtime": {
  "steps_per_second": 10,
  "windup": 3,
  "active": 2,
  "recovery": 4,
  "guard_raise": 1,
  "guard_percent": 25,
  "retreat": 6,
  "mp_regen_percent": 10,
  "friendly_fire": false
}
```

- `steps_per_second` (1–1,000): how many steps make one second of fight time.
  Hosts step at this rate to show the real-time fight at its pace; the engine reads no
  clock. MP regeneration is measured per second of steps.
- `windup`, `active`, `recovery` (1–10,000 steps each): a basic attack's
  phases at speed 100. For a fighter at effective speed `s` (at least 1)
  doing an action of `time` percent (a skill's `time`, else a worn weapon's
  `basic_time`, else 100) each phase lasts
  `max(1, ceil(length × time / s))` steps. Nothing else can be started during
  any phase; an attack can land only while active, and at most once.
- `guard_raise` (0–10,000 steps, default 0): how long a guard takes to rise.
  A hit landing on a raised guard deals `guard_percent` (0–100) of its
  damage, rounded down.
- `retreat` (1–10,000 steps): how long turning to retreat takes before the
  player is away; a `no_flee` group forbids it.
- `mp_regen_percent` (0–100, default 0): percent of maximum MP regained per
  second of fight time, carrying the fraction. It is separate from the
  timeline's `resources.mp_regen_percent` and from world-time `mp_recovery`;
  a real-time fight passes no world time.
- `friendly_fire` (default false): whether a host's contact report may land a
  blow on a fighter of the attacker's own team. Without it such a report is
  refused. Nobody ever aims an attack at a teammate.

`EngageRealtime` (the CLI's `fight`) starts a fight with a fighter here and whoever `engage` would bring
in: the fighter alone, or every present, undefeated member of its group, all
on team 1. An `ally` cannot be the one fought in real time. Groups shape real-time fights
as they do encounters: the group the fight started with sets `yield_share`,
`no_flee`, `victory_flags` and `defeat_flags` for everyone in it,
reinforcements included, while each fallen opponent is recorded unless its
own group is `repeatable`. A victory grants loot, XP and objectives exactly
as an encounter's does. Real-time hits never roll crits. Invalid bounds are
`invalid_realtime`.

A [combat profile](#characters) takes three optional fields that only
real-time fights read; turn-based encounters ignore them:

```json
"combat": { "stats": { ... }, "xp": 0, "ally": true, "targeting": "weakest", "guard_hold": 4 }
```

- `ally` (default false): the character fights beside the player. It can
  join a fight only on the player's team (0) and is never the one a fight is
  started with. An ally belongs to no group (`ally_in_group`). Its vitals
  belong to the fight, like an opponent's: it is whole again next time.
- `targeting` (`first` by default, or `weakest`): whom it aims each attack
  at, among the fighters of other teams still fighting. `first` is the
  earliest to have joined, so the player while they fight; `weakest` the
  lowest current HP, ties going to the earliest.
- `guard_hold` (1–10,000 steps, absent by default): it raises its guard
  whenever it is ready and attacks once the guard has been up this many
  steps. Absent, it never guards (`invalid_guard_hold` outside the bounds).
- `reaction` (`parry` or `dodge`, absent by default): the timed defence it
  takes, before anything else its policy would do, whenever it is free
  (ready or guarding) and a foe's attack aimed at it is active and has not
  landed. The world must have that defence (`invalid_reaction`).

### Capabilities

A skill's `requires` lists capabilities the player must all have to use it
([combat.md](combat.md#what-a-weapon-allows)); worn pieces provide their
`capabilities`, and the combat block's `bare` gives a slot's capabilities while
nothing is worn in it:

```json
"slots": ["hands"],
"bare": { "hands": ["fist"] },
"skills": [{ "id": "thrust", "requires": ["staff"], "...": "..." }]
```

```json
"equipment": { "slots": ["hands"], "capabilities": ["staff"] }
```

The combat block's `attack_requires` is the same for the basic attack
(`"attack_requires": ["fist"]`): a world whose basic attack is a blow names
the capability that strikes, so a bow in the hands makes none.

A `bare` key must be a declared slot, and a required capability must be one some
piece or bare slot provides (`missing_reference`). All four default to empty,
which requires and provides nothing, so worlds without them are unchanged.

### Weapon proficiency

The combat block's optional `weapon_proficiency` declares weapon families and
handling disciplines by the world's own names; an equipment's `weapon` says
which it trains ([combat.md](combat.md#weapon-proficiency)):

```json
"weapon_proficiency": {
  "disciplines": [{ "id": "one_handed", "name": "One-handed" }],
  "families": [
    { "id": "balanced_sword", "name": "Balanced sword", "affinities": { "thrusting_sword": 60 } },
    { "id": "thrusting_sword", "name": "Thrusting sword" }
  ],
  "ranks": [{ "rank": 20, "xp": 20 }, { "rank": 100, "xp": 100 }],
  "family_percent": 70,
  "windup_percent": 10,
  "recovery_percent": 15,
  "xp": { "hit": 10, "defense": 5, "target_budget": 60, "challenge_per_level": 20, "trivial_margin": 40 }
}
```

With `"hosted": true` the host keeps the training: the engine still validates the
taxonomy, but teaches nothing, gates no skill by rank and changes no attack's
timing, and a save holding training of its own is refused.

```json
"equipment": {
  "slots": ["hands"],
  "capabilities": ["blade"],
  "weapon": { "family": "balanced_sword", "handling": { "one_handed": 100 } }
}
```

- `affinities` are the percent of this family's direct rank each named family
  may borrow, 1 to 100, directional (`invalid_affinity`).
- `ranks` rise strictly, ranks 1 to 100 (`invalid_proficiency_ranks`). Rank is the
  highest entry whose XP is reached, else 0.
- `family_percent` is the share of an attack's competence that is family rank;
  `windup_percent` and `recovery_percent`, at most 50, are the cuts at competence
  100 (`invalid_proficiency_timing`).
- `xp.hit` and `xp.target_budget` are 1 to 1,000,000, `xp.defense` at most that
  (`invalid_proficiency_xp`). `target_budget` is the most one foe ever teaches.
  `trivial_margin`, 1 to 100, is how far effective rank must pass a foe's challenge for
  it to teach nothing; `challenge_per_level`, at most 100, gives the challenge of a foe
  with no `weapon_challenge`.
- A character's combat profile may set `weapon_challenge`, 0 to 100
  (`invalid_weapon_challenge`).
- `handling` weights are positive and total 100 (`invalid_handling`), over declared
  disciplines; `family` is a declared family (`missing_reference`).
- Pieces with a `weapon` share a slot with each other (`competing_weapons`), and a
  drawn weapon cannot have one yet (`invalid_weapon_profile`).

A skill's optional `mastery` (`{ "families": ["balanced_sword"], "direct": 40, "effective": 60 }`)
asks that rank of the wielded weapon's family, besides knowing the skill. `families`, if
any, are the only families it can be used with (`missing_reference` for an unknown one).
It needs weapon proficiency in the world, a required capability, and, with `families`, a
weapon of one of them that provides one of its required capabilities; the rest may come
from other worn pieces (`invalid_skill_mastery`). Everything here
is optional and absent by default, and worlds without it are unchanged.

### Drawn weapons

A worn piece with a `ranged` block is drawn and loosed in a real-time fight
([combat.md](combat.md#drawn-weapons-and-projectiles)); a world without
`realtime` cannot have one (`invalid_ranged`), and drawn pieces must share a
slot with each other and with pieces that change the basic attack
(`competing_weapons`).

```json
"equipment": {
  "slots": ["hands"],
  "ranged": {
    "draw": 8, "min_draw": 2,
    "power": 200, "min_power": 50,
    "channel": "physical", "impact": 1,
    "recovery": 3, "flight": 20
  }
}
```

| Field | Meaning |
| --- | --- |
| `draw` | Steps of drawing to a full draw, 1 to 10,000, at speed 100 |
| `min_draw` | Steps of drawing before a shot can be loosed, 1 to `draw`, at speed 100 |
| `power`, `min_power` | Power of a full and of the shortest draw, within skill power's bounds; those between scale evenly, rounded down |
| `channel` | The hit's channel; default physical |
| `impact` | Impact of a full draw's hit, 0 to 100; a partial draw's has none |
| `recovery` | Steps committed after loosing, 1 to 10,000, at speed 100 |
| `flight` | Steps a shot stays live, 1 to 10,000; speed does not change it |

`realtime.swap` is the steps, 0 to 10,000 at speed 100, a player stays committed
after changing what they wear during a fight (`Intent::Equip`). Absent or 0, gear
cannot be changed during one.

A combat profile's `inert: true` makes a fighter that never acts in real time
and cannot be interrupted, as a practice target: it has no skills, guard or
reaction and is nobody's ally (`invalid_inert`). A host keeps its figure still.
On a turn-based timeline it takes its turns as usual.

### Weapon handling and timed defence

Five optional fields of `realtime` and two of a skill tell light and heavy
attacks apart and add a timed parry, a timed dodge and interruption. All are
absent by default and not serialized when absent, so a world without them
plays, and hashes its rules revision, exactly as before. See
[Weapon handling and timed defence](combat.md#weapon-handling-and-timed-defence)
for how a reported contact meets each of them.

```json
"realtime": {
  "...": "the fields above",
  "stagger": 5,
  "guard_poise": 1,
  "parry": { "window": 1, "recovery": 4 },
  "dodge": { "window": 2, "recovery": 3 }
},
"skills": [
  { "id": "jab", "power": 70, "time": 60, "impact": 1, "...": "..." },
  { "id": "cleave", "power": 220, "time": 160, "impact": 2, "poise": 1, "...": "..." }
]
```

- **Light and heavy** come from what a skill already has: `power` for the
  hit and `time` for its wind-up, active window and recovery, all scaled
  together. A skill's `impact` (0–100, default 0) is how hard its landed hit
  is to stand through; its `poise` (0–100, default 0) is the impact it
  stands through itself while winding up and striking (limited hyperarmor:
  it still takes the damage). Basic attacks have neither. Outside the
  bounds is `invalid_impact`.
- `stagger` (0–10,000 steps, default 0): how long an interrupted fighter can
  do nothing. A hit whose impact is greater than the target's poise
  interrupts it, and a parry interrupts the attacker. A world with a parry or
  any skill with impact needs 1 or more (`missing_stagger`).
- `guard_poise` (0–100, default 0): the poise of a raised guard. A hit of
  greater impact breaks it, after the guard has stopped its share of the
  damage.
- `parry` and `dodge` (each absent by default, so nobody can): a timed
  defence that protects for `window` steps from the step it begins, then
  commits the fighter for `recovery` steps without protection (each 1–10,000;
  `invalid_timed_defense`, as are a stagger or guard poise outside their
  bounds). A parry's window deflects a blow and staggers its attacker; a
  dodge's lets it find nothing. The player uses them with `parry` and
  `dodge`; engine-controlled fighters by their profile's `reaction`.

### Named companions

A character becomes a named companion with a `companion` block. It needs a
combat profile with `"ally": true` (`companion_not_ally`), in a world whose
combat block has `realtime` (`companion_without_realtime`); it neither moves
on a schedule nor leads an army (`companion_moves`), and is placed at exactly
one location, where it can first be recruited (`companion_placement`).

```json
{
  "id": "oake",
  "name": "Brother Oake",
  "description": "…",
  "dialogue": "oake",
  "combat": {
    "stats": { "hp": 36, "patk": 7, "pdef": 8, "satk": 0, "sdef": 5, "speed": 90 },
    "xp": 0,
    "skills": ["shield_bash"],
    "resources": { "mp": false, "rage": true },
    "ally": true,
    "guard_hold": 2
  },
  "companion": { "caution": 40 }
}
```

- `caution` (1–100, absent by default; `invalid_caution` outside it): at or
  below this percent of maximum HP the companion fights warily, whatever its
  order, striking only at foes whose attack is aimed at it.

A dialogue choice's `join_party` effect brings a companion who is here into
the party; one already in it refuses the whole choice. With `summon: true`
(false by default) the companion need not be here: it comes to the player
from wherever it is, as when the story says it travelled on ahead. Only
its place is waived; its `requires` must still hold. `leave_party` leaves
a companion of the party where the player stands; a choice's `relocate` can
then send it to a named place, which becomes where it parted (see
[Present facts](#present-facts)). Both name a companion
(`not_a_companion`, `missing_reference`), and only dialogue choices may use
them: an event or start option that does is `invalid_effect`. The `companion`
condition holds while one travels in the party, so a recruiting choice is
usually gated on it with `not`, and a parting choice on it:

```json
{
  "text": "Mara sent me. Ride with me to the ford.",
  "next": "joined",
  "requires": {
    "kind": "all",
    "of": [
      { "kind": "flag", "flag": "vouched" },
      { "kind": "not", "condition": { "kind": "companion", "character": "wren" } }
    ]
  },
  "effects": [{ "kind": "join_party", "character": "wren" }]
}
```

The companion's numbers, skills, `targeting` and `guard_hold` are its combat
profile's. Its HP, MP and Rage, where it stays once parted, and its standing
tactical order are saved state that only play changes. See
[Named companions and tactical orders](combat.md#named-companions-and-tactical-orders)
for the party's rules, real-time joins, orders and their limits, and
`examples/hollow-ford` for a world that uses them.

### Critical hits

A skill's `crit`, the combat block's `player_basic_crit` and a profile's
`basic_crit` let a landed hit deal more damage:

```json
"crit": { "chance_percent": 25, "multiplier_percent": 150 }
```

The chance is 1–100% and the multiplier 101–1,000% of a normal hit, applied
inside the damage formula before its single rounding. A world that authors any
crit keeps a seeded `combat` stream in its saved state (SplitMix64, versioned),
and a world with characters who move keeps a separate `world` stream, as a
world whose economy or battles draw keeps its own and a world with a road
whose time varies keeps a `travel` stream; each starts from the seed mixed
with its own constant, so draws in one never shift another. A world with neither keeps no random state and plays exactly as it
did. A draw happens only
when an action with a crit resolves, so a refused command never consumes one,
and the same seed and commands always replay identically. Clients choose the
seed (the CLI takes `--seed`, else uses the clock, and prints it).

A location with `"safe": true` lets the player `rest` outside encounters,
restoring HP and MP; it needs the combat block.

`attack` and `hurt` each require at least one template; they narrate basic
attacks, while skills use their own `text`. They allow
`{attacker}`, `{target}`, `{damage}`. The `victory` template allows `{target}`;
`death` is plain text. Example:

```json
"{attacker}一剑刺向{target}，造成{damage}点伤害。"
```

Placeholders use exact ASCII keys even for non-English text. Unknown or
unbalanced placeholders are validation errors; brace escaping is not supported
in templates yet. Plain prose fields are not interpolated. Substitution is
single-pass: a name containing `{damage}` remains a literal name.

The engine currently selects combat prose variants from the current
`state.turn % variant_count` value using the turn before the attack. Failed
commands do not advance `state.turn`, and presentation-only inspection commands
(`look`, inventory, status and quests) also do not advance it. Other successful
gameplay commands may therefore affect which variant a later attack selects.
Variant selection uses no randomness.

This remains a current implementation detail, not a content contract authors
should depend on. A later combat implementation may keep deterministic selection
while keying variants to a more local gameplay/narrative sequence (for example an
encounter-local attack sequence) if stronger semantic independence is useful.

## Troops and battles

The optional `troops` block in `world.json` (it needs `combat`) gives the
player soldiers; the optional `battle` block (it needs `troops`) lets them
fight authored armies.

```json
"troops": {
  "classes": [
    { "id": "foot", "name": "Foot" },
    { "id": "archers", "name": "Archers", "ranged": true },
    { "id": "riders", "name": "Riders", "mounted": true }
  ],
  "lines": [
    {
      "id": "levy",
      "class": "foot",
      "levels": [
        { "xp": 0, "name": "Levy", "wage": 1, "stats": { "hp": 20, "patk": 6, "pdef": 4, "satk": 0, "sdef": 2, "speed": 100 } },
        { "xp": 6, "stats": { "hp": 22, "patk": 7, "pdef": 5, "satk": 0, "sdef": 2, "speed": 100 } },
        { "xp": 10, "name": "Spearman", "wage": 2, "stats": { "hp": 26, "patk": 9, "pdef": 6, "satk": 0, "sdef": 2, "speed": 100 } }
      ],
      "upgrades": [{ "to": "bowmen", "cost": 20 }, { "to": "riders", "cost": 40 }]
    }
  ],
  "limit": 30,
  "wounded_percent": 50,
  "upkeep": { "schedule": { "at": 1440, "every": 1440 }, "recover_percent": 50, "desert_percent": 20 }
}
```

- **Classes** are the world's own: ranged troops shoot from behind the
  line, mounted ones can flank; a class is one, the other or neither
  (`invalid_class`).
- **Lines** are ladders of levels. Each level sets stats and the XP each
  soldier needs to rise into it; only the first needs none, and it must be
  named (`invalid_line`). A level may rename the soldier or change the wage,
  and otherwise keeps the previous level's. `channel` (physical by default)
  is the line's attack channel. `upgrades` are branches a last-level soldier
  can take into another line's first level, for a `cost` in currency each.
- **Squads.** The roster keeps one squad per line and level, whose soldiers
  share an XP pool. A squad whose share (the pool divided by its healthy and
  wounded soldiers) covers the next level rises together, paying for it and
  carrying the rest. A soldier who leaves (upgraded, killed, deserting) takes
  their share. `upgrade <line> <to> [n]` turns last-level soldiers into a
  branch, each carrying its share.
- **The roster limit** counts healthy and wounded soldiers, not the player
  (1 to 10,000, `invalid_limit`).
- **Upkeep** (needs world time) pays every soldier's wage at once on its
  schedule, or, when the money does not cover it, pays nothing and loses
  `desert_percent` of each squad (at least one, the healthy first). This
  desertion is legacy behaviour, kept as it was for upkeep payroll; with
  monthly payroll upkeep pays no wages and only mends. Then
  `recover_percent` of each squad's wounded mend, rounded up. Resting at a
  safe place mends them all. Wages without upkeep draw a warning
  (`unused_wages`).
- **Paying wages.** Wages are all or nothing: from the
  [bank](#banking) first, where the world has one, then from carried
  currency. When both together fall short, nothing is paid and
  `WagesUnpaid` reports the bill and what was there; on upkeep payroll the
  legacy desertions follow. There is no partial pay and no arrears.
- **Monthly payroll** moves wages from the upkeep schedule to each
  Gregorian month end:

  ```json
  "payroll": { "kind": "monthly" }
  ```

  It is a cadence alone, with no other fields. Monthly payroll needs a
  calendar (`calendar_disabled`) and no `upkeep` block. Where there is
  one, upkeep only mends the wounded on its own schedule and never charges
  wages, so a nonzero `upkeep.desert_percent` beside monthly payroll is
  never used and draws a warning (`unused_percent`).
  Unpaid monthly wages stop at `WagesUnpaid`: nobody leaves. That is
  deliberate until persistent morale arrives, which will weigh missed
  wages with provisions, victories and defeats, and decide desertion on
  the party's daily upkeep.
  The bill is the roster standing at the settlement, each soldier's wage
  at their current level, with no proration: a soldier recruited the last
  evening of a month costs a whole month, one lost before the month end
  costs nothing, and one recruited at the new month's midnight is first
  paid a month later. Interest is credited before wages, so it can help
  pay them. Recruiting prices and upgrade costs are paid at once, as
  before. Without `payroll`, or with `{ "kind": "upkeep" }`, wages fall due
  on the upkeep schedule exactly as before.

A location may offer recruits, each line from a pool that starts full and
refills on a schedule (needs world time):

```json
"recruits": {
  "troops": [{ "line": "levy", "price": 10, "size": 8 }],
  "refill": { "schedule": { "at": 1440, "every": 1440 }, "amount": 2 }
}
```

`recruit <line> [n]` takes level-1 soldiers from the pool for their price,
within the roster limit.

```json
"battle": {
  "frontage": 12,
  "rounds": 8,
  "roll": [90, 110],
  "matchups": { "riders": { "archers": 150 }, "foot": { "riders": 120 } },
  "morale": { "factor": 150, "floor": 50, "rout": 30 },
  "hold_percent": 60,
  "flank_percent": 130,
  "pursuit_class": "riders",
  "player_xp_percent": 30
}
```

A character may lead an army instead of fighting alone (`invalid_army`):

```json
"army": {
  "troops": [{ "line": "outlaws", "count": 8 }, { "line": "outlaws", "level": 2, "count": 2 }],
  "xp": 60,
  "loot": [{ "item": "eels", "quantity": 4 }],
  "repeatable": true
}
```

An army with a `joins` condition is an ally instead: it is never engaged,
and it joins the player's side in any battle fought where it is present
while the condition holds. Its XP, loot and repeatability do nothing
(`unused_reward`).

`engage <army>` starts a battle, which holds the player's HP and MP until it
ends. Side 0 is the player (one head, with effective stats), the roster's
healthy squads (lines as authored, levels from the highest) and any allies;
side 1 is the army. Each round the player orders `charge`, `hold`, `flank`
(with riders) or `retreat`, or `autoresolve` charges to the end; the enemy
always charges. A round, computed from the counts at its start for both
sides at once:

1. **Who fights.** `frontage` melee heads per side, filled in order; every
   ranged head shoots. On `flank`, mounted troops leave the line to attack
   the enemy's archers, if any stand.
2. **Targets.** The enemy's melee units, or its archers once no melee stands
   (or its archers, for flankers). A unit's fighting count is split across
   them by their counts, floors first, then one each to the largest
   remainders.
3. **Damage.** Count × the personal damage formula at power 100 in the
   attacker's channel, × the matchup (100 when absent) × the side's morale
   modifier (`floor` + (100 − `floor`) × morale ÷ 100) × the side's roll
   (one draw per round from the `battle` random stream) × `hold_percent` on
   melee hits while either side holds × `flank_percent` for flankers × 200%
   for the pursuit class in a pursuit, all ÷ 100⁶, rounded down once.
4. **Losses.** Damage carries over within a stack until it makes up a
   soldier's HP. The player loses HP and at 0 is knocked out, never killed.
5. **Morale** (from 100) falls by losses × `factor` ÷ the side's starting
   size, the remainder carried; a side below `rout` breaks.
6. **End.** A side that broke or has nobody standing loses, and the winner
   takes a pursuit round in which the loser deals nothing; both at once is a
   draw. After `rounds` rounds the weaker side (count × HP × attack, scaled
   by morale) withdraws, the player's side on a tie. A retreat gives the
   enemy a pursuit and the battle.

Afterwards `wounded_percent` of the player side's losses are wounded, the
rest killed, and the player is back to exploring on at least 1 HP. A victory
gives the player `player_xp_percent` of the army's XP and shares the rest
among the squads still standing by their healthy count, promotes them,
grants the loot, and records a non-repeatable army as defeated.
`python3 -m scripts.combat_sim battle <world> --army ID [--roster
line:level:count] [--ally ID] [--orders ...] --seed N` runs the same rule
offline.

## Validation feedback

`WorldSpec::diagnostics()` returns all detected content problems as serializable
`Diagnostic { severity, entity_id, code, message }` values in stable traversal
order. `validate()` returns `SpecError::Validation` with those diagnostics if
any are errors. `load()` validates before returning a playable world. File I/O
and JSON syntax/type errors retain the file path and underlying error.

Checks include version, IDs, references (in every leaf of a condition tree),
non-empty `all`/`any`, counted items in item conditions and `take_items`,
dialogue links/effects, declared flags,
the player character, quest givers and targets, combat content in worlds
without combat (`combat_disabled`), level rules, stat, power and share bounds,
skill references, usable and affordable skills, resource bounds
(`invalid_resources`), costs in one form (`conflicting_costs`), costs in a
resource the character does not use (`inactive_resource`), loot quantities, fighter
placement, template placeholders, evidence that can be discovered, phases
that can be entered, quest prerequisite cycles, main quests waiting on side
quests, and factions, diplomacy pairs and standing tracks with their scopes,
bounds and thresholds. `load()` reports a package whose
`format_version` is not 20 as `SpecError::UnsupportedFormat` before parsing it.
Checks do not yet analyze graph reachability, condition satisfiability,
never-set flags, narrative quality, or battle/quest solvability. Passing validation
means the engine can interpret the data, not that every route is winnable.


## Present facts

Present facts use the same tagged JSON conditions and ordered, atomic effect
lists as story rules. These are the first parts of M5c quest closure, M5d unique
character state, M6e control and M6f history; they add no agent simulation.

| Surface | JSON shape |
| --- | --- |
| Station effect | `{"kind":"relocate","character":"clerk","to":"refuge"}` |
| Departure effect | `{"kind":"depart","character":"clerk","reason":"exiled"}` |
| Departure condition | `{"kind":"departed","character":"clerk"}` |
| Chronicle effect | `{"kind":"record","entry":"transfer"}` |
| Chronicle condition | `{"kind":"elapsed","entry":"transfer","minutes":2880}` |
| Control effect | `{"kind":"set_control","location":"ford","faction":"council"}` |
| Control condition | `{"kind":"controls","location":"ford","faction":"council"}` |

A location may author `"controller":"council"`, referencing a faction. There
is at most one controller per location, with no implied income, hostility,
garrison or restriction on entering ground. `set_control` replaces that fact;
setting its current value does nothing.

`world.chronicle` is an optional list of entries:

```json
"chronicle": [
  { "id": "transfer", "text": "The council took the ford." },
  { "id": "exile", "text": "The clerk left.",
    "known_when": { "kind": "flag", "flag": "heard_news" } }
]
```

`text` is prose, with overlay key `world.chronicle.<id>.text`. Entries need a
clock. `record` keeps the first minute, in effect order at equal minutes;
recording again is an infallible no-op. `elapsed.minutes` defaults to zero
("recorded") and is bounded by `WORLD_TIME_BOUND`. It never resets a deadline.
`Engine::chronicle()` returns `(entry, minute)` pairs in recorded order, filtered
by `known_when`. Recording emits no player-facing event: hidden history must
not leak through the event stream. The CLI's `chronicle` command and Chronicle
menu show this same query in both line and raw-key modes.

Departure reasons are exactly `dead`, `exiled`, `left`, `destroyed`. The first
reason and minute are kept, including minute zero in a world without a clock.
Departure is permanent; another departure does nothing, and relocation refuses
if the character has departed. A failed scheduled occurrence skips its whole
effect list, as for existing fallible effects. A departed character cannot be
talked to, examined, engaged, traded with or used as a quest giver.

`Engine::character_location()` and every presence rule use this order:
**departed → in party → parted location → relocated station → mover whereabouts
→ authored placement**. Conditions still decide visibility, and defeated
characters remain unavailable as before. Validation rejects station/departure
effects targeting the player, movers or characters not authored at exactly one
place, and departures of companions (`invalid_present_target`). Active
schedules and shared placements are not overridden. A companion may be
relocated only by a dialogue choice and only while out of the party: her new
place replaces where she parted (or, before she is first recruited, is her
station until she joins). In the party the effect refuses the whole choice
(`AlreadyInParty`); a choice that joins her and then relocates her with no
`leave_party` between is `relocate_in_party`, and an event that relocates a
companion is `invalid_effect`. A save's station must be a place some authored `relocate` sends
that character to. Legacy noncombat shared
placements remain supported: the authored fallback resolves to the player's
place when listed there, otherwise the first authored place. Unique Present
targets never use that compatibility tie-break. Relocated arrivals append by ID
after the existing placement/mover/companion display order.

A quest may pair these optional fields:

```json
"void_when": { "kind": "departed", "character": "clerk" },
"void_reason": "The witness was exiled; testimony is no longer possible."
```

Both must occur together, with a nonempty reason (`invalid_void_reason`). The
reason is prose under `quests.<id>.void_reason`. Once `void_when` holds an
Available, Active or Ready quest becomes `closed`; Completed and Closed are
terminal. Closure runs to a fixed point in quest order, reports `QuestClosed`
once, and refuses acceptance, progress and completion thereafter. The journal
keeps the closed quest and its reason. A completed quest is not retroactively
closed. Any ordinary condition is allowed, including `time_of_day` and `not`.

All four new effects are allowed in scheduled events. Evidence, phases, quests
and party effects remain forbidden (`invalid_effect`). The exhaustive production
match and the effect-classification test require every new variant to be
classified. Start answers do not admit the new effects.

### Time cuts and saves

Every time producer uses the same minute evolution: settle after each scheduled
occurrence in existing tie order, then after each minute, even an empty one.
This catches fleeting closure, outcome and breakthrough conditions during long
Wait, Rest, travel and Timed commands. No monotonicity restriction is imposed
on `void_when`. Scheduled rules read the same state in every cut. Rest restores
before time passes and travel arrives before time passes, as before; comparisons
must start with the same non-time action and location. Wait explicitly ends a
conversation, whereas PassTime may keep one: their explicit action semantics
still differ.

`GameState.turn` counts elapsed minutes for a command advancing world time,
and one for other successful state-changing commands; panels count zero. This
makes the counter independent of time batching too. Format **20** replaces 19
because the old counter and long-span settling behavior could otherwise load
unchanged packages/saves and behave differently without a revision mismatch.
The optional fields alone would not require a version bump.

New save fields (empty collections omitted) are `stations` (character → location),
`departed` (character → `{reason, minute}`), `chronicle` (ordered
`[{entry, minute}]`) and `control` (location → faction). Load checks references,
target restrictions, minutes between the authored start and now, chronological order, unique chronicle
entries, initial control coverage, no departed character in a fight, and quest
terminal-state consistency. A Closed quest must author closure; a nonterminal
quest cannot load while its closure condition holds. Historical conditions need
not still hold: a time window can have passed. As with other historical save
checks this is an invariant check, not replay-based authentication. Rules
revision hashing covers every new ID, condition and effect; entry text and
closure reason remain translatable prose.

`examples/turning-ford` exercises control → dated history → a two-day delayed
relocation, exile and standing change → quest closure and another conclusion.
Its tests compare cuts byte for byte (including the counter), exercise fleeting
conditions and chained elapsed rules, and save/reload halfway through the delay.

### Host actor locations and Chronicle dates

`Engine::character_location(id)` is a public host query, independent of knowledge
and visibility. Enumerate `engine.world().characters` for actor IDs; read
`engine.state().player.location` for the player. Resolution is departure → no place,
active companion → player's place, parted companion → parting place, explicit
station → relocated place, scheduled whereabouts → moving place, then static
placement (prefer the player's location if listed in more than one place).
Unknown and unplaced IDs also return `None`; `engine.state().departed` distinguishes
irreversible departure and exposes its reason and original minute. A hidden actor
may still have a location; the host controls what it displays.

`Engine::chronicle()` returns readable entries with their original recorded minute,
in first-recorded order. A `known_when` condition becoming true later reveals the
entry without redating it, including after save/reload.
