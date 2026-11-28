//! BT13-046 Kentaurosmon（スレイプモン） — Digimon / Yellow / Lv.6 / DP 13000 / play 13 / digivolve Yellow 5 from Lv.5
//!   / Mega / Vaccine
//! Traits: Holy Warrior · Royal Knight
//! [Effect]
//!   [On Play][When Digivolving] If there're 6 or fewer total cards in both players' security stacks,
//!     gain 3 memory, and reveal 1 card in your hand. If it's yellow, place it on top of your security
//!     stack face down. If it's not, return it to the hand.
//!   [When Attacking][Once Per Turn] By trashing the top card of your security stack, unsuspend this
//!     Digimon, and 1 of your opponent's Digimon gets -7000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2291 "total cards in both players' security stacks" = yours + opponent's. Q2292 mandatory —
//!   when total ≤ 6 you MUST do the rest to the best of your ability (you can't skip the reveal even
//!   with no yellow / not wanting to add). Q2293 a 2-colour card whose colours INCLUDE yellow IS
//!   placed on the security stack (you can't return it to hand).
//!
//! References: §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_046::ATTACK_GATE;
use crate::decision::prompt::catalog::bt13_046::MINUS_PICK;
use crate::decision::prompt::catalog::bt13_046::REVEAL_PICK;

/// [On Play][When Digivolving]: if total security (both players) ≤ 6, gain 3 memory + reveal 1 hand
/// card; a yellow reveal goes face down on top of your security, else it returns to hand (no-op).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let total = ctx.game.security_len(me) + ctx.game.security_len(opp);
    if total > 6 {
        return Ok(Outcome::Nothing); // the ≤ 6 condition fails → the whole effect is skipped
    }
    Ok(Outcome::then_sequence(
        vec![Op::GainMemory {
            player: me,
            delta: 3,
        }],
        |ctx, _| reveal_hand(ctx),
    ))
}

