//! BT25-065 Monodramon（モノドラモン） — Digimon / Black / Lv.3 / DP 4000 / play 3 / Rookie / Vaccine /
//!   [Mini Dragon]/[Iliad]/[TS].
//! Digivolve: Black Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [All Turns] When this Digimon suspends, ＜Draw 1＞.
//!   [Your Turn] When this Digimon attacks a player, lose 2 memory.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

/// `[All Turns]` "when this Digimon suspends, ＜Draw 1＞" — every suspend, mandatory.
fn on_self_suspend_draw(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// `[Your Turn]` "when this Digimon attacks a player, lose 2 memory" (declared-target keyed).
fn on_attack_player_lose_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Player,
            ..
        }
    ) {
        return Ok(Outcome::Nothing); // an attack on a Digimon never fires this
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-065",
    name: "モノドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MINI_DRAGON,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon suspends, ＜Draw 1＞.",
                "【お互いのターン】このデジモンがレストしたとき、≪1ドロー≫。",
                "【雙方回合】此數碼寶貝休息時，《1抽》。",
                "【双方的回合】当此数码宝贝转换为休息状态时，《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon attacks a player, lose 2 memory.",
                "【自分のターン】このデジモンがプレイヤーにアタックしたとき、メモリー-2。",
                "【我方回合】此數碼寶貝攻擊玩家時，記憶體-2。",
                "【我方的回合】当此数码宝贝攻击玩家时，内存值-2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_suspend_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_attack_player_lose_memory(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big security Digimon so the security battle doesn't win the game for the attacker.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] helper Option that suspends iid 1 (a real `Event::Suspended` broadcast by effect).
    static SUS: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // Attacking the player: the declaration suspend draws 1 AND the player-target box loses 2.
    #[test]
    fn attack_on_player_draws_one_and_loses_two_memory() {
        let reg = Registry::new(vec![&CARD, &FILL, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-065"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-BIG".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ on the declaration suspend"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "lost 2 memory for attacking the player"
        );
    }

    // Attacking a DIGIMON: the suspend still draws, but no memory is lost.
    #[test]
    fn attack_on_digimon_draws_but_keeps_memory() {
        let reg = Registry::new(vec![&CARD, &FILL, &SMALL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-065"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-SMALL"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ on the declaration suspend"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6,
            "no memory loss on a Digimon attack"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "4000 DP wins the battle vs 1000"
        );
    }

    // An EFFECT suspend also draws ([All Turns], any suspend cause), with no memory loss.
    #[test]
    fn effect_suspend_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL, &SUS]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-065"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].hand = vec!["T-SUS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let m = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(m.is_some_and(|i| i.suspended), "suspended by the effect");
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞ fired");
        assert_eq!(crate::memory_from(c, 0), 6, "no attack, no memory loss");
    }

    // Static shape: OR digivolve lines + inherited [All Turns] +1000 DP while buried.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );

        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-065", "T-FILL"], false));
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "[All Turns] +1000"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "on either turn"
        );
    }
}
