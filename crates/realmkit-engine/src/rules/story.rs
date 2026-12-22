//! Conversations, quests, story flags and the rewards they grant.

use super::*;

/// A choice as a conversation lists it, with the node it belongs to: the
/// current one, or a hub whose choices stand in for a back choice.
pub(crate) struct Listed<'a> {
    pub node: &'a Id,
    pub choice: &'a DialogueChoice,
    /// False for a choice shown with its blocked text while its condition fails.
    pub available: bool,
}

impl Listed<'_> {
    pub fn option(&self) -> DialogueOption {
        DialogueOption {
            text: self.choice.text.clone(),
            blocked: (!self.available)
                .then(|| self.choice.blocked_text.clone())
                .flatten(),
        }
    }
}

/// The dialogue `npc` speaks and its node `node`.
fn speaking<'a>(world: &'a WorldSpec, npc: &str, node: &str) -> (&'a Dialogue, &'a DialogueNode) {
    let dialogue = world
        .dialogue(world.character(npc).unwrap().dialogue.as_ref().unwrap())
        .unwrap();
    (
        dialogue,
        dialogue.nodes.iter().find(|n| n.id == node).unwrap(),
    )
}

/// Whether an ask-once choice has been taken.
fn taken(state: &GameState, dialogue: &Id, node: &Id, choice: &DialogueChoice) -> bool {
    choice.once
        && state.taken_choices.iter().any(|r| {
            r.dialogue == *dialogue && r.node == *node && Some(&r.choice) == choice.id.as_ref()
        })
}

/// Whether the choice can be offered now: its condition holds, it was not
/// asked once already, and no quest it accepts is locked.
fn open(
    world: &WorldSpec,
    state: &GameState,
    dialogue: &Id,
    node: &Id,
    choice: &DialogueChoice,
) -> bool {
    allowed(state, choice.requires.as_ref())
        && !taken(state, dialogue, node, choice)
        && !offers_locked_quest(world, state, choice)
}

/// The choices offered at `node`, in authored order. A choice whose condition
/// fails is listed as unavailable when it has blocked text. A back choice gives
/// way to what its hub lists when it is the node's only reply, so an answer
/// stands over the questions still to ask, and beside other replies once the
/// hub offers only leaving.
pub(crate) fn choices<'a>(
    world: &'a WorldSpec,
    state: &GameState,
    npc: &str,
    node: &str,
) -> Vec<Listed<'a>> {
    let (dialogue, here) = speaking(world, npc, node);
    let own = |node| own_choices(world, state, dialogue, node);
    let mut all = Vec::new();
    for reply in own(standing_in(world, state, dialogue, here)) {
        let at_hub = hub_of(dialogue, &reply).map(own);
        match at_hub.filter(|listed| listed.iter().all(|l| l.choice.next.is_none())) {
            Some(leaving) => all.extend(leaving),
            None => all.push(reply),
        }
    }
    all
}

/// The node whose choices `here` lists: itself, or, while the only reply is a
/// back choice, the hub that leads to. Hubs that only lead back to each other
/// list their own, so the player can still go between them.
fn standing_in<'a>(
    world: &WorldSpec,
    state: &GameState,
    dialogue: &'a Dialogue,
    here: &'a DialogueNode,
) -> &'a DialogueNode {
    let mut passed = vec![&here.id];
    let mut at = here;
    loop {
        let own = own_choices(world, state, dialogue, at);
        let [only_reply] = own.as_slice() else {
            return at;
        };
        let Some(hub) = hub_of(dialogue, only_reply) else {
            return at;
        };
        if passed.contains(&&hub.id) {
            return here;
        }
        passed.push(&hub.id);
        at = hub;
    }
}

/// The node an available back choice returns to.
fn hub_of<'a>(dialogue: &'a Dialogue, reply: &Listed) -> Option<&'a DialogueNode> {
    let next = reply.choice.next.as_ref()?;
    let goes_back = reply.available && reply.choice.back;
    dialogue.nodes.iter().find(|n| goes_back && n.id == *next)
}

/// The choices authored at `node` that show now, back choices as they are.
fn own_choices<'a>(
    world: &WorldSpec,
    state: &GameState,
    dialogue: &Dialogue,
    node: &'a DialogueNode,
) -> Vec<Listed<'a>> {
    let choices = node.choices.iter();
    choices
        .filter_map(|choice| listed(world, state, dialogue, node, choice))
        .collect()
}

