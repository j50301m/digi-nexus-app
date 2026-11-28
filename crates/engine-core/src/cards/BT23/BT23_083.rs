//! BT23-083 Fei（フェイ） — Tamer / Green+Black / play cost 4 / [Zaxon]/[CS].
//! [Effect]
//!   [Start of Your Main Phase] If you have a Digimon with the [Royal Base] or [CS] trait, gain 1
//!     memory.
//!   [All Turns] When cards are placed face up in your security stack, if any of them have the
//!     [Zaxon] or [Royal Base] trait, by suspending this Tamer, gain 1 memory. Then, if you have 7
//!     or fewer cards in your hand, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5356 — the part after "then" (the ＜Draw 1＞) can NOT be processed without meeting the
//!   "by" condition: no suspend, no memory AND no draw.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_083::SUSPEND_GATE;

/// `[Start of Your Main Phase]`: if you have a [Royal Base]- or [CS]-trait Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    let has = !ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_083::TRAIT_EXACT_2),
        )
        .is_empty()
        || !ctx
            .all_digimons(
                Filter::your_digimon()
                    .with_trait(&crate::card_query::catalog::bt23_083::TRAIT_EXACT_3),
            )
            .is_empty();
    if !has {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[All Turns]` (`When::CardAddedToSecurity`): a face-up add to YOUR security containing a
/// [Zaxon]/[Royal Base] card → by suspending this Tamer, +1 memory; then hand ≤ 7 → draw 1.
const ON_FACE_UP_SECURITY_ADD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(added) = ctx.event.security_added_to(ctx.controller) else {
            return false;
        };
        // "placed FACE UP": only a face-up batch carries ids (round 4, `SecurityAdd`).
        let Some(cards) = added.face_up_cards() else {
            return false;
        };
        // "if any of them have the [Zaxon] or [Royal Base] trait" — the placed cards' identity.
        let tagged = cards.iter().any(|c| {
            ctx.registry.get(c).is_some_and(|d| {
                crate::card_query::catalog::bt23_083::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt23_083::TRAIT_EXACT_2.matches(&d)
            })
        });
        if !tagged {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed + Q5356: no suspend → neither the memory nor the draw.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::GainMemory {
                    player: p,
                    delta: 1,
                }],
                move |ctx, _| {
                    Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
                        Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }])
                    } else {
                        Outcome::Nothing
                    })
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-083",
    name: "フェイ",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ZAXON, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
                "[Start of Your Main Phase] If you have a Digimon with the [Royal Base] or [CS] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「ローヤルベース」/「CS」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「皇家基地」/「CS」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“皇家基地”/“CS”特征的数码宝贝，则内存值+1。",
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
                "[All Turns] When cards are placed face up in your security stack, if any of them have the [Zaxon] or [Royal Base] trait, by suspending this Tamer, gain 1 memory. Then, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【お互いのターン】自分のセキュリティに表向きのカードが置かれたとき、そのカードが特徴に「ザクソン」/「ローヤルベース」を持つなら、このテイマーをレストさせることで、メモリー+1。その後、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【雙方回合】正面朝上的卡片放置在我方安全區時，若該張卡片擁有「ZAXON」/「皇家基地」特徵，使此馴獸師休息，記憶體+1。之後，若我方手牌在7張卡片以下，《1抽》。",
                "【双方的回合】当我方安防区中放置正面朝上的卡牌时，若该卡牌拥有“Zaxon”/“皇家基地”特征，则可将此驯兽师转换为休息状态，并使内存值+1。此后，若我方持有的手牌不多于7张，则《抽1张卡》。",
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
        Effect::staged(
            When::CardAddedToSecurity,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_FACE_UP_SECURITY_ADD_STAGES,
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

    static ZAX: CardDef = CardDef {
        number: "T-ZAX",
        name: "Zaxmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ZAXON],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 Main driver placing p0's trash[0] FACE UP on top of p0's security stack.
    static SEC_UP: CardDef = CardDef {
        number: "T-SECUP",
        name: "SecUpmon",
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromTrash {
                            player: 0,
                            index: 0,
                            top: true,
                            face_up: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The same driver but a FACE-DOWN placement.
    static SEC_DOWN: CardDef = CardDef {
        number: "T-SECDN",
        name: "SecDnmon",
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromTrash {
                            player: 0,
                            index: 0,
                            top: true,
                            face_up: false,
                        },
                    ]))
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    fn drive(e: &mut Engine, first: Action, yes: bool) {
        let mut r = e.act(first);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(yes));
        }
    }

    // Face-up [Zaxon] add → suspend Fei, +1 memory, then (hand ≤ 7) draw 1.
    #[test]
    fn face_up_zaxon_add_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &ZAX, &SEC_UP, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(3, &["T-SECUP"]));
        g.players[0].trash = vec!["T-ZAX".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 3 }, true);
        let c = e.committed();
        assert!(
            c.players[0]
                .security
                .last()
                .is_some_and(|s| s.card == "T-ZAX" && s.faceup),
            "the [Zaxon] landed face up on security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Fei suspended as the cost"
        );
        assert_eq!(c.memory, 4, "+1 memory");
        assert_eq!(c.players[0].hand.len(), 1, "hand ≤ 7 → drew 1");
    }

    // Q5356: declining the suspend gate skips BOTH the memory gain and the draw.
    #[test]
    fn q5356_declined_gate_skips_memory_and_draw() {
        let reg = Registry::new(vec![&CARD, &ZAX, &SEC_UP, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(3, &["T-SECUP"]));
        g.players[0].trash = vec!["T-ZAX".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 3 }, false);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Fei stays unsuspended"
        );
        assert_eq!(c.memory, 3, "Q5356: no memory without the suspend");
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "Q5356: no draw without the suspend"
        );
    }

    // A FACE-DOWN add / a face-up add of a non-[Zaxon]/[Royal Base] card never offers the gate.
    #[test]
    fn face_down_or_untagged_add_no_offer() {
        // Face-down [Zaxon]: the face-up gate holds.
        let reg = Registry::new(vec![&CARD, &ZAX, &SEC_DOWN, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(3, &["T-SECDN"]));
        g.players[0].trash = vec!["T-ZAX".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "a face-down add never triggers");
        // Face-up but untagged (no [Zaxon]/[Royal Base] trait): the identity gate holds.
        let reg = Registry::new(vec![&CARD, &PLAIN, &SEC_UP, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(3, &["T-SECUP"]));
        g.players[0].trash = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "an untagged face-up add never triggers"
        );
    }

    // At 7 cards the draw happens; above 7 only the memory gain happens.
    #[test]
    fn hand_threshold_around_seven() {
        for hand_len in [7, 8] {
            let reg = Registry::new(vec![&CARD, &ZAX, &SEC_UP, &FILLER]);
            let mut g = main_game();
            g.players[0].battle.push(inst(1, &["BT23-083"]));
            g.players[0].battle.push(inst(3, &["T-SECUP"]));
            g.players[0].trash = vec!["T-ZAX".into()];
            g.players[0].hand = vec!["T-FILL".into(); hand_len];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            drive(&mut e, Action::ActivateMain { iid: 3 }, true);
            let c = e.committed();
            assert_eq!(c.memory, 4, "+1 memory");
            assert_eq!(
                c.players[0].hand.len(),
                if hand_len == 7 { 8 } else { hand_len }
            );
            assert_eq!(c.players[0].deck.len(), if hand_len == 7 { 1 } else { 2 });
        }
    }

    // [Start of Your Main Phase]: a [Royal Base] OR [CS] Digimon → gain 1 memory.
    #[test]
    fn start_of_main_needs_royal_base_or_cs() {
        static RB: CardDef = CardDef {
            number: "T-RB",
            name: "RBmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::ROYAL_BASE],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RB, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(2, &["T-RB"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "[Royal Base] Digimon → +1");
        // Only an untagged Digimon: no gain.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-083"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "no tagged Digimon → no gain");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].security = vec!["BT23-083".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-083")),
            "Fei played from security for free"
        );
    }
}
