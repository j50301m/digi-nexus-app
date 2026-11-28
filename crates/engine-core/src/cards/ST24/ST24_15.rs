//! ST24-15 DNA Charge（デジソウルチャージ） — White Option, use cost 3, [DATA SQUAD], rarity C.
//! Effect: ＜Use Req. ([DATA SQUAD] trait)＞ (Specified cards let you ignore color
//!         requirements.)
//!         [Main] You may play 1 [DATA SQUAD] trait card with a play cost of 4 or less from
//!         your hand or trash without paying the cost. Then, place this card in the battle
//!         area.
//!         [Start of Your Main Phase] By placing this card from the battle area face down
//!         under any of your [DATA SQUAD] trait Tamers, ＜Draw 1＞ and gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effects.
//! (ja) ≪使用条件《特徴「セイバーズ」》≫（指定のカードで色条件を無視できる）
//!      【メイン】自分の手札/トラッシュから、特徴「セイバーズ」を持つ登場コスト4以下のカード
//!      1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。
//!      【自分のメインフェイズ開始時】バトルエリアのこのカードを特徴「セイバーズ」を持つ自分の
//!      テイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。
//!      【セキュリティ】このカードの【メイン】効果を発揮する。
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_15::PLAY_GATE;
use crate::decision::prompt::catalog::st24_15::TUCK_GATE;
use crate::decision::prompt::catalog::st24_15::TUCK_TAMER_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    data_squad(card, &crate::card_query::catalog::st24_15::TRAIT_EXACT_1)
}

/// "1 [DATA SQUAD] trait card with a play cost of 4 or less" — a card that can be PLAYED
/// (登場): a Digimon or Tamer. An Option is used, not played, so it never qualifies.
fn data_squad_playable_le4(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card())
        && data_squad(d, &crate::card_query::catalog::st24_15::TRAIT_EXACT_1)
        && d.is_play_cost_at_most(4)
}

