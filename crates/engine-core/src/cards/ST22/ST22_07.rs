//! ST22-07 Rika Nonaka（牧野留姫） — Yellow Tamer, play cost 4, no traits.
//! Effect: [Start of Your Main Phase] [On Play] By placing 1 Option card with the [Onmyōjutsu]
//!         or [Plug-In] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.
//!         [Your Turn] When one of your Digimon with [Renamon], [Kyubimon], [Taomon] or
//!         [Sakuyamon] in its name attacks, by suspending this Tamer, you may use 1 [Onmyōjutsu]
//!         or [Plug-In] trait Option card with as high or lower a use cost as that Digimon's
//!         level from under this Tamer without paying the cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: §15-7, §15-7-5, §2-3-1-3, §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_07::STORE_GATE;
use crate::decision::prompt::catalog::st22_07::STORE_PICK;
use crate::decision::prompt::catalog::st22_07::USE_GATE;

use crate::decision::prompt::catalog::st22_07::USE_PICK;

// [Start of Your Main Phase] [On Play] By placing 1 Option card with the [Onmyōjutsu] or
// [Plug-In] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.
static STORE_OPTION_DRAW_GAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| {
            d.is_option_card()
                && onmyojutsu_or_plug_in(
                    &d,
                    &crate::card_query::catalog::st22_07::TRAIT_EXACT_1,
                    &crate::card_query::catalog::st22_07::TRAIT_EXACT_2,
                )
        }),
        card_prompt: &STORE_PICK,
        host: CostPlacementHost::This,
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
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

/// The Option cards stored under this Tamer that the attacker's level lets it use for free,
/// as (stack index, card).
fn stored_usable(ctx: &Ctx, me: Iid, lvl: CardNumber<i32>) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.battle(ctx.controller).find(|i| i.iid() == me) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            onmyojutsu_or_plug_in(
                d,
                &crate::card_query::catalog::st22_07::TRAIT_EXACT_1,
                &crate::card_query::catalog::st22_07::TRAIT_EXACT_2,
            ) && ctx
                .option_use_cost(ctx.controller, CardZone::Under, &d)
                .matches(|cost| cost <= lvl)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .filter(|(_, c)| ctx.option_usable_free(ctx.controller, c))
        .collect()
}

// [Your Turn] When one of your Digimon with [Renamon]/[Kyubimon]/[Taomon]/[Sakuyamon] in its
// name attacks, by suspending this Tamer, you may use 1 stored Option (use cost ≤ that
// Digimon's level) without paying the cost.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking {
        facts: Some(facts), ..
    } = &ctx.event
    else {
        return false;
    };
    [
        &crate::card_query::catalog::st22_07::NAME_CONTAINS_1,
        &crate::card_query::catalog::st22_07::NAME_CONTAINS_2,
        &crate::card_query::catalog::st22_07::NAME_CONTAINS_3,
        &crate::card_query::catalog::st22_07::NAME_CONTAINS_4,
    ]
    .iter()
    .any(|n| facts.matches_name(n))
}