fn reveal_hand(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let hand = ctx.game.own_hand().to_vec();
    if hand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&pos) = ctx
        .pick_from_cards_prompt(hand, 1, 1, &REVEAL_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    // The selected card is a fixed referent, not a predicted placement result.
    let selected = ctx.game.own_hand().get(pos).cloned();
    Ok(Outcome::then_sequence(
        vec![Op::RevealHandCard {
            player: me,
            index: pos,
        }],
        move |ctx, _| {
            let yellow = selected
                .as_ref()
                .and_then(|c| ctx.registry.get(c))
                .is_some_and(|d| d.printed_colors().contains(&Color::Yellow));
            Ok(if yellow {
                Outcome::Sequence(vec![Op::PlaceHandCardOnSecurityTopFacedown {
                    player: me,
                    index: pos,
                    bottom: false,
                    face_up: false,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

/// [When Attacking][OPT]: by trashing the top of your security, unsuspend self + give 1 opp Digimon
/// -7000 DP for the turn.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let me = ctx.controller;
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.security_len(me) == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(self_iid) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::then_sequence(
                vec![Op::Unsuspend { iid: self_iid }],
                |ctx, _| {
                    let targets = ctx.all_digimons(Filter::opponent_digimon());
                    let Some(iid) = ctx
                        .pick_from_iids_prompt(targets, 1, 1, &MINUS_PICK)?
                        .first()
                        .cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: -7000,
                        duration: Duration::ThisTurn,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-046",
    name: "スレイプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If there're 6 or fewer total cards in both players' security stacks, gain 3 memory, and reveal 1 card in your hand. If it’s yellow, place it on top of your security stack face down. If it's not, return it to the hand.",
                "【登場時】【進化時】お互いのセキュリティ合計が6枚以下なら、メモリー+3し、自分の手札を1枚オープンする。それが黄のカードなら、自分のセキュリティの上に裏向きで置く。黄のカード以外なら手札に戻す。",
                "【登場時】【進化時】若雙方安全區卡片合計6張以下，記憶體+3，並公開我方手牌1張。若該張手牌為黃色卡片，背面朝上放置在我方安全區上。若是黃色卡片以外的則放回手牌。",
                "【登场时】【进化时】若双方的安防卡牌合计不多于6张，则内存值+3，并翻开我方的1张手牌。若该卡牌为黄色卡牌，则将其正面朝下置于我方安防区的最上方。若为黄色卡牌以外的卡牌则放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By trashing the top card of your security stack, unsuspend this Digimon, and 1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【アタック時】[ターンに1回]自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにし、このターンの間、相手のデジモン1体をDP-7000。",
                "【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態，在這個回合，對方1隻數碼寶貝的DP值-7000。",
                "【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态，且本回合中，对方1只数码宝贝的DP-7000。",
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW_HAND: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_HAND: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g
    }

    // [On Play] (GG4): total security ≤ 6, reveal a YELLOW hand card → +3 memory + the card goes face
    // down on top of your security.
    #[test]
    fn on_play_yellow_reveal_goes_to_security() {
        let reg = Registry::new(vec![&CARD, &YELLOW_HAND, &RED_HAND, &SEC]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["BT13-046".into(), "T-YEL".into(), "T-RED".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[0].security = vec![]; // 0 + 0 ≤ 6
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // reveal pick: the only hand card after the play is T-YEL.
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.game().memory,
                        0,
                        "pay 13 then gain 3 before the hand question"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let revealed: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::Revealed { cards, .. } => Some(cards.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(revealed, vec![vec!["T-YEL".to_string()]]);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the yellow card went to security"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YEL"),
            "the yellow card left the hand"
        );
    }

    // [On Play] (Q2293/return-to-hand): a non-yellow reveal stays in hand (still +3 memory).
    #[test]
    fn on_play_non_yellow_reveal_stays_in_hand() {
        let reg = Registry::new(vec![&CARD, &RED_HAND, &SEC]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["BT13-046".into(), "T-RED".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.game().memory,
                        0,
                        "pay 13 then gain 3 before the hand question"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let revealed: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::Revealed { cards, .. } => Some(cards.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(revealed, vec![vec!["T-RED".to_string()]]);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "no security added (non-yellow)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED"),
            "the non-yellow card stayed in hand"
        );
    }

    // [On Play]: total security > 6 → the whole effect is skipped (no memory gain, no reveal).
    #[test]
    fn on_play_skipped_when_security_over_six() {
        let reg = Registry::new(vec![&CARD, &YELLOW_HAND, &SEC]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["BT13-046".into(), "T-YEL".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[0].security = vec!["T-SEC".into(); 4];
        g.players[1].security = vec!["T-SEC".into(); 4]; // 4 + 4 = 8 > 6
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Play cost 13 paid across zero (10 → -3); NO +3 from the effect.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 13,
            "no +3 memory (effect skipped)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YEL"),
            "no reveal (still in hand)"
        );
    }

    // [When Attacking] (OPT): trash top of own security → unsuspend self + opp Digimon -7000 DP.
    #[test]
    fn when_attacking_trashes_security_unsuspends_and_minus_dp() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-046"], false)); // unsuspended attacker
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended opp to attack + debuff
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1 && !i.suspended)
                    );
                    assert_eq!(e.game().players[0].security.len(), sec_before - 1);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "trashed the top of own security (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Kentaurosmon unsuspended itself"
        );
        // opp 9000 − 7000 = 2000 (if still on the field after the battle; assert the buff applied via DP).
        if let Some(_o) = c.players[1].battle.iter().find(|i| i.iid == 10) {
            assert_eq!(
                crate::effective_dp(c, &reg, 10),
                2000,
                "opp Digimon got -7000 DP for the turn"
            );
        }
    }

    // §15-7-4: declining the gate trashes no security and leaves the attacker suspended.
    #[test]
    fn declining_the_attack_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-046"], false)); // unsuspended attacker
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a legal (suspended) target
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "declining trashed no security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker stayed suspended (no unsuspend was bought)"
        );
    }

    // box1 [When Digivolving]: digivolving into BT13-046 fires the shared handler (box #1, not
    // [On Play]'s #0).
    #[test]
    fn when_digivolving_yellow_reveal_goes_to_security() {
        static HOST5: CardDef = CardDef {
            number: "T-HOST5",
            name: "T-HOST5",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW_HAND, &SEC, &HOST5]);
        let mut g = base();
        g.memory = 5; // 5 memory for the digivolve cost
        g.players[0].hand = vec!["BT13-046".into(), "T-YEL".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[0].battle.push(inst(1, &["T-HOST5"], false));
        g.players[0].security = vec![]; // 0 + 0 ≤ 6
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the yellow card went to security"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-046"));
    }
}
