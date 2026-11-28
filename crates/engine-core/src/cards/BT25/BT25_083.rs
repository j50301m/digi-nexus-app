//! BT25-083 LadyDevimon（レディーデビモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Fallen Angel]/[Titan]/[TS].
//! Digivolve: Purple Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Three Musketeers] in text or w/[TS]
//!   trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 [Three Musketeers] trait card from your hand or
//!     trash as any of your Digimon's bottom digivolution cards, ＜Draw 1＞.
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card from any of
//!     your Digimon's digivolution cards, you may use 1 [Three Musketeers] trait Option card from
//!     your trash with the cost reduced by 3.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with [Three Musketeers] in its
//!     text from your trash without paying the cost.
//! (ja) 【登場時】【進化時】自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚を自分の
//!   デジモンの進化元の下に置くことで、≪1ドロー≫。【進化時】【アタック時】[ターン1回]自分の
//!   デジモンの進化元から、オプションカード1枚を破棄することで、自分のトラッシュから、特徴
//!   「三銃士」を持つオプションカード1枚を支払うコスト-3で使用できる。
//!
//! References: Q6393, Q6394, Q6395, Q6396.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_083::COST_GATE;
use crate::decision::prompt::catalog::bt25_083::COST_PICK;
use crate::decision::prompt::catalog::bt25_083::HOST_PICK;
use crate::decision::prompt::catalog::bt25_083::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_083::PLACE_PICK;
use crate::decision::prompt::catalog::bt25_083::REVIVE_GATE;
use crate::decision::prompt::catalog::bt25_083::USE_PICK;

/// A Lv.4-or-lower Digimon card with [Three Musketeers] in its TEXT (the inherited play target).
fn musketeer_text_digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt25_083::TEXT_THREEMUSKETEERS.matches(&d)
}

/// Box 1: by placing 1 [3M]-TRAIT card from hand/trash as ANY of your Digimon's bottom
/// digivolution card, ＜Draw 1＞.
static PLACE_UNDER_ANY_THEN_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| crate::card_query::catalog::bt25_083::TRAIT_EXACT_1.matches(&d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

/// Box 2 (A7 `[When Digivolving]`/`[When Attacking]` single OPT key): by trashing 1 Option from
/// any of your Digimon's digivolution cards, use 1 [3M]-TRAIT Option from the trash at −3.
static TRASH_UNDER_OPTION_THEN_USE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| !matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() != Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
            accept: Some(|d| d.is_option_card()),
            count: CostCardCount::Exact(1),
            prompt: &COST_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            // Q6395: the Option the cost just trashed is in the trash now, so the candidates are
            // simply the trash as it stands.
            let use_cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| usable_3m_option(ctx, p, c))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if use_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let cards: Vec<CardId> = use_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((tidx, _)) = ctx
                .pick_from_cards_prompt(cards, 0, 1, &USE_PICK)?
                .first()
                .and_then(|&upos| use_cands.get(upos))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: p,
                source: OptionUseSource::Trash(tidx),
                payment: Payment::PrintedCost { discount: 3 },
                used_to_security: false,
                waive_color: false,
            }]))
        }),
    }),
};

/// A [Three Musketeers]-TRAIT Option in `player`'s trash that they could use under the §4-22 colour
/// gate — a discount waives no colour requirement.
fn usable_3m_option(ctx: &Ctx, player: usize, c: &CardId) -> bool {
    ctx.registry.get(c).is_some_and(|d| {
        d.is_option_card() && crate::card_query::catalog::bt25_083::TRAIT_EXACT_1.matches(&d)
    }) && ctx.option_usable_free(player, c)
}

