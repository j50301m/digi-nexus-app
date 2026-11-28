//! BT8-035 Candlemon（キャンドモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Flame], Data.
//! Digivolve: Yellow/Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play another purple Digimon, gain 1 memory.
//! Security: (none)
//!
//! References: §2-2, §8-1-2-1.

use crate::cards::prelude::*;

fn inherited_on_purple_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        if *iid == me {
            return false; // "ANOTHER … Digimon" — never the carrier's own play
        }
        // "another PURPLE Digimon" — read the just-played instance's top card colour (§2-2).
        let is_purple =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Purple));
        if !is_purple {
            return false;
        }
        true
    })
}

fn inherited_on_purple_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-035",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // oracle: "YellowPurple 0 from Lv.2" — a Lv.2 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play another purple Digimon, gain 1 memory.",
            "【自分のターン】[ターンに1回]他の紫の自分のデジモンが登場したとき、メモリー+1。",
            "【我方回合】［每回合1次］我方其他紫色數碼寶貝登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的其它紫色数码宝贝登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                inherited_on_purple_played_trigger,
            )),
            run: |ctx| inherited_on_purple_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier sitting OVER Candlemon (so its inherited box is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A purple Digimon to play (the trigger).
    static PURPLE: CardDef = CardDef {
        number: "T-PURP",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0), // cost 0 keeps memory on p0's side (no turn pass)
        ..CardDef::EMPTY
    };
    // A NON-purple Digimon — must NOT fire the inherited box.
    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // Playing another PURPLE Digimon on your turn gains 1 memory (the inherited box, once per turn).
    #[test]
    fn another_purple_play_gains_memory_once() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PURPLE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-035", "T-CARRY"])); // Candlemon under the carrier
        g.players[0].hand = vec!["T-PURP".into(), "T-PURP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            5 + 1,
            "gained 1 memory on the purple play"
        );
        // A SECOND purple play this turn does not gain again ([Once Per Turn]).
        let g2 = e.committed().clone();
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e2.committed().memory,
            6,
            "the OPT was already spent this turn"
        );
    }

    // Playing a NON-purple Digimon does not fire the box.
    #[test]
    fn non_purple_play_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &YELLOW]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-035", "T-CARRY"]));
        g.players[0].hand = vec!["T-YEL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            5,
            "a yellow play does not gain memory"
        );
    }

    // An aura that makes every friendly card ALSO purple on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static PURPLE_AURA: CardDef = CardDef {
        number: "T-AURA-P",
        name: "Purple Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Purple)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "another purple Digimon" is judged by the played card's CURRENT
    // colour. A printed-yellow Digimon the board makes purple IS a purple Digimon — the memory
    // fires. (The printed read answered "yellow" and gained nothing.)
    #[test]
    fn playing_a_digimon_that_is_purple_only_by_board_effect_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &YELLOW, &PURPLE_AURA]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-035", "T-CARRY"]));
        g.players[0].battle.push(inst(2, &["T-AURA-P"]));
        g.players[0].hand = vec!["T-YEL".into()]; // printed YELLOW
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            6,
            "the played Digimon is purple NOW, so the inherited box gained 1 memory"
        );
    }
}
