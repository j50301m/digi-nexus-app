//! EX4-062 Kiriha Aonuma & Nene Amano（蒼沼キリハ＆天野ネネ） — Tamer / Blue·Black / play cost 4 / [Blue Flare]/[Twilight].
//! Effect:
//!   (Rule) Name: Also treated as [Kiriha Aonuma] and [Nene Amano].
//!   [Start of Your Main Phase] If there are 2 or more Digimon in play, gain 1 memory.
//!   [All Turns] When you would play 1 Digimon card with the [Blue Flare] or [Twilight] trait with
//!     DigiXros requirements, by suspending this Tamer, you may place 1 card from under your Tamers
//!     and 1 card from your trash as digivolution cards for a DigiXros.
//! Security: [Security] Play this card without paying the cost.
//! Q&A:
//!   Q3502 — the [Start of Your Main Phase] count includes BOTH players' Digimon (≥2 total).
//!   Q3503 — the [All Turns] effect places only 1 card from under 1 of your Tamers total, even with
//!     multiple Tamers holding cards.
//!   Q3504 — the (Rule) always treats this card as also named [Kiriha Aonuma] and [Nene Amano].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_062::GATE;
fn start_of_main(ctx: &Ctx) -> RunResult {
    // Q3502: count BOTH players' battle-area Digimon.
    if ctx.all_digimons(Filter::any_digimon()).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// 「登場させるとき、このテイマーをレストさせることで」: a would-play permission — the cards under your
/// Tamers and in your trash become DigiXros materials for THIS play once the suspend is paid
/// (§15-7-2; Q3503: 1 from under your Tamers in total).
const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !common::xros_permission_members(
            ctx,
            true,
            &[
                &crate::card_query::catalog::ex4_062::TRAIT_EXACT_1,
                &crate::card_query::catalog::ex4_062::TRAIT_EXACT_2,
            ],
        )
        .is_empty()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PermitDigiXros {
            members: common::xros_permission_members(
                ctx,
                true,
                &[
                    &crate::card_query::catalog::ex4_062::TRAIT_EXACT_1,
                    &crate::card_query::catalog::ex4_062::TRAIT_EXACT_2,
                ],
            ),
            reduction: 0,
            under_tamer: 1,
            trash: 1,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-062",
    name: "蒼沼キリハ＆天野ネネ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Black],
    play_cost: CardNumber::new(4),
    also_named: &["蒼沼キリハ", "天野ネネ"],
    traits: &[crate::TypeTrait::BLUE_FLARE, crate::TypeTrait::TWILIGHT],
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
                "[Start of Your Main Phase] If there are 2 or more Digimon in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】デジモンが2体以上いるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在2隻以上數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若场上存在2只或更多数码宝贝，则内存值+1。",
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
                "[All Turns] When you would play 1 Digimon card with the [Blue Flare] or [Twilight] trait with DigiXros requirements, by suspending this Tamer, you may place 1 card from under your Tamers and 1 card from your trash as digivolution cards for a DigiXros.",
                "【お互いのターン】特徴に「ブルーフレア」か「トワイライト」を持ち、デジクロス条件を持つ自分のデジモンカード1枚を登場させるとき、このテイマーをレストさせることで、自分のテイマーの下と自分のトラッシュのカード1枚ずつもデジクロスで進化元に置ける。",
                "【雙方回合】使我方1張擁有「Blue Flare」或「Twilight」特徵、且持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面和我方廢卡區中的卡片各1張也可以透過數碼合體放置在進化元。",
                "【双方的回合】当我方1张拥有“蓝色闪耀”或“黑军”特征且拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并也可以将我方驯兽师下方的1张卡牌和我方废弃区中的1张卡牌通过数码合体置于进化源中。",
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
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PERMIT_MATERIALS,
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

    static DIGI: CardDef = CardDef {
        number: "T-DIGI",
        name: "Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Blue Flare] DigiXros Digimon (1 any-material slot).
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "XrosBeast",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                max: 2,
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    // A DigiXros material (played from hand).
    static MAT: CardDef = CardDef {
        number: "T-MAT",
        name: "Matmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card sitting under the Kiriha Tamer (an under-Tamer candidate).
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card in the trash (a trash candidate).
    static TRASHED: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: with ≥2 Digimon in play (1 each side, Q3502), gain 1 memory.
    // A plain attacker whose security check reveals the Tamer below.
    static SEC_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Secattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &SEC_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-SATK"]));
        g.players[0].deck = vec!["T-SATK".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-062".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-062")),
            "Kiriha Aonuma entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
    }

    #[test]
    fn start_of_main_gains_memory_with_two_digimon_both_sides() {
        let reg = Registry::new(vec![&CARD, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing → Main fires the trigger
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-062"])); // the Tamer
        g.players[0].battle.push(inst(2, &["T-DIGI"])); // your Digimon
        g.players[1].battle.push(inst(3, &["T-DIGI"])); // opponent Digimon → 2 total
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "≥2 Digimon in play → gained 1 memory"
        );
    }

    // [Start of Your Main Phase]: only 1 Digimon in play → no memory.
    #[test]
    fn start_of_main_no_memory_with_one_digimon() {
        let reg = Registry::new(vec![&CARD, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-062"]));
        g.players[0].battle.push(inst(2, &["T-DIGI"])); // only 1 Digimon total
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "only 1 Digimon → no memory gain");
    }

    // M3: DigiXrosing a [Blue Flare] Digimon → the Tamer suspends to place an under-Tamer card AND a
    // trash card under the just-played DigiXros Digimon.
    // The permission is a would-play window: the under-Tamer and trash cards are DigiXros
    // MATERIALS of this play (they can complete a DigiXros the hand alone could not).
    #[test]
    fn suspending_lets_under_tamer_and_trash_cards_be_digixros_materials() {
        let reg = Registry::new(vec![&CARD, &XROS, &MAT, &UNDER, &TRASHED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-UNDER", "EX4-062"]));
        g.players[0].hand = vec!["T-XROS".into()];
        g.players[0].trash = vec!["T-TRASH".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::UnderTamer(1, 0),
                crate::XrosMaterialData::Trash(0),
            ],
        });
        assert_eq!(r, StepResult::AwaitDecision, "the suspend is offered");
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::OrderCards { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-XROS"))
            .expect("the DigiXros Digimon on the field");
        assert!(
            xros.stack().contains(&"T-UNDER".to_string()),
            "under-Tamer material placed"
        );
        assert!(
            xros.stack().contains(&"T-TRASH".to_string()),
            "trash material placed"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the trash material was consumed"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["EX4-062".to_string()],
            "the card left from under the Tamer"
        );
        assert!(tamer.suspended, "the Tamer suspended as the cost");
    }

    // Declining the suspend pays nothing and grants nothing: the cards stay where they were.
    #[test]
    fn declining_the_suspend_grants_no_materials() {
        let reg = Registry::new(vec![&CARD, &XROS, &MAT, &UNDER, &TRASHED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-UNDER", "EX4-062"]));
        g.players[0].hand = vec!["T-XROS".into()];
        g.players[0].trash = vec!["T-TRASH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::UnderTamer(1, 0),
                crate::XrosMaterialData::Trash(0),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer");
        assert!(!tamer.suspended, "nothing was paid");
        assert_eq!(
            tamer.stack(),
            vec!["T-UNDER".to_string(), "EX4-062".to_string()]
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-TRASH".to_string()],
            "the trash card stayed"
        );
    }
}
