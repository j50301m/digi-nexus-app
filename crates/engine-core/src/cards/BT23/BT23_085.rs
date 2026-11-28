//! BT23-085 Ryuji Mishima（御島龍司） — Tamer / Black / play cost 4 / [Hudie]/[CS].
//! [Effect]
//!   [Start of Your Main Phase] If you have a [CS] trait Digimon, gain 1 memory.
//!   [On Play] Until your opponent's turn ends, their effects can't reduce the DP of 1 of your
//!     [Hudie] trait Digimon, and it gains ＜Reboot＞ and ＜Blocker＞.
//!   [All Turns] When any of your [Hudie] trait Digimon suspend, by suspending this Tamer, you may
//!     use 1 single-color [CS] trait Option card from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! References: §15-7, §15-7-5, §4-22.

use crate::card_query::catalog::bt23_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_085::PROTECT_PICK;
use crate::decision::prompt::catalog::bt23_085::USE_GATE;
use crate::decision::prompt::catalog::bt23_085::USE_PICK;

/// "1 single-color [CS] trait Option card" — the free-use hand target (printed colours; a
/// single-colour card has exactly one).
fn single_color_cs_option(d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && d.option_color_count() == 1
        && crate::card_query::catalog::bt23_085::TRAIT_EXACT_1.matches(&d)
}

