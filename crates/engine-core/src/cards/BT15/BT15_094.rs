//! BT15-094 Super Shocker（プチサンダー） — Option / Green / play 2
//! [Effect]
//!   [Main] Suspend 1 level 6 or lower Digimon. 1 of your Digimon with the [Insectoid] trait gets
//!     +3000 DP until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect. Then, add this card to the hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_094::BUFF_PICK;
use crate::decision::prompt::catalog::bt15_094::SUSPEND_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    suspend_then_buff(ctx, false)
}

fn security_body(ctx: &Ctx) -> RunResult {
    suspend_then_buff(ctx, true)
}

fn suspend_then_buff(ctx: &Ctx, return_security: bool) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::any_digimon().max_level(6), false, &SUSPEND_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| buff_then_return(ctx, return_security),
        ));
    }
    buff_then_return(ctx, return_security)
}

fn buff_then_return(ctx: &Ctx, return_security: bool) -> RunResult {
    let mut ops = Vec::new();
    let candidates = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt15_094::TRAIT_EXACT_1),
    );
    if let Some(iid) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &BUFF_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::ModifyDp {
            iid,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        });
    }
    if return_security {
        ops.push(Op::ReturnThisSecurityCard);
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-094",
    name: "プチサンダー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect. Then, add this card to the hand.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。その後、このカードを手札に加える。",
                "【安全區】發揮此張卡片的【主要】效果。之後，將這張卡片加入手牌。",
                "【安防】发动此卡牌的【主要】效果。此后，此卡牌加入手牌。",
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
                "[Main] Suspend 1 level 6 or lower Digimon. 1 of your Digimon with the [Insectoid] trait gets +3000 DP until the end of your opponent's turn.",
                "【メイン】Lv.6以下のデジモン1体をレストさせる。相手のターン終了まで、特徴に「昆虫型」を持つ自分のデジモン1体をDP+3000。",
                "【主要】使1隻Lv.6以下的數碼寶貝休息。在對方回合結束前，我方1隻擁有「昆蟲型」特徵的數碼寶貝DP值+3000。",
                "【主要】将1只等级不高于Lv.6的数码宝贝转换为休息状态。直到对方的回合结束为止，我方1只拥有“昆虫型”特征的数码宝贝DP+3000。",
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
                run: |ctx| security_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static GRN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L4: CardDef = CardDef {
        number: "T-FL4",
        name: "FoeL4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_L7: CardDef = CardDef {
        number: "T-FL7",
        name: "FoeL7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: suspend a ≤Lv.6 opponent Digimon (the Lv.7 is not legal), then +3000 to an [Insectoid].
    #[test]
    fn suspends_le6_and_buffs_insectoid() {
        let reg = Registry::new(vec![&CARD, &INSECT, &FOE_L4, &FOE_L7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-INS")); // your [Insectoid] (green §4-22)
        g.players[0].hand = vec!["BT15-094".into()];
        g.players[1].battle.push(inst(10, "T-FL4")); // ≤Lv.6 — suspendable
        g.players[1].battle.push(inst(11, "T-FL7")); // Lv.7 — NOT suspendable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) || options.contains(&11) {
                        assert!(
                            options.contains(&10) && !options.contains(&11),
                            "only ≤Lv.6 suspendable"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .suspended
                        );
                        e.answer_choice(Answer::Iids(vec![1])) // the Insectoid buff target
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the ≤Lv.6 suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "the Lv.7 untouched"
        );
        assert_eq!(
            effective_dp(c, &reg, 1),
            5000 + 3000,
            "the [Insectoid] got +3000 DP"
        );
    }

    // [Security]: activate the [Main] effect, then add this card back to the hand.
    #[test]
    fn security_activates_main_then_returns_to_hand() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK94",
            name: "Attackmon94",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &INSECT]);
        for with_insect in [false, true] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 0;
            g.next_iid = 50;
            g.players[1].battle.push(inst(1, "T-ATK94"));
            g.players[0].security = vec!["BT15-094".into()];
            if with_insect {
                g.players[0].battle.push(inst(2, INSECT.number));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        if e.decision().unwrap().prompt.label.as_ref() == Some(&BUFF_PICK) {
                            assert!(e.game().players[1].battle[0].suspended);
                            assert!(!e.game().players[0].hand.iter().any(|c| c == CARD.number));
                            e.answer_choice(Answer::Iids(vec![2]))
                        } else {
                            e.answer_choice(Answer::Iids(vec![1]))
                        }
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == CARD.number)
                    .count(),
                1
            );
            if with_insect {
                assert_eq!(effective_dp(c, &reg, 2), 8000);
            }
            assert!(
                c.players[0].hand.iter().any(|x| x == "BT15-094"),
                "the [Security] activation returned it to the hand"
            );
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "the [Main] suspend clause fired from security"
            );
        }
    }

    // [Main]: no [Insectoid] in play → only the suspend happens (the buff clause finds no target).
    #[test]
    fn suspends_only_without_insectoid() {
        let reg = Registry::new(vec![&CARD, &GRN3, &FOE_L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-G3")); // green, NOT an Insectoid
        g.players[0].hand = vec!["BT15-094".into()];
        g.players[1].battle.push(inst(10, "T-FL4"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "suspended"
        );
        assert_eq!(effective_dp(c, &reg, 1), 3000, "no Insectoid → no buff");
    }
}
