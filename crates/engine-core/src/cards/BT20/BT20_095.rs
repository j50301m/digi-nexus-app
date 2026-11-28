//! BT20-095 Fellowship of Hope's Keepers.
//! option; black; play cost 3; level none; DP none.
//! Traits: X Antibody, Chronicle.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Main] Reveal the top 3 cards of your deck. Add 1 [Chronicle] trait card among them to the hand. Return the rest to the top or bottom of the deck. Then, place this card in the battle area.[All Turns] When any of your [Chronicle] trait Digimon are deleted, ＜Delay＞.By moving your level 3 or higher Digimon from the breeding area to the battle area, it may digivolve into a [Chronicle] trait Digimon card in the hand or trash without paying the cost.
//! Inherited:
//! None.
//! Security:
//! [Security] You may play 1 [Chronicle] trait card with a play cost of 5 or less from your hand or trash without paying the cost. Then, place this card in the battle area.

use crate::card_query::catalog::bt20_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_095::DELAY_MOVE_GATE;
use crate::decision::prompt::catalog::bt20_095::REVEAL_ADD_PICK;

use crate::decision::prompt::catalog::bt20_095::DELAY_DIGIV_PICK;

/// "a [Chronicle] trait card" — any card type (rule-trait aware). Asked of a revealed card, a hand
/// card and a trash card, so it takes the shared [`CardFacts`] view.
fn chronicle_card(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1)
}
/// "a [Chronicle] trait card with a play cost of 5 or less" — the [Security] target.
fn chronicle_le5(d: &impl CardTraits) -> bool {
    chronicle_card(d) && d.is_play_cost_at_most(5)
}
/// "a [Chronicle] trait Digimon card" — the ＜Delay＞ digivolve target (no level cap on this box).
fn chronicle_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && chronicle_card(d)
}

fn main_use(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return place_option(ctx);
            };
            let revealed = ctx.revealed(&batch.clone());
            let chosen = pick_one_revealed_where(ctx, &revealed, chronicle_card, &REVEAL_ADD_PICK)?;
            if let Some(offset) = chosen {
                Ok(Outcome::then_sequence(
                    vec![Op::AddRevealedToHand {
                        batch: batch.clone(),
                        offsets: vec![offset],
                    }],
                    move |ctx, _| return_and_place(ctx, batch),
                ))
            } else {
                return_and_place(ctx, batch)
            }
        },
    ))
}

fn return_and_place(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let op = return_owned_revealed_top_or_bottom_op(ctx, batch)?;
    Ok(Outcome::then_sequence(vec![op], |ctx, _| place_option(ctx)))
}

fn place_option(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

// §16-17 and §15-7: trash the Option and move from breeding before the optional digivolution.
static DELAY_MOVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.matches_trait(&query::PRINTED_1))
        }) && ctx
            .self_iid
            .clone()
            .and_then(|iid| ctx.game.instance(&iid))
            .is_some_and(|i| i.entered_turn() != ctx.game.turn_count())
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELAY_MOVE_GATE),
        payment: CostPlan::Prepared(IndependentCosts::new(
            CostStep::trash_option(),
            CostStep::move_breeding(),
        )),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(mover) = input
                .paid()
                .and_then(|paid| paid.applied().reports().get(1))
                .and_then(OpReport::new_instance)
            else {
                return Ok(Outcome::Nothing);
            };
            // The moved Digimon now activates its battle-area effects.
            let mut ops: Vec<Op> = Vec::new();
            digivolve_host_free_step(
                ctx,
                &mut ops,
                &[Zone::Hand, Zone::Trash],
                |d| chronicle_digimon(&d),
                mover,
                &DELAY_DIGIV_PICK,
                &crate::effect_evolution::catalog::bt20_095::RESPECT,
            )?;
            Ok(ops_or_nothing(ops))
        }),
    }),
};