/// `choice` as `node` lists it now; `None` while it is hidden.
fn listed<'a>(
    world: &WorldSpec,
    state: &GameState,
    dialogue: &Dialogue,
    node: &'a DialogueNode,
    choice: &'a DialogueChoice,
) -> Option<Listed<'a>> {
    let available = open(world, state, &dialogue.id, &node.id, choice);
    // Shown as unavailable: not taken, and refused only by its condition.
    let blocked = choice.blocked_text.is_some()
        && !allowed(state, choice.requires.as_ref())
        && !taken(state, &dialogue.id, &node.id, choice);
    (available || blocked).then_some(Listed {
        node: &node.id,
        choice,
        available,
    })
}

/// Whether taking the choice would be refused because a quest it accepts
/// is not yet open. Earlier effects in its list count: completing one quest
/// may open the next. Only choices accepting a gated quest are tried.
// ponytail: tries the effects on a copy of the state each time choices are
// listed; cache per node if worlds grow large.
fn offers_locked_quest(world: &WorldSpec, state: &GameState, choice: &DialogueChoice) -> bool {
    let gated = choice.effects.iter().any(|e| {
        matches!(e, Effect::AcceptQuest { quest } if world.quest(quest).unwrap().requires.is_some())
    });
    gated
        && matches!(
            apply(world, &mut state.clone(), &choice.effects, &mut Vec::new()),
            Err(EngineError::QuestLocked(_))
        )
}

pub(crate) fn dialogue(
    world: &WorldSpec,
    state: &mut GameState,
    npc: Id,
    node: Id,
    events: &mut Vec<Event>,
) {
    let visible = choices(world, state, &npc, &node);
    // Locked choices keep it open, so they can say why; moving on closes it.
    state.dialogue = if visible.is_empty() {
        None
    } else {
        Some(DialogueState {
            npc: npc.clone(),
            node: node.clone(),
        })
    };
    events.push(Event::Dialogue {
        npc,
        node,
        choices: visible.iter().map(Listed::option).collect(),
    });
    if state.dialogue.is_none() {
        events.push(Event::DialogueEnded);
    }
}

/// Equipment arrives as individual pieces in the pack; other items as counts.
pub(crate) fn grant_items(
    world: &WorldSpec,
    state: &mut GameState,
    stacks: &[ItemStack],
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    for stack in stacks {
        let wearable = world
            .item(&stack.item)
            .is_some_and(|i| i.equipment.is_some());
        if let (true, Some(combat)) = (wearable, state.combat.as_mut()) {
            gear::receive(combat, &stack.item, stack.quantity)?;
            events.push(Event::ItemReceived {
                item: stack.item.clone(),
                quantity: stack.quantity,
            });
            continue;
        }
        let count = state
            .player
            .inventory
            .entry(stack.item.clone())
            .or_default();
        *count = count
            .checked_add(stack.quantity)
            .ok_or(EngineError::NumericLimit)?;
        events.push(Event::ItemReceived {
            item: stack.item.clone(),
            quantity: stack.quantity,
        });
    }
    Ok(())
}

/// XP and levels belong to combat; a world without it grants none. Rewards
/// arrive only while exploring, so level-ups restore the exploring vitals.
pub(crate) fn grant_xp(
    world: &WorldSpec,
    state: &mut GameState,
    amount: u64,
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    let (Some(combat), Some(rules)) = (state.combat.as_mut(), world.combat()) else {
        return Ok(());
    };
    combat.xp = combat
        .xp
        .checked_add(amount)
        .ok_or(EngineError::NumericLimit)?;
    events.push(Event::ExperienceGranted { amount });
    while let Some(level) = rules.levels.get(combat.level) {
        if combat.xp < level.xp {
            break;
        }
        // Levelling up restores HP and MP fully, to the effective maxima.
        combat.level += 1;
        crate::character::restore(world, combat);
        events.push(Event::LevelUp {
            level: combat.level,
            mp_restored: combat.vitals.mp > 0,
        });
    }
    Ok(())
}

