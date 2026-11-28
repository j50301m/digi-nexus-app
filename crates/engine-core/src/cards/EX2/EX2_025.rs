//! EX2-025 Terriermon（テリアモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Vaccine
//! Traits: Beast
//! [Effect]
//!   [Your Turn][Once Per Turn] When you play a green Tamer, gain 1 memory.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gets
//!     +2000 DP for the turn.
//! [Security] (none)

use crate::cards::prelude::*;

fn play_green_tamer_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "When YOU play a green Tamer" + [Your Turn].
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        let is_green =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Green));
        if !is_green {
            return false;
        }
        true
    })
}

fn play_green_tamer(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited body: opponent Digimon becomes suspended on your turn → this carrier gets +2000 DP for
/// the turn.
fn inherited_opp_suspended_dp2000(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-025",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gets +2000 DP for the turn.",
                "【自分のターン】［ターンに1回］相手のデジモンがレストしたとき、このターンの間、このデジモンをDP+2000。",
                "【我方回合】［每回合1次］對方的數碼寶貝休息時，在這個回合，此數碼寶貝的DP值+2000。",
                "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，本回合中，此数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a green Tamer, gain 1 memory.",
                "【自分のターン】［ターンに1回］緑の自分のテイマーが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方綠色馴獸師登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的绿色驯兽师登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(play_green_tamer_trigger)),
                run: |ctx| play_green_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_suspended_dp2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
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
    // A green [Main] Option that suspends 1 opponent Digimon — drives the M-E suspend trigger.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn playing_green_tamer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-025"], false));
        g.players[0].hand = vec!["T-GTMR".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            6,
            "+1 memory from the green-Tamer-played box"
        );
    }

    #[test]
    fn playing_red_tamer_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-025"], false));
        g.players[0].hand = vec!["T-RTMR".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            5,
            "a red Tamer is not a green Tamer → no memory gain"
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

    // Regression: "when you play a green Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-red Tamer the board makes green IS a green Tamer — the memory fires. (The
    // printed read answered "red" and gained nothing.)
    #[test]
    fn playing_a_tamer_that_is_green_only_by_board_effect_gains_memory() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &GREEN_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-025"], false));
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

    #[test]
    fn inherited_buffs_carrier_on_opponent_suspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Terriermon as a digivolution card under a green HOST carrier (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["EX2-025", "T-HOST"], false));
        g.players[0].hand = vec!["T-SUSP".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            7000,
            "carrier 5000 + 2000 for the turn (opponent Digimon became suspended)"
        );
    }
}