fn security(ctx: &Ctx) -> RunResult {
    let play =
        pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |d| chronicle_le5(&d))?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| place_option(ctx))),
        None => place_option(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT20-095",
    name: "希望をつなぐ仲間",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::X_ANTIBODY, crate::TypeTrait::CHRONICLE],
    effect_texts: &[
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 [Chronicle] trait card among them to the hand. Return the rest to the top or bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「クロニクル」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「編年史」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Chronicle”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Chronicle] trait card with a play cost of 5 or less from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「クロニクル」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「編年史」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“Chronicle”特征且登场费用不高于5的卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Chronicle] trait Digimon are deleted, ＜Delay＞.By moving your level 3 or higher Digimon from the breeding area to the battle area, it may digivolve into a [Chronicle] trait Digimon card in the hand or trash without paying the cost.",
                "【お互いのターン】特徴に「クロニクル」を持つ自分のデジモンが消滅したとき、≪ディレイ≫。・育成エリアのLv.3以上の自分のデジモン1体をバトルエリアに移動させることで、そのデジモンを手札/トラッシュの特徴に「クロニクル」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方擁有「編年史」特徵的數碼寶貝消滅時，《延遲》。・將我方1隻育成區Lv.3以上的數碼寶貝移動到戰鬥區，該數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中擁有「編年史」特徵的數碼寶貝卡。",
                "【双方的回合】当我方拥有“Chronicle”特征的数码宝贝被消灭时，《延迟》。\n·可将我方养成区中1只Lv.3或更高等级的数码宝贝移动到战斗区，并可以不支付费用将该数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_MOVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Chronicle]-trait Digimon (cost 5) — the [Main] reveal add target + the [Security] target.
    static CHRON5: CardDef = CardDef {
        number: "T-CH5",
        name: "Chronmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CHRONICLE],
        ..CardDef::EMPTY
    };
    // A non-[Chronicle] card — never an add/play target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &CHRON5, &PLAIN, &FILL])
    }

    #[test]
    fn main_adds_chronicle_then_routes_each_remaining_card_and_places() {
        for mixed in [false, true] {
            let reg = reg();
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["T-PLN"]));
            g.players[0].hand = vec!["BT20-095".into()];
            g.players[0].deck = vec![
                "T-CH5".into(),
                "T-FILL".into(),
                "T-CH5".into(),
                "T-PLN".into(),
            ];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut routes = 0;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseRevealedRoles { .. } => {
                        routes += 1;
                        assert_eq!(e.game().players[0].hand, vec!["T-CH5".to_string()]);
                        assert_eq!(e.game().players[0].deck, vec!["T-CH5".to_string()]);
                        assert_eq!(d.prompt.revealed.len(), 2);
                        assert!(
                            !e.game().players[0].battle.iter().any(|i| i
                                .stack()
                                .last()
                                .map(String::as_str)
                                == Some("BT20-095"))
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::RoleIndices(if mixed {
                            vec![vec![0], vec![1]]
                        } else {
                            vec![vec![], vec![0, 1]]
                        }))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(routes, 1);
            let c = e.committed();
            assert_eq!(c.memory, 7);
            assert_eq!(c.players[0].hand, vec!["T-CH5".to_string()]);
            let expected = if mixed {
                vec!["T-FILL", "T-CH5", "T-PLN"]
            } else {
                vec!["T-FILL", "T-PLN", "T-CH5"]
            };
            assert_eq!(c.players[0].deck, expected);
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("BT20-095"))
                    .count(),
                1
            );
            assert!(
                !c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT20-095")
            );
        }
    }

    // [Security]: play 1 ≤cost5 [Chronicle] from hand free, then place the Option in the battle area.
    #[test]
    fn security_plays_chronicle_free_and_places() {
        for accept in [false, true] {
            let reg = reg();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["T-PLN"])); // p0 attacks p1
            g.players[1].security = vec!["BT20-095".into()];
            g.players[1].hand = vec!["T-CH5".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),

                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Resolve pending effects in order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-CH5")),
                accept,
                "the [Chronicle] card was played for free"
            );
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT20-095")),
                "the Option was placed in p1's battle area"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("BT20-095"))
                    .count(),
                1
            );
            assert!(
                !c.players[1]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT20-095")
            );
        }
    }

    // A Lv.3 black Digimon — the "level 3 or higher" breeding-area Digimon the ＜Delay＞ moves.
    static BR3: CardDef = CardDef {
        number: "T-BR3",
        name: "Breedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Chronicle] Digimon whose printed line accepts a black Lv.3 — the free digivolve target.
    static CHRON4: CardDef = CardDef {
        number: "T-CH4",
        name: "Chronmon Jr.",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon that deletes p0's iid-2 Digimon — the ＜Delay＞ trigger driver.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Delay pays the trash and breeding move before offering the free digivolution.
    #[test]
    fn delay_moves_breeding_digimon_and_digivolves_free() {
        for (from_trash, accept) in [(false, false), (false, true), (true, false), (true, true)] {
            let reg = Registry::new(vec![&CARD, &CHRON5, &CHRON4, &BR3, &DELETER, &FILL]);
            let mut g = Game::new();
            g.turn = 1; // [All Turns] — the opponent's effect deletes on THEIR turn
            g.phase = Phase::Main;
            g.turn_count = 3; // the Option entered turn 0 → the §16-17 same-turn lock is clear
            g.memory = -5; // toward p1 (the turn player) — no turn flip mid-action
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT20-095"]).with_effect_placement()); // the placed Option (＜Delay＞ home)
            g.players[0].battle.push(inst(2, &["T-CH5"])); // the [Chronicle] victim
            g.players[0].breeding.push(inst(3, &["T-BR3"])); // the Lv.3 breeding Digimon
            g.players[0].battle.push(inst(5, &[BR3.number])); // An earlier valid host must not replace iid 3.
            g.next_digivolve_discount = 4;
            if from_trash {
                g.players[0].hand = vec![FILL.number.into()];
                g.players[0].trash = vec![FILL.number.into(), CHRON4.number.into()];
            } else {
                g.players[0].hand = vec![CHRON4.number.into()];
            }
            g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 digivolve draw
            g.players[1].battle.push(inst(4, &["T-DEL"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 4 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&DELAY_DIGIV_PICK) {
                    assert!(e.game().players[0].breeding.is_empty());
                    assert!(
                        e.game().players[0]
                            .trash
                            .iter()
                            .any(|card| card.number() == "BT20-095")
                    );
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 3)
                            .expect("mover")
                            .stack(),
                        vec!["T-BR3".to_string()]
                    );
                    e = Engine::restore(e.snapshot(), &reg);
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Resolve pending effects in order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            let c = e.committed();
            assert!(
                c.players[0].breeding.is_empty(),
                "the breeding Digimon moved to the battle area"
            );
            let moved = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("moved Digimon");
            assert_eq!(
                moved.stack(),
                if accept {
                    vec!["T-BR3".to_string(), "T-CH4".to_string()]
                } else {
                    vec!["T-BR3".to_string()]
                },
                "the original moved Digimon digivolved from its selected origin for free"
            );
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the Option left the battle area (the §16-17 ＜Delay＞ cost)"
            );
            assert!(
                c.players[0].trash.iter().any(|x| x == "BT20-095"),
                "the trashed Option is in its owner's trash"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.memory, -5);
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 5)
                    .unwrap()
                    .stack(),
                &[BR3.number]
            );
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == CHRON4.number),
                !from_trash && !accept
            );
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == CHRON4.number),
                from_trash && !accept
            );
            assert_eq!(c.next_digivolve_discount, 4);
            assert_eq!(c.players[0].deck.len(), if accept { 1 } else { 2 });
        }
    }

    // The ＜Delay＞ mover's own box grants a line into [T-CH4U] — the destination's printed line
    // wants a RED Lv.3 and this mover is black.
    static BR3_GRANT: CardDef = CardDef {
        number: "T-BR3G",
        name: "T-BR3G",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            into_name: "T-CH4U",
            into_pred: None,
            cost: 2,
            condition: |_| true,
        }],
        ..CardDef::EMPTY
    };
    static CHRON4_UNMET: CardDef = CardDef {
        number: "T-CH4U",
        name: "T-CH4U",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // This site queries and executes at `LineScope::PrintedRequirements`, so a line another card's
    // effect grants is NOT one it may use: the destination's printed line is unmet, the mover's
    // own grant is the only satisfied line, and nothing is offered. The test records the scope
    // this site was migrated with and endorses NEITHER reading of the open question — whether an
    // effect digivolution may borrow a granted line has no official ruling yet
    // (`docs/rules-questions.md`). The moved Digimon is in the BATTLE area by then, so a breeding
    // source is not what is hiding the grant.
    #[test]
    fn the_printed_requirements_do_not_reach_a_line_the_source_granted() {
        let reg = Registry::new(vec![
            &CARD,
            &CHRON5,
            &CHRON4_UNMET,
            &BR3_GRANT,
            &DELETER,
            &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-095"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-CH5"]));
        g.players[0].breeding.push(inst(3, &["T-BR3G"]));
        g.players[0].hand = vec![CHRON4_UNMET.number.into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(4, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_digivolve_gate = false;
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DELAY_DIGIV_PICK) {
                saw_digivolve_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The ＜Delay＞ itself ran: its cost was paid, so the absence below is the scope, not the
        // trigger failing to open.
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-095"),
            "the ＜Delay＞ paid its cost"
        );
        assert!(c.players[0].breeding.is_empty(), "the mover moved");
        assert!(
            !saw_digivolve_gate,
            "no line this scope can see → no question"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-BR3G".to_string()]),
            "the granted line is outside this site's scope"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == CHRON4_UNMET.number)
        );
    }

    // A NON-[Chronicle] deletion does not open the ＜Delay＞ at all (the trigger gate).
    #[test]
    fn delay_ignores_non_chronicle_deletion() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &BR3, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // toward p1 (the turn player) — no turn flip mid-action
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-095"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-PLN"])); // NOT [Chronicle]
        g.players[0].breeding.push(inst(3, &["T-BR3"]));
        g.players[1].battle.push(inst(4, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                offered = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!offered, "no ＜Delay＞ gate on a non-[Chronicle] deletion");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays in the battle area"
        );
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "the breeding Digimon stays put"
        );
    }
    #[test]
    fn main_without_reveal_matches_still_places_once() {
        for count in [0, 2] {
            let reg = reg();
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 3;
            g.next_iid = 50;
            g.players[0].hand = vec!["BT20-095".into()];
            g.players[0].battle.push(inst(1, &["T-PLN"]));
            g.players[0].deck = vec!["T-PLN".into(); count];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let DecisionKind::ChooseRevealedRoles { options, .. } =
                    &e.decision().expect("routing").kind
                else {
                    panic!("routing")
                };
                let all = (0..options.len()).collect();
                result = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![], all]));
            }
            assert_eq!(result, StepResult::Idle);
            let c = e.committed();
            assert!(c.players[0].hand.is_empty());
            assert_eq!(c.players[0].deck.len(), count);
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("BT20-095"))
                    .count(),
                1
            );
            assert!(
                !c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT20-095")
            );
        }
    }
}