pub(crate) fn progress(state: &mut GameState, quest: &Id, events: &mut Vec<Event>) {
    if matches!(
        state.quests[quest],
        QuestStatus::Closed | QuestStatus::Completed
    ) {
        return;
    }
    state.quests.insert(quest.clone(), QuestStatus::Ready);
    events.push(Event::QuestProgressed {
        quest: quest.clone(),
    });
}

pub(crate) fn set_flag(
    world: &WorldSpec,
    state: &mut GameState,
    flag: &str,
    events: &mut Vec<Event>,
) {
    if !state.flags.insert(flag.into()) {
        return;
    }
    events.push(Event::StoryFlagSet { flag: flag.into() });
    for q in &world.quests {
        if matches!(&q.objective, QuestObjective::Flag { flag: f } if f == flag)
            && state.quests[&q.id] == QuestStatus::Active
        {
            progress(state, &q.id, events);
        }
    }
}

pub(crate) fn quest(
    world: &WorldSpec,
    state: &mut GameState,
    id: &str,
    complete: bool,
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    close_quests(world, state, events);
    let quest = world
        .quest(id)
        .ok_or_else(|| EngineError::UnknownQuest(id.into()))?;
    if !npc_here(world, state, &quest.giver) {
        return Err(EngineError::NotHere(quest.giver.clone()));
    }
    let required = if complete {
        QuestStatus::Ready
    } else {
        QuestStatus::Available
    };
    if state.quests[id] != required {
        return Err(EngineError::QuestState(id.into()));
    }
    if !complete && !allowed(state, quest.requires.as_ref()) {
        return Err(EngineError::QuestLocked(id.into()));
    }
    if complete {
        state.quests.insert(id.into(), QuestStatus::Completed);
        events.push(Event::QuestCompleted { quest: id.into() });
        grant_items(world, state, &quest.reward_items, events)?;
        for grant in &quest.reward_techniques {
            techniques::grant(world, state, grant, events)?;
        }
        grant_xp(world, state, quest.reward_xp, events)?;
        for flag in &quest.completion_flags {
            set_flag(world, state, flag, events);
        }
    } else {
        state.quests.insert(id.into(), QuestStatus::Active);
        events.push(Event::QuestAccepted { quest: id.into() });
        // The world remembers earlier kills and flags, so accepting late
        // cannot strand this quest.
        let done = match &quest.objective {
            QuestObjective::Defeat { character } => defeated(state, character),
            QuestObjective::Flag { flag } => state.flags.contains(flag),
        };
        if done {
            progress(state, &quest.id, events);
        }
    }
    Ok(())
}

/// Moves the story on to `phase`, passing any phases between; a phase
/// already reached changes nothing.
fn enter_phase(world: &WorldSpec, state: &mut GameState, phase: &str, events: &mut Vec<Event>) {
    let index = world.phase_index(phase).unwrap();
    if index < state.phases.len() {
        return;
    }
    let passed = world.world.phases[state.phases.len()..=index].iter();
    state.phases.extend(passed.map(|p| p.id.clone()));
    events.push(Event::PhaseEntered {
        phase: phase.into(),
    });
}

/// A scripted arrival at `to`, as `Enter` reports one: no road, no time.
/// The party stands wherever the player does, so it comes along; whether a
/// conversation goes on is the choice's to settle, by who is still here.
fn move_player(state: &mut GameState, to: &Id, events: &mut Vec<Event>) {
    if state.player.location == *to {
        return;
    }
    arrive(state, to, events);
    events.push(Event::LocationViewed {
        location: to.clone(),
    });
}

/// Puts `id` at `to` until something moves it again. A companion out of the
/// party stays there as where she parted, and one never recruited is
/// stationed there until she joins; one in the party goes where the player
/// goes, so cannot be sent anywhere.
fn relocate(state: &mut GameState, id: &Id, to: &Id) -> Result<(), EngineError> {
    if state.departed.contains_key(id) {
        return Err(EngineError::NotHere(id.clone()));
    }
    if party::in_party(state, id) {
        return Err(EngineError::AlreadyInParty(id.clone()));
    }
    match state.companions.get_mut(id) {
        Some(parted) => parted.parted_at = Some(to.clone()),
        None => {
            state.stations.insert(id.clone(), to.clone());
        }
    }
    Ok(())
}

