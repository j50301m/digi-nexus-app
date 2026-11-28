//! BT7-086 Tommy Himi（氷見友樹） — Blue Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [On Play] Trash 3 digivolution cards from the bottom of 1 of your opponent's Digimon.
//! Inherited: [When Attacking][Once Per Turn] Until the end of your opponent's next turn, 1 of your
//!            opponent's Digimon with no digivolution cards can't attack or block.
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1655, Q1656, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_086::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt7_086::TRASH_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → nothing to trash
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: target,
        count: Declared::Fixed(3),
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: lock 1 opponent Digimon with no digivolution cards
/// out of attacking/blocking until the end of the opponent's next turn.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &RESTRICT_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no eligible target → the OPT key is not spent
    };
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Block,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-086",
    name: "氷見友樹",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trash 3 digivolution cards from the bottom of 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体の進化元を、下から3枚破棄する。",
                "【登場時】從最下面廢除對方1隻數碼寶貝的進化元卡3張。",
                "【登场时】丢弃对方1只数码宝贝进化源最下方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Until the end of your opponent's next turn, 1 of your opponent's Digimon with no digivolution cards can't attack or block.",
                "【アタック時】［ターンに1回］次の相手のターン終了時まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。",
                "【攻擊時】［每回合1次］在下一個對方回合結束前，對方1隻沒有進化元的數碼寶貝不能攻擊和格擋。",
                "【攻击时】[每回合1次]直到下个对方的回合结束时为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        // Inherited [When Attacking][Once Per Turn] (Q1655: fires while buried under a Digimon).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier Digimon to bury Tommy under (for the inherited [When Attacking] box).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 3 of an opponent Digimon's BOTTOM digivolution cards (keeps the top).
    #[test]
    fn on_play_trashes_three_bottom_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &FOE, &UNDER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT7-086".into()];
        // Opponent Digimon: top FOE + 3 under-cards (UNDER×3) → trash all 3, keep FOE.
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-UND", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FOE".to_string()],
            "3 bottom digivolution cards trashed, top kept"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-UND").count(),
            3
        );
    }

    // Inherited [When Attacking]: a buried Tommy locks an opponent Digimon with NO digivolution
    // cards out of attacking AND blocking (until the end of the opponent's next turn).
    #[test]
    fn inherited_when_attacking_restricts_bare_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &UNDER]);
        let mut g = Game::new();
        g.turn = 0; // your turn: your Digimon attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        // p0: a Digimon (CARRIER top) with Tommy buried under it (the inherited box source).
        g.players[0].battle.push(inst(1, &["BT7-086", "T-CAR"]));
        // p1: iid 10 = bare Digimon (no under-cards) → eligible; iid 11 = has an under-card → not.
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-UND", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only the bare opponent Digimon (iid 10) is a candidate.
                    assert_eq!(
                        options,
                        vec![10],
                        "only the no-digivolution-card opponent is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the chosen opponent can't attack"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10).contains(&Modifier::Restrict(Restriction::Block)),
            "the chosen opponent can't block"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT7-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // [On Play] picks the opponent Digimon (iid 1) to trash its bottom digivolution cards.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&1)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-086")),
            "Tommy was played from security for free"
        );
    }
}