/// The controller's battle-area Tamers with the [DATA SQUAD] trait (the tuck targets).
fn data_squad_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer() && data_squad(&d, &crate::card_query::catalog::st24_15::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// On-use [Main] / [Security]: the gated free play (hand ∪ trash), then place this Option in
// the battle area — unconditionally (ja 「その後」: an independent sentence).
fn play_then_place_in_battle(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    if let Outcome::Sequence(play) = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| data_squad_playable_le4(&d),
        &PLAY_GATE,
    )? {
        ops.extend(play);
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

// In-battle [Start of Your Main Phase]: by tucking this card face down under a [DATA SQUAD]
// Tamer, <Draw 1> and gain 1 memory.
static START_OF_MAIN_TUCK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TUCK_GATE),
    payment: CostPlan::One(CostPart::PlaceThisFacedownUnderTamer {
        host: CostPlacementHost::Field {
            candidates: data_squad_tamers,
            prompt: &TUCK_TAMER_PICK,
            auto_single: true,
        },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST24-15",
    name: "デジソウルチャージ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::DATA_SQUAD],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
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
                "[Main] You may play 1 [DATA SQUAD] trait card with a play cost of 4 or less from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、特徴「セイバーズ」を持つ登場コスト4以下のカード1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張擁有「拯救隊」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“拯救队”特征且登场费用不高于4的卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing this card from the battle area face down under any of your [DATA SQUAD] trait Tamers, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】バトルエリアのこのカードを特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】將戰鬥區的這張卡片背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可将战斗区中的此卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方，并《抽1张卡》，且内存值+1。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): gated free play + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_then_place_in_battle(ctx),
        }),
        // In-battle [Start of Your Main Phase] (Top): tuck under a [DATA SQUAD] Tamer.
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_TUCK_STAGES,
            },
        ),
        // [Security]: activate this card's [Main] effects — the same body, placement included.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_then_place_in_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DATA SQUAD] Tamer (play cost 3): the waiver source, a free-play candidate AND the
    // tuck target.
    static DST: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Digimon with play cost 4 — INSIDE the ≤4 filter.
    static DS4: CardDef = CardDef {
        number: "T-DS4",
        name: "Squadmon4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Digimon with play cost 5 — OUTSIDE the ≤4 filter (never offered).
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Squadmon5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A plain Tamer: no [DATA SQUAD] → neither a waiver source, a candidate nor a tuck home.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PLT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GRN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DST, &DS4, &DS5, &PLAIN_TAMER, &GRN, &FILL])
    }

    // [Main]: plays a ≤4-cost [DATA SQUAD] card from the TRASH for free (the cost-5 one is
    // not offered), then the Option lands in the battle area instead of the trash.
    #[test]
    fn main_plays_from_trash_le4_and_places_self_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-DST"])); // waiver source
        g.players[0].hand = vec!["ST24-15".into()];
        g.players[0].trash = vec!["T-DS4".into(), "T-DS5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLAY_GATE.text().clone())
        );
        match e.decision().map(|d| d.kind.selection_kind()) {
            Some(DecisionKind::ChooseCards { options, .. }) => {
                assert_eq!(
                    options,
                    &["T-DS4".to_string()],
                    "the cost-5 [DATA SQUAD] card is filtered out"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DS4")),
            "the trash card was played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST24-15")),
            "the Option was placed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "ST24-15"));
        assert_eq!(c.memory, 10 - 3, "only the Option's use cost was paid");
    }

    // ja 「その後、…置く」: declining the free play still places the Option in battle.
    #[test]
    fn main_decline_still_places_self_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-DST"]));
        g.players[0].hand = vec!["ST24-15".into()];
        g.players[0].trash = vec!["T-DS4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST24-15"))
        );
        assert_eq!(c.players[0].trash, vec!["T-DS4".to_string()], "not played");
    }

    // [Security] = the [Main] body: the free play AND the battle-area placement both happen
    // for the defender.
    #[test]
    fn security_activates_main_including_placement() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-GRN"])); // the attacker
        g.players[1].security = vec![SecCard::down("ST24-15".into())];
        g.players[1].trash = vec!["T-DS4".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DS4"))
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST24-15")),
            "the security Option was placed in p1's battle area, not trashed"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "ST24-15"));
    }

    // [Start of Your Main Phase]: the in-battle Option tucks itself face down under the
    // [DATA SQUAD] Tamer, draws 1 and gains 1 memory.
    #[test]
    fn start_of_main_tucks_under_tamer_draws_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.players[0]
            .battle
            .push(inst(1, &["ST24-15"]).with_effect_placement()); // placed on a prior turn
        g.players[0].battle.push(inst(2, &["T-DST"]));
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()]; // tail = top
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(TUCK_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option left the battle area"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["ST24-15".to_string()])
        );
        assert_eq!(c.players[0].hand, vec!["T-D2".to_string()], "drew 1");
        assert_eq!(c.memory, 3, "gained 1 memory");
    }

    // §15-7-4: with only a NON-[DATA SQUAD] Tamer in play the tuck cost is unpayable — no
    // question at all at the start of the Main phase.
    #[test]
    fn tuck_not_offered_without_a_data_squad_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.players[0]
            .battle
            .push(inst(1, &["ST24-15"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-PLT"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle, "no prompt");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "still in play"
        );
    }

    // ＜Use Req.＞ §16-42: with NO white card on the field, the Option is usable iff a
    // [DATA SQUAD] trait card is in play.
    #[test]
    fn colour_waived_only_while_a_data_squad_card_is_in_play() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST24-15".into()];
        g.players[0].battle.push(inst(1, &["T-GRN"])); // green only, no [DATA SQUAD]
        let use_action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&use_action),
            "no white card and no [DATA SQUAD] card → §4-22 colour requirement fails"
        );
        g.players[0].battle.push(inst(2, &["T-DST"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&use_action),
            "a [DATA SQUAD] card in play waives the colour requirement"
        );
    }
}
