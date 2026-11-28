//! BT21-013 Agunimon（アグニモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / Hybrid / Variable / [Wizard]/[Hero].
//! Digivolve: Red Lv.3: Cost 2. / from a red Tamer: Cost 2 (the spirit line).
//! Effect: [Special Digivolution Condition] [Digivolve] [BurningGreymon]: Cost 0
//!         [When Digivolving] You may place 1 [Hybrid] or [Hero] trait Digimon card from your hand or
//!           trash as this Digimon's bottom digivolution card or under any of your red Tamers with
//!           inherited effects.
//!         [When Attacking] This Digimon may digivolve into a red [Hybrid] or [Hero] trait Digimon card
//!           in the hand with the digivolution cost reduced by 1.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q4522 — the placed-under-a-Tamer card goes to the BOTTOM of the under-Tamer pile. Q6671-Q6676 —
//!      the spirit "digivolve from a Tamer" digivolves from the Tamer AS-IS (NOT treated as a digivolving
//!      Digimon; "when digivolving" doesn't trigger; a "can't digivolve" lock doesn't block it); the
//!      digivolution bonus draw still happens; it can't attack the turn played onto; a Tamer placed under
//!      is a digivolution card (its INHERITED — not [Security] — text is gained).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_013::ATK_GATE;
use crate::decision::prompt::catalog::bt21_013::ATK_PICK;
use crate::decision::prompt::catalog::bt21_013::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt21_013::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_013::PLACE_HOST_PICK;

fn hybrid_or_hero(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_013::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_013::TRAIT_EXACT_2.matches(&d))
}

fn red_hybrid_or_hero(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Red) && hybrid_or_hero(d)
}

/// "a Tamer card with inherited effects" — a Tamer carrying ≥1 INHERITED-scoped box (BT18-011 idiom).
fn tamer_with_inherited(d: &impl CardFacts) -> bool {
    // Q2717's "a Tamer card with inherited effects" — the one has_inherited_box question.
    d.is_tamer_card() && d.has_inherited_box()
}

fn red_tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.has_color(Color::Red) && tamer_with_inherited(&d)
}

