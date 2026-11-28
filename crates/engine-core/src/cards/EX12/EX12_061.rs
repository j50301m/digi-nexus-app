//! EX12-061 Hanimon（ハニモン） — Digimon / Purple / Lv.3 / DP 2000 / play cost 3 / Rookie / Data /
//!   [Puppet]/[Shambala]/[TB].
//! Digivolve: Purple/Yellow Lv.2: Cost 0 (QA header + dump both carry the DUAL-colour standard
//!   line despite the mono-purple card colour).
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Puppet] or [TB] trait from your hand, ＜Draw 2＞.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! [Security] (none)
//!
//! - digivolve: the printed Purple/Yellow Lv.2 line = §4-24 two single-colour OR lines (cost 0)
//!   + the SDC trait line "Lv.2 w/[Shambala] trait: Cost 0". 3 lines.
//! - effect[0] `[On Play]`: `common::trash_one_in_hand_draw_two` with the [Puppet]/[TB] hand
//!   filter (optional §15-7 cost — yes/no gate then the mandatory pick; all-or-nothing).
//! - inherited `[When Attacking][Once Per Turn]` = `common::draw_one_then_trash_one` (draw
//!   first, then trash 1 from the hand it produced).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_061::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_061::TRASH_PICK;

/// A card with the [Puppet] or [TB] trait (the trash-cost hand filter).
fn puppet_or_tb(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_061::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_061::TRAIT_EXACT_2.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-061",
    name: "ハニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Purple/Yellow Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with the [Puppet] or [TB] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴「パペット型」/「TB」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「玩偶型」/「TB」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“玩偶型”/“TB”特征的卡牌，并《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| puppet_or_tb(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [TB]-trait card in hand — the trash-cost candidate.
    static TB: CardDef = CardDef {
        number: "T-TB",
        name: "Tbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // Neither [Puppet] nor [TB] — not trashable for the cost.
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier top for the inherited box (needs DP to survive the security battle).
    static CARR: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.colors, [Color::Purple], "mono-purple card colour");
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "Purple + Yellow standard lines + Shambala SDC"
        );
        assert!(
            CARD.digivolve.iter().any(|r| r.colors == [Color::Yellow]),
            "the standard line's Yellow half exists despite the mono-purple colour"
        );
    }

    // [On Play]: trash the [TB] hand card → ＜Draw 2＞.
    #[test]
    fn on_play_keeps_draw_out_of_the_trash_cost() {
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let reg = Registry::new(vec![&CARD, &TB, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX12-061"]));
        g.players[0].hand = vec!["T-TB".into(), "T-VAN".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX12-061".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match CARD.effects[0].test_run(&ctx).expect("no pause") {
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost: ops, .. }) => {
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::TrashFromHand { indices, .. } if indices == &vec![0]
                    )),
                    "trashes the [TB] card, got {ops:?}"
                );
                assert!(
                    !ops.iter().any(|o| matches!(o, crate::OpData::Draw { .. })),
                    "drawing is a benefit after actual payment, got {ops:?}"
                );
            }
            other => panic!("expected Paid, got {other:?}"),
        }
    }

    // Box coverage: [On Play] (effect[0]), driven through the ENGINE (the sibling test
    // above calls the handler directly via `Ctx::new`, which never lands a DTCG_TRACE record).
    #[test]
    fn on_play_trashes_tb_and_draws_two_engine_driven() {
        let reg = Registry::new(vec![&CARD, &TB, &VANILLA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX12-061".into(), "T-TB".into(), "T-VAN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TB"),
            "the [TB] card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            3,
            "T-VAN stayed, ＜Draw 2＞ added 2 more"
        );
    }

    // Inherited [When Attacking][OPT]: draw 1 then trash 1 — net hand size unchanged, trash grows.
    #[test]
    fn inherited_attack_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &CARR, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 60;
        g.players[0].battle = vec![inst(1, &["EX12-061", "T-CARR"])];
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 1 then trashed 1 (2 → 3 → 2)"
        );
        assert!(
            !c.players[0].trash.is_empty(),
            "the trashed card landed in the trash"
        );
    }
}
