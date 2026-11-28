//! BT15-045 Palmon (X Antibody)（パルモンX抗体） — Digimon / Green / Lv.3 / DP 3000 / play 4 / digivolve Green 0
//!   from Lv.2 / Rookie / Data
//! Traits: Vegetation / X-Antibody
//! [Special Digivolution Condition] [Digivolve] [Palmon]: Cost 0
//! [Effect]
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.
//! [Inherited Effect]
//!   [Your Turn] [Once Per Turn] When one of your green Tamers is played, gain 1 memory.
//! [Security] (none)
//!
//! - traits: [Vegetation] + the [X Antibody] trait, canonical hyphen form "X-Antibody" (the name uses
//!   the space form, the TRAIT uses the hyphen).
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (same run): mandatory suspend of 1 opponent
//!   Digimon (none / all suspended → skipped).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_045::SUSPEND_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // §1-3-3: only an UNsuspended opponent Digimon can be suspended.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

/// Inherited `[Your Turn][Once Per Turn]`: when YOU play a GREEN Tamer, gain 1 memory.
fn inherited_green_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false; // "one of YOUR Tamers" + [Your Turn]
        }
        let is_green =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Green));
        if !is_green {
            return false;
        }
        true
    })
}

fn inherited_green_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-045",
    name: "パルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("パルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When one of your green Tamers is played, gain 1 memory.",
                "【自分のターン】［ターンに1回］緑の自分のテイマーが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方綠色馴獸師登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的绿色驯兽师登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    inherited_green_tamer_played_trigger,
                )),
                run: |ctx| inherited_green_tamer_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Greencarriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // The special digivolve line accepts a [Palmon]-named source for cost 0.
    #[test]
    fn special_digivolve_palmon_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("パルモン") && r.cost == 0)
        );
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
    }

    // [On Play]: suspend 1 opponent Digimon.
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-045".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended"
        );
    }

    static SRC2: CardDef = CardDef {
        number: "T-S2",
        name: "Src2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(0),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same suspend effect, fired by digivolving into Palmon (X Antibody).
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC2, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S2"], false));
        g.players[0].hand = vec!["BT15-045".into()];
        g.players[0].deck = vec!["T-S2".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended by [When Digivolving]"
        );
    }

    // Inherited [Your Turn][OPT]: playing your green Tamer gains 1 memory.
    #[test]
    fn inherited_green_tamer_played_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Palmon X as a digivolution card under a green Lv.4 carrier (so the inherited box is live).
        g.players[0]
            .battle
            .push(inst(1, &["BT15-045", "T-G4"], false));
        g.players[0].hand = vec!["T-GTMR".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            6,
            "+1 memory from the inherited green-Tamer-played box"
        );
    }

    // An aura that makes every friendly card ALSO green on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static GREEN_AURA: CardDef = CardDef {
        number: "T-AURA-G",
        name: "Green Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "one of your green Tamers is played" is judged by the played Tamer's
    // CURRENT colour. A printed-red Tamer the board makes green IS a green Tamer — the memory
    // fires. (The printed read answered "red" and gained nothing.)
    #[test]
    fn inherited_gains_memory_for_a_tamer_that_is_green_only_by_board_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTMR",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN4, &RED_TAMER, &GREEN_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-045", "T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-AURA-G"], false));
        g.players[0].hand = vec!["T-RTMR".into()]; // printed RED
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            6,
            "the played Tamer is green NOW ⇒ +1 memory"
        );
    }
}
