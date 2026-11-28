//! BT5-097 Absolute Blast（アブソリュートブラスト） — Blue Option, play cost 6.
//! Effect: [Main] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, return 1
//!           of your opponent's Digimon with no digivolution cards to the bottom of its owner's deck.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_097::RETURN_PICK;
use crate::decision::prompt::catalog::bt5_097::TRASH_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (1) trash the bottom digivolution card of 1 opponent Digimon (optional pick). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let trash_cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if !trash_cands.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(trash_cands, 1, 1, &TRASH_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::TrashBottomDigivolution {
            iid: t,
            count: Declared::Fixed(1),
        });
    }
    if ops.is_empty() {
        return_empty_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_empty_digimon(ctx)
        }))
    }
}

fn return_empty_digimon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) return 1 opponent Digimon with NO digivolution cards to its deck bottom (independent pick).
    if let Some(r) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &RETURN_PICK,
    )? {
        ops.push(Op::ReturnToDeckBottom { iid: r, top: false });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-097",
    name: "アブソリュートブラスト",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, return 1 of your opponent's Digimon with no digivolution cards to the bottom of its owner's deck.",
                "【メイン】相手のデジモン1体の進化元を、下から1枚破棄する。その後、進化元を持たない相手のデジモン1体をデッキの下に戻す。",
                "【主要】從最下面廢除對方1隻數碼寶貝的進化元卡1張。之後，將對方1隻未持有進化元的數碼寶貝放回卡組下面。",
                "【主要】丢弃对方1只数码宝贝最下方的1张进化源。此后，将对方1只没有进化源的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A BLUE Digimon on your field to satisfy the Option's §4-22 colour requirement (on YOUR side,
    // so it is never an opponent-Digimon pick candidate).
    static BLUE_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1 (Q1373): two independent targets — trash a digivolution card off one, bounce another.
    #[test]
    fn trashes_one_then_returns_another() {
        let reg = Registry::new(vec![&CARD, &A, &B, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-BSRC")); // §4-22 blue source
        g.players[0].hand = vec!["BT5-097".into()];
        g.players[1].battle.push(stack_of(10, &["T-B", "T-A"])); // has a digivolution card
        g.players[1].battle.push(on_field(11, "T-B")); // no digivolution cards (bounce target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut trash_target_picked = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // first pick: the Digimon to lose its bottom digivolution card (the bare 11 is
                // offered too, Q2007; 10 holds the card)
                DecisionKind::ChooseDigimon { options, .. } if !trash_target_picked => {
                    assert_eq!(options, vec![10, 11]);
                    trash_target_picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Independent return: the actual first trash also makes iid 10 eligible.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    assert!(
                        options.contains(&10),
                        "newly empty Digimon must be eligible"
                    );
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .stack()
                            .len(),
                        1
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let ten = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            ten.stack(),
            vec!["T-A".to_string()],
            "bottom digivolution card trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "no-digivolution Digimon returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-B"),
            "returned to deck bottom"
        );
    }

    // box #1 [Security]: activates the [Main] body from a security check — the no-digivolution
    // opponent (the attacker) is returned to its deck bottom.
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &B]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-B")); // the attacker (no digivolution cards)
        g.players[0].security = vec!["BT5-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the no-digivolution attacker was returned by the security-triggered [Main] body"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-B"),
            "returned to deck bottom"
        );
    }
}
