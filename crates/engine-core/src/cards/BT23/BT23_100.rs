//! BT23-100 Hudie Net Café（ネットカフェ・フーディエ） — Option / White / play cost 3 / [Hudie]/[CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this card's
//!     color requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・You may play 1 Tamer card with the [CS] trait from your hand without paying the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 level 3 Digimon card with the [CS] trait from your hand or
//!   trash without paying the cost. Then, place this card in the battle area.
//! Q&A: Q5388.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_100::DELAY_TRASH_GATE;

use crate::decision::prompt::catalog::bt23_100::SEC_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_100::TRAIT_EXACT_1.matches(card)
}

/// "1 Tamer card with the [CS] trait" — the ＜Delay＞ free-play target.
fn cs_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt23_100::TRAIT_EXACT_1.matches(&d)
}

/// "1 level 3 Digimon card with the [CS] trait" — the [Security] free-play target.
fn cs_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt23_100::TRAIT_EXACT_1.matches(&d)
}

/// On-use `[Main]`: ＜Draw 1＞, then place this Option in battle.
fn main_draw_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// In-battle ＜Delay＞ payload: trash this Option (the §16-17 activation cost), then optionally play
/// 1 [CS]-trait Tamer card from the hand for free.
const DELAY_PLAY_TAMER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // On USE this second [Main] runs with `self_iid == None` (the Option isn't a field instance
        // yet) — the self-guard makes it a no-op there (BT22-099/ST21-14 idiom).
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: the §16-17 trash cost is the player's choice — the gate opens the run.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            play_one_card_from_zones_step(ctx, &[Zone::Hand], cs_tamer)
        }),
    }),
};

/// `[Security]`: optionally play 1 level-3 [CS] Digimon card from hand or trash for free, then
/// place this Option in battle.
fn security_play_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        cs_lv3_digimon,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-100",
    name: "ネットカフェ・フーディエ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
    use_requirement: Some(use_requirement),
    effect_texts: &[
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
                "[Security] You may play 1 level 3 Digimon card with the [CS] trait from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「CS」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「CS」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“CS”特征的Lv.3数码宝贝卡牌。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・You may play 1 Tamer card with the [CS] trait from your hand without paying the cost.",
                "【メイン】≪ディレイ≫・自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【主要】《延遲》・從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【主要】《延迟》\n·可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_TAMER_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS_L3: CardDef = CardDef {
        number: "T-CS3",
        name: "CS3mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] with the [CS] waiver (no white card in play): ＜Draw 1＞ and place the Option.
    #[test]
    fn main_draws_and_places_with_cs_waiver() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-CSD")); // [CS] field card → waiver (black, not white)
        g.players[0].hand = vec!["BT23-100".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let use_opt = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&use_opt),
            "the [CS] waiver satisfies the colour requirement"
        );
        let mut r = e.act(use_opt);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ took a deck card");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-100")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞ a turn after placement: ActivateMain trashes the Option and plays a [CS] Tamer from
    // the hand for free.
    #[test]
    fn delay_plays_cs_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Placed on a prior turn (entered_turn 0 != turn_count 3 → the §16-17 lock is open).
        g.players[0]
            .battle
            .push(inst(1, "BT23-100").with_effect_placement());
        g.players[0].hand = vec!["T-CST".into()];
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-100".to_string())
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the [CS] Tamer was played for free"
        );
        assert_eq!(c.memory, 5, "no cost was paid");
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and plays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT23-100").with_effect_placement());
        g.players[0].hand = vec!["T-CST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CST"),
            "the [CS] Tamer stayed in hand"
        );
    }

    // Box coverage: the pure test below never applies its ops through the engine, so it
    // leaves no trace attribution — drive the box end-to-end via a real security check.
    #[test]
    fn security_body_plays_lv3_cs_and_places_full_engine() {
        let reg = Registry::new(vec![&CARD, &CS_L3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-CS3"));
        g.players[0].trash = vec!["T-CS3".into()];
        g.players[0].security = vec!["BT23-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CS3")),
            "the trash Lv.3 [CS] Digimon was played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-100")),
            "the Option was placed in the battle area"
        );
    }

    // [Security] body: play a level-3 [CS] Digimon from the trash for free, then place the Option.
    #[test]
    fn security_body_plays_lv3_cs_and_places() {
        let reg = Registry::new(vec![&CARD, &CS_L3, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        // The Lv.4 [CS] in hand is NOT a candidate (level 3 only); the trash Lv.3 is.
        g.players[0].hand = vec!["T-CSD".into()];
        g.players[0].trash = vec!["T-CS3".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT23-100".into()),
            0,
            // `security_play_place` ignores the event payload; a plain event keeps the test simple.
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Security,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match security_play_place(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|op| matches!(
                        op,
                        crate::OpData::PlayCardFromZone {
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            ..
                        }
                    )),
                    "plays the trash Lv.3 [CS] Digimon for free, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|op| matches!(op, crate::OpData::PlaceThisOptionInBattle)),
                    "then places this Option in battle, got {ops:?}"
                );
            }
            _ => panic!("expected ops"),
        }
    }
}