fn when_digivolving_place(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Source candidates: hand + trash [Hybrid]/[Hero] Digimon (tagged with their zone + index).
    let mut sources: Vec<(CardZone, usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(hybrid_or_hero) {
                sources.push((CardZone::Hand, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(hybrid_or_hero) {
                sources.push((CardZone::Trash, i, c.clone()));
            }
        }
    }
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let cards: Vec<CardId> = sources.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = sources.iter().map(|(z, _, _)| *z).collect();
        // Host candidates: SELF + your red Tamers with inherited effects.
        let mut hosts: Vec<Iid> = vec![me.clone()];
        {
            for inst in ctx.game.battle(p) {
                if top_card_def(ctx.game, ctx.registry, inst.iid())
                    .is_some_and(|d| red_tamer_with_inherited(&d))
                {
                    hosts.push(inst.iid());
                }
            }
        }
        let Some((selected, host)) = ctx.choose_cards_and_host(
            cards,
            zones,
            (1, 1),
            &hosts,
            false,
            &PLACE_CARD_PICK,
            &PLACE_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, idx, _)) = selected
            .first()
            .and_then(|&position| sources.get(position))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match (zone, host == me) {
            (CardZone::Hand, true) => Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index: idx,
                bottom: true,
            },
            (CardZone::Hand, false) => Op::PlaceUnderTamerFromHand {
                tamer: host,
                hand_indices: vec![idx],
            },
            (CardZone::Trash, true) => Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host: me,
                indices: vec![idx],
                below_top: false, // §4-4-2 bottom
            },
            (CardZone::Trash, false) => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index: idx,
                tamer: host,
            },
            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn when_attacking_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        red_hybrid_or_hero,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATK_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &ATK_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt21_013::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-013",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [BurningGreymon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヴリトラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::HERO],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,
        names: &[],
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place 1 [Hybrid] or [Hero] trait Digimon card from your hand or trash as this Digimon's bottom digivolution card or under any of your red Tamers with inherited effects.",
                "【進化時】自分の手札/トラッシュから、特徴に「ハイブリッド体」/「ヒーロー」を持つデジモンカード1枚をこのデジモンの進化元の下か進化元効果を持つ赤の自分のテイマーの下に置ける。",
                "【進化時】從我方手牌/廢卡區中，可將1張擁有「混合體」/「英雄」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面或我方持有進化元效果的紅色馴獸師下面。",
                "【进化时】可以从我方的手牌/废弃区中，将1张拥有“混合体”/“HERO”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，或我方拥有进化源效果的红色驯兽师下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a red [Hybrid] or [Hero] trait Digimon card in the hand with the digivolution cost reduced by 1.",
                "【アタック時】このデジモンを手札の特徴に「ハイブリッド体」/「ヒーロー」を持つ赤のデジモンカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「混合體」/「英雄」特徵的紅色數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“混合体”/“HERO”特征的红色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_place(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // a [Hybrid]-form Digimon to place under.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // a red [Hero] Lv.5 hand card whose printed line accepts a Lv.4 red source for cost 3.
    static HERO5: CardDef = CardDef {
        number: "T-H5",
        name: "Hero5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HERO],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit: Agunimon digivolves from hand onto a RED Tamer (the printed Lv.3 cost 2).
    #[test]
    fn spirit_evolves_onto_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RT"]));
        g.players[0].hand = vec!["BT21-013".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            reader.can_digivolve(0, 0, 1),
            "onto a red Tamer = legal (spirit)"
        );
    }

    // [When Digivolving]: place a [Hybrid] card from hand under SELF as a bottom dv-card.
    #[test]
    fn when_digivolving_places_hybrid_under_self() {
        let reg = Registry::new(vec![&CARD, &RED3, &HYBRID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R3"])); // a Lv.3 red source
        g.players[0].hand = vec!["BT21-013".into(), "T-HYB".into()];
        g.players[0].deck = vec!["T-R3".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only candidate
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // host = self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_bottom().map(String::as_str),
            Some("T-HYB"),
            "[Hybrid] placed at the bottom"
        );
    }

    // Regression: "your red Tamers with inherited effects" is the Tamer's CURRENT
    // colour. A printed-blue Tamer (with an inherited box) an effect made red (§2-2 gained colour,
    // Q1728) IS a host — the [Hybrid] can be placed under it. (The printed read answered "blue"
    // and offered only self.)
    #[test]
    fn when_digivolving_offers_a_host_tamer_that_is_red_only_by_effect() {
        static BLUE_INH_TAMER: CardDef = CardDef {
            number: "T-BIT",
            name: "Blueinhtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED3, &HYBRID, &BLUE_INH_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R3"]));
        let mut tamer = inst(2, &["T-BIT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT21-013".into(), "T-HYB".into()];
        g.players[0].deck = vec!["T-R3".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 2])], // hand Hybrid + recoloured Tamer host
        );
        let tamer = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack_bottom().map(String::as_str),
            Some("T-HYB"),
            "the Tamer is red NOW ⇒ offered as a host ⇒ the [Hybrid] was placed under it"
        );
    }

    // [When Attacking]: self-digivolve into a red [Hero] hand card, cost 3 − 1 = 2.
    #[test]
    fn when_attacking_digivolves_minus_1() {
        let reg = Registry::new(vec![&CARD, &RED3, &HERO5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // Agunimon on top of a Lv.3 (so its line accepts the Lv.4 source = the carrier).
        g.players[0].battle.push(inst(1, &["T-R3", "BT21-013"]));
        g.players[0].hand = vec!["T-H5".into()];
        g.players[0].deck = vec!["T-R3".into(); 3];
        g.players[1].security = vec!["T-R3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.processing_label.as_ref().or(e
                .decision()
                .unwrap()
                .prompt
                .label
                .as_ref()),
            Some(ATK_GATE.text())
        );
        assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
        let mut declined = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert_eq!(declined.committed().players[0].hand, [HERO5.number]);
        assert_eq!(
            declined.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert!(declined.committed().players[0].battle[0].suspended);
        assert_eq!(declined.committed().memory, 8);
        assert_eq!(declined.committed().next_digivolve_discount, 0);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 6, "printed 3 minus local 1 paid");
        assert_eq!(c.next_digivolve_discount, 0);
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack_top().map(String::as_str),
            Some("T-H5"),
            "digivolved into the red [Hero] card"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT21-013".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 2, "the spirit line cost 2");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT21-013"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