/// `(hand index, card)` for each single-colour [CS] Option in hand that is actually usable free
/// (the §4-22 colour requirement still binds a cost-waived use).
fn usable_option_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let p = ctx.controller;
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(single_color_cs_option) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Main Phase]`: if you have a [CS] trait Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_085::TRAIT_EXACT_1),
        )
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[On Play]`: 1 of your [Hudie] Digimon — until the opponent's turn ends, opponent effects
/// can't reduce its DP, and it gains ＜Reboot＞ + ＜Blocker＞.
fn on_play(ctx: &Ctx) -> RunResult {
    let hudies = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_085::PRINTED_1),
    );
    if hudies.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(hudies, 1, 1, &PROTECT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![target.clone()],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Reboot,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

/// `[All Turns]` (`When::WhenSuspended`): your [Hudie] Digimon suspended → by suspending this
/// Tamer, use 1 single-colour [CS] Option card from your hand for free.
const ON_HUDIE_SUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.is_digimon
                && m.facts.matches_trait(&query::PRINTED_1)
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4: only the cost's own payability decides whether to offer (the Tamer can suspend).
        // §15-7-5: whether a usable Option is in hand is read in the continuation.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&USE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand slots are read, and chosen, on the post-cost board.
            let cands = usable_option_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &USE_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: p,
                source: OptionUseSource::Hand(index),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-085",
    name: "御島龍司",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a [CS] trait Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「CS」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「CS」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“CS”特征的数码宝贝，则内存值+1。",
            ),
        },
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
                "[On Play] Until your opponent's turn ends, their effects can't reduce the DP of 1 of your [Hudie] trait Digimon, and it gains ＜Reboot＞ and ＜Blocker＞.",
                "【登場時】相手のターン終了まで、特徴に「フーディエ」を持つ自分のデジモン1体は相手の効果でDPをマイナスされず、≪再起動≫と≪ブロッカー≫を得る。",
                "【登場時】在對方回合結束前，我方1隻擁有「蝴蝶」特徵的數碼寶貝不會因對方的效果減少DP值、獲得《再起動》和《格擋》。",
                "【登场时】直到对方的回合结束为止，我方1只拥有“Hudie”特征的数码宝贝不会因对方的效果而减少DP，且获得《重启》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Hudie] trait Digimon suspend, by suspending this Tamer, you may use 1 single-color [CS] trait Option card from your hand without paying the cost.",
                "【お互いのターン】特徴に「フーディエ」を持つ自分のデジモンがレストしたとき、このテイマーをレストさせることで、自分の手札から、特徴に「CS」を持つ1色のオプションカード1枚をコストを支払わずに使用できる。",
                "【雙方回合】我方擁有「蝴蝶」特徵的數碼寶貝休息時，使此馴獸師休息，從我方手牌中，1張擁有「CS」特徵單一顏色的行動卡不需耗費消耗值即可使用。",
                "【双方的回合】当我方拥有“Hudie”特征的数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用使用1张拥有“CS”特征的1色选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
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
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HUDIE_SUSPEND_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUDIE: CardDef = CardDef {
        number: "T-HUD",
        name: "Hudmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    // A single-colour [CS] Option whose [Main] Draw 1 is the use canary.
    static CS_OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "CSOption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A DUAL-colour [CS] Option — never a candidate ("single-color").
    static CS_OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "CSOption2",
        card_type: CardType::Option,
        colors: &[Color::Black, Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A p0 Main driver suspending the fixed iid 2 (the [Hudie] Digimon).
    static SUSP2: CardDef = CardDef {
        number: "T-SUSP2",
        name: "Susp2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Opponent [Main] drivers targeting the fixed iid 2 (a real opponent-effect DP change).
    static OPP_NEG: CardDef = CardDef {
        number: "T-NEG",
        name: "Negmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(2),
                            delta: -2000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP_POS: CardDef = CardDef {
        number: "T-POS",
        name: "Posmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(2),
                            delta: 1000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [On Play]: the picked [Hudie] gains ＜Reboot＞+＜Blocker＞ and the N7 DP-reduction immunity —
    // an OPPONENT's -2000 is a no-op, an opponent BUFF still lands.
    #[test]
    fn on_play_grants_immunity_and_keywords() {
        let reg = Registry::new(vec![&CARD, &HUDIE]);
        let mut g = main_game();
        g.players[0].battle.push(inst(2, &["T-HUD"]));
        g.players[0].hand = vec!["BT23-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Reboot),
            "gained ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "gained ＜Blocker＞"
        );
        // The OPPONENT's effect can't reduce its DP — driven through a real opponent [Main].
        let reg2 = Registry::new(vec![&CARD, &HUDIE, &OPP_NEG, &OPP_POS]);
        let mut g2 = c.clone();
        g2.turn = 1;
        g2.memory = -5; // p0-view axis: p1 acts
        g2.next_iid = 90;
        g2.players[1].battle.push(inst(30, &["T-NEG"]));
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::ActivateMain { iid: 30 });
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 10 {
            guard2 += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        let c2 = e2.committed();
        assert_eq!(
            crate::effective_dp(c2, &reg2, 2),
            4000,
            "opponent DP reduction blocked (N7)"
        );
        // …but an opponent DP BUFF is not a reduction and lands.
        let mut g3 = c2.clone();
        g3.next_iid = 95;
        g3.players[1].battle.push(inst(31, &["T-POS"]));
        let mut e3 = Engine::new(g3, &reg2);
        let mut r3 = e3.act(Action::ActivateMain { iid: 31 });
        let mut guard3 = 0;
        while r3 == StepResult::AwaitDecision && guard3 < 10 {
            guard3 += 1;
            r3 = e3.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e3.committed(), &reg2, 2),
            5000,
            "an opponent buff still lands"
        );
    }

    // [All Turns]: an effect suspends your [Hudie] → suspend Ryuji, use the single-colour [CS]
    // Option from hand for free (its [Main] canary draws 1, the card reaches the trash).
    #[test]
    fn hudie_suspend_uses_cs_option_free() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &HUDIE, &CS_OPT, &SUSP2, &FILLER]);
            let mut g = main_game();
            g.players[0].battle.push(inst(1, &["BT23-085"]));
            g.players[0].battle.push(inst(2, &["T-HUD"]));
            g.players[0].battle.push(inst(3, &["T-SUSP2"]));
            g.players[0].hand = vec!["T-OPT".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min, max, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(USE_PICK.text())
                        );
                        assert_eq!((min, max), (0, 1));
                        saw_benefit = true;
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .unwrap()
                                .suspended
                        );
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .is_some_and(|i| i.suspended),
                    "Ryuji suspended as the cost"
                );
                assert!(
                    c.players[0].trash.iter().any(|x| x == "T-OPT"),
                    "the used Option was trashed"
                );
                assert_eq!(
                    c.players[0].hand,
                    vec!["T-FILL".to_string()],
                    "the Option's [Main] drew 1 (the Option itself left the hand)"
                );
            } else {
                assert_eq!(c.players[0].hand, vec!["T-OPT".to_string()]);
                assert!(c.players[0].trash.is_empty());
                assert_eq!(c.players[0].deck.len(), 2);
            }
        }
    }

    // §15-7-4/-5: a DUAL-colour [CS] Option is not a candidate ("single-color"), yet the gate is
    // still offered — answering yes pays the suspend and the free use is simply skipped.
    #[test]
    fn the_use_gate_is_offered_with_no_single_color_option() {
        let reg = Registry::new(vec![&CARD, &HUDIE, &CS_OPT2, &SUSP2, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-085"]));
        g.players[0].battle.push(inst(2, &["T-HUD"]));
        g.players[0].battle.push(inst(3, &["T-SUSP2"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&USE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&USE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no usable Option");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Ryuji suspended"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPT2"),
            "the dual-colour Option stayed in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Start of Your Main Phase]: a [CS] Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory_with_cs_digimon() {
        static CSMON: CardDef = CardDef {
            number: "T-CS",
            name: "CSmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CSMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-085"]));
        g.players[0].battle.push(inst(2, &["T-CS"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HUDIE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-HUD"]));
        g.players[0].security = vec!["BT23-085".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-085")),
            "Ryuji Mishima played from security for free"
        );
    }
}