/// Applies effects in authored order to the staged state. An error refuses
/// the whole command, so nothing they did is kept.
pub(crate) fn apply(
    world: &WorldSpec,
    state: &mut GameState,
    effects: &[Effect],
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    for effect in effects {
        match effect {
            Effect::Relocate { character, to } => {
                relocate(state, character, to)?;
                events.push(Event::CharacterRelocated {
                    character: character.clone(),
                    to: to.clone(),
                });
            }
            Effect::MovePlayer { to } => move_player(state, to, events),
            Effect::Depart { character, reason } => {
                if !state.departed.contains_key(character) {
                    state.departed.insert(
                        character.clone(),
                        Departure {
                            reason: *reason,
                            minute: state.time.unwrap_or(0),
                        },
                    );
                    events.push(Event::CharacterDeparted {
                        character: character.clone(),
                        reason: *reason,
                        minute: state.time.unwrap_or(0),
                    });
                }
            }
            Effect::Record { entry } => {
                if !state.chronicle.iter().any(|r| &r.entry == entry) {
                    state.chronicle.push(RecordedEntry {
                        entry: entry.clone(),
                        minute: state.time.unwrap_or(0),
                    });
                    // No event leaks history hidden by known_when.
                }
            }
            Effect::SetControl { location, faction } => {
                if state.control.get(location) != Some(faction) {
                    state.control.insert(location.clone(), faction.clone());
                    events.push(Event::ControlChanged {
                        location: location.clone(),
                        faction: faction.clone(),
                    });
                }
            }
            Effect::AcceptQuest { quest: id } => quest(world, state, id, false, events)?,
            Effect::CompleteQuest { quest: id } => quest(world, state, id, true, events)?,
            Effect::SetFlag { flag } => set_flag(world, state, flag, events),
            Effect::GrantTechnique(grant) => techniques::grant(world, state, grant, events)?,
            Effect::GrantItems { items } => grant_items(world, state, items, events)?,
            Effect::TakeItems { items } => take_items(state, items, events)?,
            Effect::GrantCurrency { amount } => economy::grant(state, *amount, events)?,
            Effect::PayCurrency { amount } => economy::pay(state, *amount, events)?,
            Effect::BuyWorkshop { workshop } => {
                economy::buy_workshop(world, state, workshop, events)?
            }
            Effect::SellWorkshop { workshop } => {
                economy::sell_workshop(world, state, workshop, events)?
            }
            Effect::RaiseProficiency { proficiency, ranks } => {
                proficiency::raise(world, state, *proficiency, *ranks, events)
            }
            Effect::EnterPhase { phase } => enter_phase(world, state, phase, events),
            Effect::ChangeStanding { track, faction, by } => {
                factions::change(world, state, track, faction.as_ref(), *by, events)?
            }
            Effect::DeclareWar { factions: pair } => factions::diplomacy(state, pair, true, events),
            Effect::MakePeace { factions: pair } => factions::diplomacy(state, pair, false, events),
            Effect::JoinParty { character, summon } => {
                party::join(world, state, character, *summon, events)?
            }
            Effect::LeaveParty { character } => party::leave(world, state, character, events)?,
            Effect::DiscoverEvidence { evidence } => {
                if state.evidence.insert(evidence.clone()) {
                    events.push(Event::EvidenceDiscovered {
                        evidence: evidence.clone(),
                    });
                }
            }
        }
    }
    Ok(())
}

/// Hands over counted items, all or nothing.
pub(crate) fn take_items(
    state: &mut GameState,
    stacks: &[ItemStack],
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    for stack in stacks {
        let held = state
            .player
            .inventory
            .get(&stack.item)
            .copied()
            .unwrap_or(0);
        let left = held
            .checked_sub(stack.quantity)
            .ok_or_else(|| EngineError::NotEnoughMaterials(stack.item.clone()))?;
        if left == 0 {
            state.player.inventory.remove(&stack.item);
        } else {
            state.player.inventory.insert(stack.item.clone(), left);
        }
        events.push(Event::ItemsSpent {
            item: stack.item.clone(),
            quantity: stack.quantity,
        });
    }
    Ok(())
}