/// Inherited `[On Deletion]`: you may play 1 Lv.≤4 [3M]-text Digimon card from your trash free.
fn inherited_on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        musketeer_text_digimon_le4,
        &REVIVE_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-083",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] — the [TS]-trait half.
        DigivolveReq {
            level: Some(4),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Three Musketeers] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::FALLEN_ANGEL,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 [Three Musketeers] trait card from your hand or trash as any of your Digimon's bottom digivolution cards, ＜Draw 1＞.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚を自分のデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「三槍手」特徵的卡片放置在我方數碼寶貝的進化元下面，《1抽》。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“三枪手”特征的卡牌置于我方数码宝贝的进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with [Three Musketeers] in its text from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「三銃士」の記述があるLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張有記載「三槍手」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“三枪手”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card from any of your Digimon's digivolution cards, you may use 1 [Three Musketeers] trait Option card from your trash with the cost reduced by 3.",
                "【進化時】【アタック時】[ターン1回]自分のデジモンの進化元から、オプションカード1枚を破棄することで、自分のトラッシュから、特徴「三銃士」を持つオプションカード1枚を支払うコスト-3で使用できる。",
                "【進化時】【攻擊時】［每回合1次］從我方數碼寶貝的進化元中，廢除1張行動卡，從我方廢卡區中，1張擁有「三槍手」特徵的行動卡耗費消耗值-3即可使用。",
                "【进化时】【攻击时】[每回合1次]可从我方数码宝贝的进化源中，丢弃1张选项卡牌，并可以从我方的废弃区中，以需支付的费用-3使用1张拥有“三枪手”特征的选项卡牌。",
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
                stages: &PLACE_UNDER_ANY_THEN_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_UNDER_ANY_THEN_DRAW_STAGES,
            },
        ),
        // [When Digivolving][When Attacking][Once Per Turn] — the A7 combined box (one OPT key).
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_UNDER_OPTION_THEN_USE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MUSK_CARD: CardDef = CardDef {
        number: "T-MUSKC",
        name: "Musketcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A [3M]-TRAIT Option, use cost 4, purple, whose [Main] draws 1 (observable landing).
    static OPT3M: CardDef = CardDef {
        number: "T-OPT3M",
        name: "Musket Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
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
    // A real allowlisted [3M]-TEXT Lv.4 Digimon (Deputymon) for the inherited revive.
    static DEPUTY: CardDef = CardDef {
        number: "BT6-060",
        name: "リボルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MUTANT],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLAIN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A driver: `[Main]` delete instance 1 (fires the inherited [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &MUSK_CARD, &OPT3M, &DEPUTY, &PLAIN4, &PLAIN, &DELETER,
        ])
    }

    fn drive(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let card = options
                        .iter()
                        .position(|card| card == "T-MUSKC")
                        .expect("Musketeer source");
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("original host");
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().expect("opt")]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // Box 1 [On Play]: place the trash [3M]-trait card under a chosen host (bottom) and draw 1.
    #[test]
    fn on_play_places_from_trash_under_host_and_draws() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-083".into()];
        g.players[0].trash = vec!["T-MUSKC".into()];
        g.players[0].battle.push(inst(1, &["T-PLAIN4"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-MUSKC"),
            "placed at the host's stack BOTTOM"
        );
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞");
        assert!(c.players[0].trash.is_empty(), "left the trash");
    }

    // Box 1 [When Digivolving] (effect index 1): the same place-under + ＜Draw 1＞ off a
    // digivolution. Box 2 is simultaneously pending but fail-closed here (no under-Option), so the
    // Picker runs the queue in default order and only box 1 asks anything.
    #[test]
    fn when_digivolving_places_from_trash_under_host_and_draws() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN4"]));
        g.players[0].hand = vec!["BT25-083".into()];
        g.players[0].trash = vec!["T-MUSKC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 digivolve draw + ＜Draw 1＞
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),           // pending picker: default order
                Answer::Indices(vec![0, 1]), // trash card and freshly digivolved host
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec![
                "T-MUSKC".to_string(),
                "T-PLAIN4".to_string(),
                "BT25-083".to_string()
            ],
            "placed at the host's stack BOTTOM, under the digivolution source"
        );
        assert!(c.players[0].trash.is_empty(), "left the trash");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "§8-1-3 digivolve draw + the box's ＜Draw 1＞"
        );
        assert_eq!(c.memory, 6 - 3, "the Purple Lv.4 line cost 3");
    }

    // Box 2 on the attack: the Q6395 line — the Option trashed AS THE COST is itself used, at
    // use cost 4 − 3 = 1.
    #[test]
    fn attack_trashes_under_option_and_uses_it_discounted() {
        let reg = registry();
        let mut g = base();
        // LadyDevimon top with the Option buried beneath it; the trash starts EMPTY.
        g.players[0].battle.push(inst(1, &["T-OPT3M", "BT25-083"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "paid max(4 − 3, 0) = 1 for the discounted use");
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-OPT3M"),
            "the used Option ended in the trash (§9-1-5)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert_eq!(
            host.stack(),
            vec!["BT25-083".to_string()],
            "the under-Option left the stack"
        );
        // The Option's [Main] drew 1 (its observable resolution).
        assert!(
            !c.players[0].hand.is_empty(),
            "the used Option's [Main] resolved"
        );
    }

    #[test]
    fn paid_trash_use_can_be_declined_and_never_moves_through_hand() {
        let reg = registry();
        for accept in [false, true] {
            let mut g = base();
            g.players[0].battle.push(inst(1, &["T-OPT3M", "BT25-083"]));
            g.players[0].hand = vec!["T-OPT3M".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            g.players[1].security = vec!["T-PLAIN".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );

            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.game().players[0].battle[0].stack(),
                vec!["BT25-083".to_string()]
            );
            assert_eq!(e.game().players[0].trash, vec!["T-OPT3M".to_string()]);
            match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min, max, .. } => assert_eq!((min, max), (0, 1)),
                ref other => panic!("expected optional use, got {other:?}"),
            }
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![99])),
                StepResult::AwaitDecision
            );
            e = Engine::restore(e.snapshot(), &reg);
            let r = e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            assert_eq!(drive(&mut e, r), StepResult::Idle);
            assert_eq!(e.committed().memory, if accept { 5 } else { 6 });
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .filter(|c| *c == "T-OPT3M")
                    .count(),
                1
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                if accept { 2 } else { 1 }
            );
            assert!(!e.events().iter().any(|event| matches!(
                event,
                ClientEvent::Moved {
                    from: Zone::Trash,
                    to: Zone::Hand,
                    ..
                }
            )));
        }
    }

    // Q6395: the actual DUAL paid from slot 1 can immediately be used from trash.
    #[test]
    fn actual_085_under_cost_can_be_used_or_declined_after_payment() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt25_085::CARD,
            &crate::cards::card_st1_03::CARD,
        ]);
        for accept in [false, true] {
            let mut g = base();
            g.players[0]
                .battle
                .push(inst(1, &["ST1-03", "BT25-085", "BT25-083"]));
            g.players[0].hand = vec!["BT25-085".into()];
            g.players[0].deck = vec!["ST1-03".into(); 2];
            g.players[1].battle.push(inst(9, &["ST1-03"]));
            g.players[1].security = vec![SecCard::down("ST1-03".into())];
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            assert!(
                legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(COST_GATE.text())
            );
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    assert_eq!(options, &["BT25-085"]);
                    assert_eq!((*min, *max), (1, 1));
                }
                other => panic!("expected DUAL cost, got {other:?}"),
            }
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(USE_PICK.text())
            );
            assert_eq!(
                e.game().players[0].battle[0].stack(),
                ["ST1-03", "BT25-083"]
            );
            assert_eq!(e.game().players[0].trash, ["BT25-085"]);
            assert_eq!(e.game().players[0].hand, ["BT25-085"]);
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    assert_eq!(options, &["BT25-085"]);
                    assert_eq!((*min, *max), (0, 1));
                }
                other => panic!("expected optional DUAL use, got {other:?}"),
            }
            e = Engine::restore(e.snapshot(), &reg);
            let mut r = e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            for _ in 0..8 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, min, .. } if min > 0 => {
                        assert_eq!(options, vec![9], "Fly Bullet deletes the opponent");
                        e.answer_choice(Answer::Iids(vec![9]))
                    }
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        e.answer_choice(Answer::Iids(vec![])) // decline Arts Digivolve
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(vec![]))
                    } // decline placement
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.memory, if accept { 3 } else { 6 }, "use cost 6 minus 3");
            assert_eq!(
                c.players[1].battle.is_empty(),
                accept,
                "the real DUAL Main resolved"
            );
            assert_eq!(c.players[0].battle[0].stack(), ["ST1-03", "BT25-083"]);
            assert_eq!(c.players[0].trash, ["BT25-085"]);
            assert_eq!(
                c.players[0].hand,
                ["BT25-085"],
                "the other copy stays in hand"
            );
            assert!(!e.events().iter().any(|event| matches!(
                event,
                ClientEvent::Moved {
                    from: Zone::Trash,
                    to: Zone::Hand,
                    ..
                }
            )));
        }
    }

    // Box 2 fail-closed: no under-Option anywhere → no gate, the OPT key survives (silent no-op).
    #[test]
    fn no_under_option_is_a_silent_no_op() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN", "BT25-083"])); // a non-Option under-card
        g.players[0].trash = vec!["T-OPT3M".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-OPT3M"),
            "the trash Option untouched"
        );
        assert_eq!(c.memory, 6, "nothing was paid");
    }

    // §15-7-4/-5 (ruling 99): a payable under-Option but NO [3M] Option to use anywhere — the
    // gate is still offered, and answering yes really trashes the under-Option.
    #[test]
    fn the_cost_gate_is_offered_with_no_usable_option() {
        // A plain Option (no [3M] trait) — payable as the cost, never usable as the reward.
        static PLAIN_OPT: CardDef = CardDef {
            number: "T-POPT",
            name: "Plain Option",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_OPT, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-POPT", "BT25-083"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let card = options
                        .iter()
                        .position(|card| card == "T-MUSKC")
                        .expect("Musketeer source");
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("original host");
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing usable");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-POPT"),
            "the cost really was paid"
        );
        assert_eq!(
            c.memory, 6,
            "no Option was used, so nothing further was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited [On Deletion]: play a Lv.≤4 [3M]-TEXT Digimon from the trash for free.
    #[test]
    fn inherited_on_deletion_plays_from_trash_free() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-083", "T-PLAIN4"])); // buried carrier, deleted
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["BT6-060".into(), "T-PLAIN4".into()]; // only Deputymon qualifies
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "BT6-060")),
            "Deputymon played from the trash"
        );
        assert_eq!(c.memory, 6, "free play — no memory moved");
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "Muskemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["BT25-083".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT25-083"),
            "digivolved onto the source"
        );
    }
}
