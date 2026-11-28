//! EX10-033 Pyramidimon（ピラミディモン） — Digimon / Black / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.5: Cost 3 (printed same-colour cost-area line).
//! [Effect]
//!   ＜Fragment《3》＞ (When this Digimon would be deleted, by trashing any 3 of its digivolution
//!     cards, it isn't deleted.)
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may place up to 3 [Mineral] or [Rock]
//!     trait cards from your trash as this Digimon's bottom digivolution cards.
//!   [When Digivolving] [When Attacking] By trashing up to 3 [Mineral] or [Rock] trait cards from any
//!     of your Digimon's digivolution cards, to 1 of your opponent's Digimon, reduce the play cost by
//!     2 until their turn ends for each card trashed.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q2647, Q5094, Q5095, Q5096, Q5097, Q5098, Q5099, §15-4, §16-37.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_033::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_033::PLACE_PICK;
use crate::decision::prompt::catalog::ex10_033::TARGET_PICK;
use crate::decision::prompt::catalog::ex10_033::TRASH_GATE;
use crate::decision::prompt::catalog::ex10_033::TRASH_PICK;

/// Whether `d` carries the [Mineral] or [Rock] trait.
fn is_mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_033::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_033::TRAIT_EXACT_2.matches(&d)
}

/// effect[0]/[1] `[When Digivolving]`/`[When Attacking][OPT]`: place up to 3 [Mineral]/[Rock] cards
/// from the trash as this Digimon's bottom digivolution cards.
fn place_from_trash(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let trash_indices: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| is_mineral_or_rock(&d)))
        .map(|(i, _)| i)
        .collect();
    if trash_indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        // "up to 3" — a mass pick (label only, no per-card gate). Q5096: once activated, place ≥1.
        let opts: Vec<CardId> = trash_indices
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let picks =
            ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 1, 3, &PLACE_PICK), &[])?;
        let chosen: Vec<usize> = picks
            .iter()
            .filter_map(|&j| trash_indices.get(j).copied())
            .collect();
        if chosen.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            player: p,
            host: me,
            indices: chosen,
            below_top: false, // BOTTOM digivolution cards
            order: PlacementOrder::Selected,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[2]/[3] `[When Digivolving]`/`[When Attacking]`: by trashing up to 3 [Mineral]/[Rock] dv
