//! BT11-025 Gaogamon（ガオガモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Data, [Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [When Attacking][Once Per Turn] If your opponent has 8 or more cards in their hand, gain 1
//!         memory.
//! Inherited: [When Attacking][Once Per Turn] If you have a Tamer in play, return 1 of your
//!         opponent's level 3 Digimon to its owner's hand.
//! Security: (none)
//!
//! - effect[0] `[When Attacking][Once Per Turn]` (top box): fires when THIS Digimon attacks; if the
//!   opponent holds ≥8 cards, gain 1 memory (a board snapshot, no pick).
//! - effect[1] inherited `[When Attacking][Once Per Turn]`: fires when the Digimon carrying this box
//!   attacks; if the controller has a Tamer in play, return 1 opponent level-3 Digimon to its
//!   owner's hand (mandatory labeled pick; no Tamer / no level-3 target ⇒ nothing).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_025::RETURN_PICK;

fn when_attacking_gain(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) >= 8 {
        return Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

fn inherited_return_lv3(ctx: &Ctx) -> RunResult {
    // "If you have a Tamer in play" — a friendly battle-area Tamer.
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-025",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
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
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have a Tamer in play, return 1 of your opponent's level 3 Digimon to its owner's hand.",
                "【アタック時】[ターンに1回]自分のテイマーがいるとき、Lv.3の相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］場上存在我方馴獸師時，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]当我方的场上存在驯兽师时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If your opponent has 8 or more cards in their hand, gain 1 memory.",
                "【アタック時】[ターンに1回]相手の手札が8枚以上のとき、メモリー+1。",
                "【攻擊時】［每回合1次］對方手牌8張以上時，記憶體+1。",
                "【攻击时】[每回合1次]当对方持有8张或更多手牌时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_return_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: attacking with ≥8 cards in the opponent's hand gains 1 memory.
    #[test]
    fn attacking_gains_memory_when_opponent_has_eight_hand() {
        let reg = Registry::new(vec![&CARD, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-025"]));
        g.players[1].hand = vec!["T-HC".into(); 8];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 4,
            "gained 1 memory for the opponent's 8-card hand"
        );
    }

    // effect[0]: only 7 cards in the opponent's hand → no memory.
    #[test]
    fn attacking_no_memory_below_eight_hand() {
        let reg = Registry::new(vec![&CARD, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-025"]));
        g.players[1].hand = vec!["T-HC".into(); 7];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(crate::memory_from(e.committed(), 0), 3, "no memory below 8");
    }

    // inherited: attacking with a Tamer in play returns an opponent level-3 Digimon to hand.
    #[test]
    fn inherited_returns_opponent_lv3_with_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        // A Lv.5 carrier (LV4 top is fine as a non-self attacker) over a buried Gaogamon (inherited box).
        g.players[0].battle.push(inst(1, &["BT11-025", "T-L4"]));
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer in play
        g.players[1].battle.push(inst(10, &["T-L3"])); // a level-3 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "level-3 opponent bounced with a Tamer in play"
        );
    }

    // inherited: NO Tamer in play → nothing returned.
    #[test]
    fn inherited_no_return_without_tamer() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-025", "T-L4"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no Tamer → the level-3 opponent stays"
        );
    }
}