pub(crate) fn talk(
    world: &WorldSpec,
    state: &mut GameState,
    id: Id,
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    if !npc_here(world, state, &id) {
        return Err(EngineError::NotHere(id));
    }
    let npc = world.character(&id).unwrap();
    let start = world
        .dialogue(npc.dialogue.as_ref().unwrap())
        .unwrap()
        .start
        .clone();
    dialogue(world, state, id, start, events);
    Ok(())
}

/// Takes a visible choice: its effect, then its next line, if the speaker is
/// still here to say it.
pub(crate) fn choose(
    world: &WorldSpec,
    state: &mut GameState,
    number: usize,
    events: &mut Vec<Event>,
) -> Result<(), EngineError> {
    let active = state.dialogue.clone().ok_or(EngineError::NoDialogue)?;
    if !npc_here(world, state, &active.npc) {
        return Err(EngineError::NotHere(active.npc));
    }
    let visible = choices(world, state, &active.npc, &active.node);
    let Listed {
        node,
        choice,
        available,
    } = number
        .checked_sub(1)
        .and_then(|i| visible.into_iter().nth(i))
        .ok_or(EngineError::InvalidChoice)?;
    if !available {
        return Err(EngineError::ChoiceBlocked(number));
    }
    if choice.once {
        let (dialogue, _) = speaking(world, &active.npc, node);
        state.taken_choices.insert(ChoiceRef {
            dialogue: dialogue.id.clone(),
            node: node.clone(),
            choice: choice.id.clone().unwrap(),
        });
    }
    apply(world, state, &choice.effects, events)?;
    // An effect can make the speaker unavailable; the conversation ends then.
    match &choice.next {
        Some(next) if npc_here(world, state, &active.npc) => {
            dialogue(world, state, active.npc, next.clone(), events)
        }
        _ => {
            state.dialogue = None;
            events.push(Event::DialogueEnded);
        }
    }
    Ok(())
}

/// The current interpretation of known evidence: the last whose `when`
/// holds, or none when the evidence is unknown or has no interpretations.
pub(crate) fn reading(world: &WorldSpec, state: &GameState, evidence: &str) -> Option<usize> {
    if !state.evidence.contains(evidence) {
        return None;
    }
    world
        .evidence(evidence)?
        .interpretations
        .iter()
        .rposition(|i| allowed(state, i.when.as_ref()))
}

/// The facts of evidence the player knows, by index: those whose `when`
/// holds, or none while the evidence is unknown.
pub(crate) fn facts(world: &WorldSpec, state: &GameState, evidence: &str) -> Vec<usize> {
    if !state.evidence.contains(evidence) {
        return Vec::new();
    }
    let facts = world.evidence(evidence).map_or(&[][..], |e| &e.facts);
    (0..facts.len())
        .filter(|i| allowed(state, facts[*i].when()))
        .collect()
}

/// What the player understands of one known evidence: its reading and facts.
pub(crate) struct Understanding<'w> {
    pub evidence: &'w Id,
    pub reading: Option<usize>,
    pub facts: Vec<usize>,
}

/// Each known evidence, in authored order, with its reading and facts.
pub(crate) fn readings<'w>(world: &'w WorldSpec, state: &GameState) -> Vec<Understanding<'w>> {
    world
        .world
        .evidence
        .iter()
        .filter(|e| state.evidence.contains(&e.id))
        .map(|e| Understanding {
            evidence: &e.id,
            reading: reading(world, state, &e.id),
            facts: facts(world, state, &e.id),
        })
        .collect()
}

pub(crate) fn journal(world: &WorldSpec, state: &GameState) -> Journal {
    let known = |q: &&Quest| {
        state.quests[&q.id] != QuestStatus::Available || allowed(state, q.requires.as_ref())
    };
    let main = world.quests.iter().filter(|q| q.main);
    let side = world.quests.iter().filter(|q| !q.main);
    Journal {
        phase: state.phases.last().cloned(),
        quests: main
            .chain(side)
            .filter(known)
            .map(|q| JournalQuest {
                quest: q.id.clone(),
                main: q.main,
                status: state.quests[&q.id],
            })
            .collect(),
        evidence: world
            .world
            .evidence
            .iter()
            .filter(|e| state.evidence.contains(&e.id))
            .map(|e| e.id.clone())
            .collect(),
        outcome: state.outcome.clone(),
    }
}