/// cards from ANY of your Digimon, reduce 1 opp Digimon's play cost by `2 * count` until their turn
/// ends.
static TRASH_REDUCE_PLAY_COST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| is_mineral_or_rock(&d)),
        count: CostCardCount::UpTo(3),
        prompt: &TRASH_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        let dur = until_their_turn_end(ctx);
        let trashed = applied.count(0) as i32;
        if trashed == 0 {
            return Ok(Outcome::Nothing); // nothing went: the cost was not performed
        }
        // The target is chosen after the cost, on the post-trash board.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyPlayCost {
            iid: target,
            delta: -2 * trashed,
            duration: dur,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-033",
    name: "ピラミディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Fragment { count: 3 }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may place up to 3 [Mineral] or [Rock] trait cards from your trash as this Digimon's bottom digivolution cards.",
                "【進化時】【アタック時】[ターンに1回]自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード3枚までをこのデジモンの進化元の下に置ける。",
                "【進化時】【攻擊時】［每回合1次］從我方廢卡區中，可將至多3張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面。",
                "【进化时】【攻击时】[每回合1次]可以从我方的废弃区中，将最多3张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing up to 3 [Mineral] or [Rock] trait cards from any of your Digimon's digivolution cards, to 1 of your opponent's Digimon, reduce the play cost by 2 until their turn ends for each card trashed.",
                "【進化時】【アタック時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚までを破棄することで、相手のターン終了まで、相手のデジモン1体を破棄した1枚ごとに、登場コスト-2。",
                "【進化時】【攻擊時】從我方數碼寶貝的進化元中，廢除至多3張擁有「礦物型」/「礦石型」特徵的卡片，在對方回合結束前，每廢除1張卡片，對方1隻數碼寶貝登場消耗值-2。",
                "【进化时】【攻击时】可从我方数码宝贝的进化源中，丢弃最多3张拥有“矿物型”/“矿石型”特征的卡牌，直到对方的回合结束为止，每丢弃1张，对方1只数码宝贝的登场费用-2。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| place_from_trash(ctx),
        };
        &[
            // effect[0]/[1] [When Digivolving]/[When Attacking][OPT] place up to 3 from trash.
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            // effect[2]/[3] [When Digivolving]/[When Attacking] trash-up-to-3 → scaled play-cost reduction.
            Effect::staged(
                When::WhenDigivolving,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &TRASH_REDUCE_PLAY_COST_STAGES,
                },
            ),
            Effect::staged(
                When::WhenAttacking,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &TRASH_REDUCE_PLAY_COST_STAGES,
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mineral] Lv.4 dv card.
    static MIN4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    // A [Rock] Lv.3 dv card.
    static ROCK3: CardDef = CardDef {
        number: "T-RCK3",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A NON-[Mineral]/[Rock] dv card.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (the play-cost target) with a real play cost.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // The printed Black Lv.5 digivolve source (NOT [Mineral]/[Rock] itself).
    static SRC_B5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.digivolve.len(), 1, "only the printed Black Lv.5 line");
        assert!(CARD.properties.contains(&Property::Fragment { count: 3 }));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"鉱物型")
                && CARD
                    .traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>()
                    .contains(&"リベレイター")
        );
        assert_eq!(CARD.effects.len(), 4);
    }

    // effect[2] [When Digivolving] engine-driven: trash 2 [Mineral]/[Rock] dv cards (cross-stack,
    // here both under the SAME host) → reduce an opp Digimon's play cost by 2*2 = 4 until their turn
    // ends. The trash is EMPTY, so the sibling effect[0] (place-from-trash) probes as not-live and
    // resolves silently — this is the lone live pending, no `ChoosePendingEffect` needed.
    // A digivolution card that bars effects from trashing it (the [X Antibody] inherited
    // clause shape, `UnderCardGuard::NameIs`), trait-matched so it is still a cost candidate.
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-GRD",
        name: "Guardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Guardmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-4: do not offer a known protected card as part of the selected cost.
    #[test]
    fn a_guarded_card_is_not_offered_and_one_payable_card_reduces_cost() {
        let reg = Registry::new(vec![
            &CARD,
            &MIN4,
            &ROCK3,
            &PLAIN,
            &OPP,
            &SRC_B5,
            &GUARDED_UNDER,
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-033".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-GRD", "T-PLN", "T-B5"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_payment = false;
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![10]),
            ],
            |decision| {
                if let DecisionKind::ChooseCards { options, max, .. } =
                    decision.kind.selection_kind()
                {
                    saw_payment = true;
                    assert_eq!(
                        options,
                        &vec!["T-MIN4".to_owned()],
                        "only the payable source is offered"
                    );
                    assert_eq!(*max, 1);
                }
            },
        );
        assert!(saw_payment, "the actual payment decision was inspected");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert!(
            host.stack().iter().any(|x| x == "T-GRD"),
            "the guarded digivolution card stayed in the stack"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            4,
            "one chosen card paid in full ⇒ −2"
        );
    }

    // Q5098 permits multiple hosts; §15-7-4 excludes the unpayable host's card.
    #[test]
    fn a_protected_host_is_not_offered_beside_another_payable_host() {
        let reg = Registry::new(vec![&CARD, &MIN4, &PLAIN, &OPP, &SRC_B5, &GUARDED_UNDER]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-033".into()];
        g.players[0].battle.push(inst(1, &["T-GRD", "T-B5"])); // host 1: only a guarded pick
        g.players[0].battle.push(inst(2, &["T-MIN4", "T-PLN"])); // host 2: a card that can go
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_payment = false;
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![10]),
            ],
            |decision| {
                if let DecisionKind::ChooseCards { options, max, .. } =
                    decision.kind.selection_kind()
                {
                    saw_payment = true;
                    assert_eq!(
                        options,
                        &vec!["T-MIN4".to_owned()],
                        "only the payable host supplies a choice"
                    );
                    assert_eq!(*max, 1);
                }
            },
        );
        assert!(saw_payment, "the actual payment decision was inspected");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack().iter().any(|x| x == "T-GRD")),
            "the guarded card stayed under host 1"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && !i.stack().iter().any(|x| x == "T-MIN4")),
            "host 2's card was trashed"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            4,
            "only the payable host supplied the chosen card ⇒ −2"
        );
    }

    #[test]
    fn when_digivolving_engine_trashes_two_reduces_play_cost_by_four() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &OPP, &SRC_B5]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost (3)
        g.players[0].hand = vec!["EX10-033".into()];
        // The digivolve source, pre-seeded with 2 eligible under-cards (idx 0,1) + a plain one
        // (idx 2, ineligible) beneath its own top (idx 3).
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-RCK3", "T-PLN", "T-B5"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the opp target (play cost 6)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // trash the 2 eligible under-cards
                Answer::Iids(vec![10]), // target the opp Digimon
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec![
                "T-PLN".to_string(),
                "T-B5".to_string(),
                "EX10-033".to_string()
            ],
            "the 2 [Mineral]/[Rock] under-cards were trashed, the plain one and the top stayed"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MIN4".to_string())
                && c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &"T-RCK3".to_string()),
            "the trashed dv cards landed in the trash, got {:?}",
            c.players[0].trash
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            2,
            "the opp's play cost (6) reduced by 2*2 = 4"
        );
    }

    // effect[0] [When Digivolving] engine-driven: place up to 3 [Mineral]/[Rock] cards from the trash
    // as bottom dv cards (Q5095 — a Digi-Egg qualifies; here Digimon cards). The digivolve source
    // carries no [Mineral]/[Rock] under-card, so the sibling effect[2] (trash-for-reduction) probes
    // as not-live (no cross-stack candidate) and resolves silently.
    #[test]
    fn when_digivolving_engine_places_from_trash_as_bottom_dv() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &SRC_B5]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost (3)
        g.players[0].hand = vec!["EX10-033".into()];
        g.players[0].battle.push(inst(1, &["T-B5"])); // the digivolve source (not [Mineral]/[Rock])
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // place both eligible (the plain isn't in the pool)
                // The placement fed this Digimon two [Mineral]/[Rock] digivolution cards, so the
                // sibling trash-for-reduction box is now payable and offers its own gate — decline.
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack().len(),
            4,
            "2 trash cards were placed as bottom dv cards under [T-B5, EX10-033], got {:?}",
            host.stack()
        );
        assert!(
            host.stack().contains(&"T-MIN4".to_string())
                && host.stack().contains(&"T-RCK3".to_string()),
            "both eligible cards landed as digivolution cards, got {:?}",
            host.stack()
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string()],
            "only the ineligible plain card remains in the trash"
        );
    }

    // box #1 [When Attacking]: place up to 3 [Mineral]/[Rock] cards from the trash as this Digimon's
    // bottom dv cards, via a real attack.
    #[test]
    fn when_attacking_places_from_trash_as_bottom_dv() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN]);
        let mut g = base_game();
        let mut pyra = inst(1, &["EX10-033"]);
        pyra.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(pyra);
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        g.players[1].security = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                // The placement made the sibling trash-for-reduction box payable — decline its gate.
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            host.stack().contains(&"T-MIN4".to_string())
                && host.stack().contains(&"T-RCK3".to_string()),
            "both eligible cards were placed as bottom digivolution cards, got {:?}",
            host.stack()
        );
    }

    // box #3 [When Attacking]: trash up to 3 [Mineral]/[Rock] dv cards → reduce an opp Digimon's play
    // cost by 2 per card, via a real attack.
    #[test]
    fn when_attacking_trashes_two_reduces_play_cost_by_four() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &OPP]);
        let mut g = base_game();
        let mut pyra = inst(1, &["T-MIN4", "T-RCK3", "T-PLN", "EX10-033"]);
        pyra.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(pyra);
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            2,
            "the opp's play cost (6) reduced by 2*2 = 4"
        );
    }

    // effect[2] Q5099: with NO [Mineral]/[Rock] digivolution card anywhere the cost cannot be paid,
    // so the effect is never offered. A live effect[2] would open its activation gate; `act_scripted`
    // fails on a pause the script did not name, which is what makes that observable at all.
    #[test]
    fn no_reduction_without_a_cost_candidate() {
        let reg = Registry::new(vec![&CARD, &MIN4, &PLAIN, &OPP, &SRC_B5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-033".into()];
        // Under-cards after digivolving: [T-PLN, T-B5] — neither is [Mineral]/[Rock].
        g.players[0].battle.push(inst(1, &["T-PLN", "T-B5"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)], // trash is empty (effect[0] dead) and no candidate exists (effect[2] dead)
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            6,
            "no candidate to pay the 'by' cost, so the opp's play cost is untouched"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec![
                "T-PLN".to_string(),
                "T-B5".to_string(),
                "EX10-033".to_string()
            ],
            "and nothing was trashed off the stack"
        );
    }

    // §15-7-5: a [Mineral] digivolution card IS available but the opponent has no Digimon to spend
    // it on — the gate is still offered, and saying yes really trashes the card.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &MIN4, &PLAIN, &OPP, &SRC_B5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-033".into()];
        // Under-cards after digivolving: [T-MIN4, T-B5] — T-MIN4 IS a cost candidate.
        g.players[0].battle.push(inst(1, &["T-MIN4", "T-B5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-MIN4".to_string()],
            "the cost really was paid — the [Mineral] digivolution card is in the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // effect[0]: the trash holds a card, just not a [Mineral]/[Rock] one — so the place effect is not
    // offered at all. The lone variable here is the trash's trait eligibility: the sibling effect[2]
    // is held off by a source stack with no under-card of its own.
    #[test]
    fn place_skips_without_eligible_trash() {
        let reg = Registry::new(vec![&CARD, &MIN4, &PLAIN, &OPP, &SRC_B5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-033".into()];
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].trash = vec!["T-PLN".into()]; // present, but not [Mineral]/[Rock]
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string()],
            "the ineligible card stayed in the trash — it was never a candidate to place"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec!["T-B5".to_string(), "EX10-033".to_string()],
            "and no bottom digivolution card was added"
        );
    }
}