const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: a suspended Tamer (or one that can't suspend, N8) can't pay.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the suspend cost is offered whether or not a stored Option qualifies — with none,
        // the use half simply has nothing to do.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&USE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // The level and stored candidates belong to the board after the cost.
            let lvl = top_level(ctx.game, ctx.registry, attacker).widened();
            if !lvl.exists() {
                return Ok(Outcome::Nothing);
            };
            let candidates = stored_usable(ctx, me.clone(), lvl);
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let locations: Vec<_> = candidates
                .iter()
                .map(|&(position, _)| (me.clone(), position))
                .collect();
            let Some(card) = ctx
                .choose_under_locations_prompt(&locations, (0, 1), &USE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: ctx.controller,
                source: OptionUseSource::UnderInstance { card },
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST22-07",
    name: "牧野留姫",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By placing 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をこのテイマーの下に置くことで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】【登場時】從我方手牌中，將1張擁有「陰陽術」/「外掛程式」特徵的行動卡放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可从我方的手牌中，将1张拥有“阴阳术”/“插件”特征的选项卡牌置于此驯兽师的下方，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Renamon], [Kyubimon], [Taomon] or [Sakuyamon] in its name attacks, by suspending this Tamer, you may use 1 [Onmyōjutsu] or [Plug-In] trait Option card with as high or lower a use cost as that Digimon's level from under this Tamer without paying the cost.",
                "【自分のターン】名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このテイマーの下から、使用コストがそのデジモンのLv.の数値以下の特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【我方回合】我方名稱包含「妖狐獸」/「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝攻擊時，使此馴獸師休息，從此馴獸師下面，1張消耗值少於等於該數碼寶貝的Lv.數值、擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。",
                "【我方的回合】当我方名称中包含“狐狸兽”/“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以从此驯兽师的下方，不支付费用使用1张费用不高于该数码宝贝Lv.数值且拥有“阴阳术”/“插件”特征的选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE_OPTION_DRAW_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE_OPTION_DRAW_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_YOU_ATTACK_STAGES,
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

    // A storable [Plug-In] Option (use cost 2): `[Main]` draw 1 — the on-use canary.
    static CHEAP_OPT: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheap プラグイン",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::PLUG_IN],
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
    // A storable [Onmyōjutsu] Option whose use cost (5) exceeds a Lv.3 attacker's level.
    static EXP_OPT: CardDef = CardDef {
        number: "T-EXP",
        name: "Expensive Onmyōjutsu",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ONMY_JUTSU],
        ..CardDef::EMPTY
    };
    // A trait-less Option: must NOT be a store candidate.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plain Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A [Renamon]-named attacker (Lv.3) and a non-Renamon-line attacker.
    static RENA: CardDef = CardDef {
        number: "T-RENA",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAINMON: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &CHEAP_OPT, &EXP_OPT, &PLAIN_OPT, &RENA, &PLAINMON,
        ])
    }

    // [Start of Your Main Phase]: gate → pick (only trait-bearing Options offered) → the card
    // goes under the Tamer + draw 1 + memory +1.
    #[test]
    fn start_of_main_stores_option_draws_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.players[0].battle.push(inst(9, &["ST22-07"], false));
        g.players[0].hand = vec!["T-CHEAP".into(), "T-POPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.decision()
                .expect("decision")
                .prompt
                .processing_label
                .as_ref(),
            Some(STORE_GATE.text()),
            "the optional by-cost is a labeled gate"
        );
        // The prompt names the FIRING instance so the UI can point at the exact Tamer when
        // several copies are on the board. Reverting `prompt_with_label`'s `source_iid: self.self_iid`
        // → None fails this.
        assert_eq!(
            e.decision().expect("decision").prompt.source_iid,
            Some(9),
            "the prompt points at the Tamer instance whose effect fired"
        );
        match e.decision().expect("decision").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-CHEAP".to_string()],
                    "only the [Plug-In]/[Onmyōjutsu] Option is a candidate"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-CHEAP".to_string(), "ST22-07".to_string()],
            "the Option was placed UNDER the Tamer (top stays)"
        );
        assert_eq!(c.memory, 3, "gained 1 memory");
        // Hand: T-CHEAP left, T-POPT stayed, +1 drawn.
        assert_eq!(c.players[0].hand.len(), 2);
        assert!(c.players[0].hand.iter().any(|x| x == "T-FILL"), "drew 1");
    }

    // [Your Turn] attack window: only the stored Option with use cost ≤ the attacker's level
    // (3) is offered; the suspend cost is paid; the used Option's [Main] runs then it is
    // trashed (§9-1-5).
    #[test]
    fn attack_window_offers_only_affordable_stored_option_and_pays_suspend() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &["T-RENA"], false),
            // Stored: cost-2 [Plug-In] (idx 0) + cost-5 [Onmyōjutsu] (idx 1), Tamer on top.
            inst(9, &["T-CHEAP", "T-EXP", "ST22-07"], false),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("decision").prompt.label.as_ref(),
            Some(USE_GATE.text()),
            "the suspend cost is a labeled gate"
        );
        assert!(matches!(
            e.decision().unwrap().kind.selection_kind(),
            DecisionKind::Confirm
        ));
        assert!(
            !e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(USE_PICK.text())
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended
        );
        match e.decision().expect("decision").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-CHEAP".to_string()],
                    "use cost 5 > attacker level 3 → the expensive Option is NOT offered"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("tamer");
        assert!(tamer.suspended, "the suspend cost was paid");
        assert_eq!(
            tamer.stack(),
            vec!["T-EXP".to_string(), "ST22-07".to_string()],
            "the used Option left the under-Tamer storage"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CHEAP"),
            "§9-1-5: the used Option was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the used Option's [Main] drew 1"
        );
    }

    #[test]
    fn paid_suspend_can_decline_use_and_no_level_does_not_block_cost() {
        static NO_LEVEL: CardDef = CardDef {
            number: "T-NOLEVEL",
            name: "レナモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        for no_level in [false, true] {
            let reg = Registry::new(vec![&CARD, &RENA, &NO_LEVEL, &CHEAP_OPT, &PLAIN_OPT]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.players[0].battle = vec![
                inst(1, &[if no_level { "T-NOLEVEL" } else { "T-RENA" }], false),
                inst(9, &["T-CHEAP", "ST22-07"], false),
            ];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            g.players[1].security = vec!["T-POPT".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(USE_GATE.text())
            );
            let mut result = e.answer_choice(Answer::Bool(true));
            if !no_level {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { min: 0, .. }
                ));
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 9)
                        .unwrap()
                        .suspended
                );
                result = e.answer_choice(Answer::Indices(vec![]));
            }
            assert_eq!(result, StepResult::Idle);
            let c = e.committed();
            let tamer = c.players[0].battle.iter().find(|i| i.iid == 9).unwrap();
            assert!(tamer.suspended);
            assert_eq!(
                tamer.stack(),
                vec!["T-CHEAP".to_string(), "ST22-07".to_string()]
            );
            assert_eq!(c.players[0].deck.len(), 3);
            assert!(c.players[0].hand.is_empty());
        }
    }

    // §15-7-2 fail-closed: an already-suspended Tamer can't pay "by suspending this Tamer" —
    // the attack resolves with no question at all.
    #[test]
    fn suspended_tamer_asks_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &["T-RENA"], false),
            inst(9, &["T-CHEAP", "ST22-07"], true),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no decision is offered"
        );
        let tamer_stack = &e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("tamer")
            .stack();
        assert_eq!(tamer_stack.len(), 2, "the stored Option stayed put");
    }

    // The name filter: an attacker without [Renamon]/[Kyubimon]/[Taomon]/[Sakuyamon] in its
    // name does not open the window.
    #[test]
    fn non_renamon_line_attacker_does_not_trigger() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &["T-PLAIN"], false),
            inst(9, &["T-CHEAP", "ST22-07"], false),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no decision for a non-Renamon-line attacker"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("tamer")
                .suspended,
            "the Tamer was not asked to suspend"
        );
    }

    // effect[1] [On Play]: same store-option-draw-gain body, driven by a direct hand play.
    #[test]
    fn on_play_stores_option_draws_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-07".into(), "T-CHEAP".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST22-07"))
            .expect("Rika on the field");
        assert_eq!(
            tamer.stack(),
            vec!["T-CHEAP".to_string(), "ST22-07".to_string()],
            "the Option was placed under Rika via [On Play]"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-FILL"), "drew 1");
    }

    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[1].security = vec!["ST22-07".into()];
        let mut e = Engine::new(g, &reg);
        // The defender (p1) has no hand Options to store, so the freshly-played Rika's
        // [On Play] is silently skipped — the whole check resolves without a decision.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST22-07".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "ST22-07"));
    }

    // §15-7-5 (ruling 99): the suspend cost is payable, so the gate is offered even when the stored
    // Option's use cost is above the attacker's level. Opting in really suspends the Tamer, the use
    // half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_usable_stored_option() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &["T-RENA"], false),           // a Lv.3 [Renamon] attacker
            inst(9, &["T-EXP", "ST22-07"], false), // the Tamer over a use-cost-5 Option
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&USE_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&USE_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the cost really was paid — the Tamer suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .map(|i| i.stack().len()),
            Some(2),
            "the stored Option stayed put"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
