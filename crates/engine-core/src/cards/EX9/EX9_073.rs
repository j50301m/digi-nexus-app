//! EX9-073 Machinedramon.
//! digimon; black; play cost 12; level 6; DP 12000.
//! Traits: Machine, DM, Ver.5.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3
//! [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 level 5 [Cyborg] or [Ver.5] trait card from your hand or trash as this Digimon's top digivolution card, activate 1 [On Play] effect on the placed card as an effect of this Digimon.[All Turns] When this Digimon would leave the battle area, by trashing its bottom 2 face-down or [Cyborg] trait digivolution cards, it doesn't leave.
//! [Special Play Condition] Assembly -6: 4 level 5 [Cyborg] trait Digimon cards w/different namesWhen this would be played, by placing the specified cards from the trash under it, reduce the play cost.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

fn is_lv5_cyborg(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && crate::card_query::catalog::ex9_073::TRAIT_EXACT_1.matches(&d)
}

/// A Lv.5 [Cyborg] or [Ver.5] card (the hand/trash placement candidate).
fn placeable(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5)
        && (crate::card_query::catalog::ex9_073::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex9_073::TRAIT_EXACT_2.matches(&d))
}

use crate::decision::prompt::catalog::ex9_073::COPY_GATE;
use crate::decision::prompt::catalog::ex9_073::COPY_PICK;
use crate::decision::prompt::catalog::ex9_073::LEAVE_GATE;
use crate::decision::prompt::catalog::ex9_073::LEAVE_PICK;

/// The `[OPT]` copy box (M4): place a Lv.5 [Cyborg]/[Ver.5] card as TOP dvc from hand or trash, then
/// invoke its `[On Play]` as this Digimon's effect.
static COPY_BOX_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COPY_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: placeable,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&COPY_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
                target_iid: me.clone(),
                invocation: EffectInvocation {
                    as_this_effect: Some(me),

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                when: When::OnPlay,
                include_under: false,
                only_bottom: false,
                only_top_under: true, // the just-placed top-under card (M4)
            }]))
        }
    }),
});

/// `[All Turns]` `When::WouldLeave`: optional prevent by trashing 2 face-down or [Cyborg] dvc cards.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::TrashUnderSlots {
            candidates: |ctx| {
                ctx.self_iid
                    .clone()
                    .and_then(|host| ctx.game.instance(&host))
                    .map(|inst| {
                        inst.face_down_under_slots()
                            .chain(
                                inst.under_cards(ctx.registry)
                                    .filter(|(_, d)| {
                                        crate::card_query::catalog::ex9_073::TRAIT_EXACT_1
                                            .matches(d)
                                    })
                                    .map(|(position, _)| position),
                            )
                            .map(|position| (inst.iid(), position))
                            .collect()
                    })
                    .unwrap_or_default()
            },
            count: 2,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-073",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: is_lv5_cyborg,
            count: 4,
        }]),
        distinct_names: true,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 level 5 [Cyborg] or [Ver.5] trait card from your hand or trash as this Digimon's top digivolution card, activate 1 [On Play] effect on the placed card as an effect of this Digimon.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、特徴に「サイボーグ型」/「Ver.5」を持つLv.5のカード1枚をこのデジモンの進化元の上に置くことで、置いたカードの【登場時】効果1つをこのデジモンの効果として発揮する。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，將1張擁有「生化型」/「Ver.5」特徵Lv.5的卡片放置在此數碼寶貝的進化元上面，放置的卡片中1項【登場時】效果將作為此數碼寶貝的效果發揮。",
                "【登场时】【进化时】【攻击时】[每回合1次]可从我方的手牌/废弃区中，将1张拥有“改造型”/“Ver.5”特征的Lv.5卡牌置于此数码宝贝的进化源最上方，并将被放置卡牌的1个【登场时】效果作为此数码宝贝的效果发动。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by trashing its bottom 2 face-down or [Cyborg] trait digivolution cards, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「サイボーグ型」を持つか裏向きのカードを下から2枚破棄することで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元下面，廢除2張擁有「生化型」特徵或背面朝上的卡片，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可从此数码宝贝的进化源中，丢弃拥有“改造型”特征或正面朝下的卡牌中最下方的2张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &COPY_BOX_STAGES,
        };
        &[
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::staged(
                When::WouldLeave,
                StagedEffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &WOULD_LEAVE_STAGES,
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Cyborg] card with an [On Play] that draws — placed + its [On Play] copied.
    static PLACED: CardDef = CardDef {
        number: "T-CYB",
        name: "Cybmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DM],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A black Lv.5 WITHOUT [DM]: it matches only the printed cost-4 line, so no `ChooseMode`.
    static SRC5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    /// Never a placement candidate (not Lv.5, no [Cyborg]/[Ver.5]).
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// Big enough to delete a 12000 Machinedramon in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &PLACED, &SRC5, &VANILLA, &SEC_OPT, &BIG, &BOUNCER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: place the hand [Cyborg] card as the TOP digivolution card, then run ITS [On Play]
    // (draw 1) as Machinedramon's own effect.
    #[test]
    fn on_play_places_and_runs_the_copied_on_play() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-073".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-073"))
            .expect("in play");
        assert_eq!(me.stack(), vec!["T-CYB".to_string(), "EX9-073".to_string()]);
        assert_eq!(
            c.players[0].hand,
            vec!["T-VAN".to_string()],
            "the placed card left the hand and the copied [On Play] drew 1"
        );
        assert!(c.players[0].deck.is_empty());
    }

    // Declining the gate places nothing and runs no copy.
    #[test]
    fn declining_the_gate_places_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-073".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-CYB".to_string()]);
        assert_eq!(c.players[0].deck.len(), 1, "nothing was drawn");
    }

    // No Lv.5 [Cyborg]/[Ver.5] card in hand or trash: the cost is unpayable, so no gate is raised.
    #[test]
    fn no_placeable_card_skips_the_box() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-073".into(), "T-VAN".into()];
        g.players[0].deck = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(e.committed().players[0].deck.len(), 1);
    }

    // [When Digivolving]: the same box off the printed Black-Lv.5 line, paid from the TRASH this time.
    #[test]
    fn when_digivolving_places_from_trash() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX9-073".into()];
        g.players[0].trash = vec!["T-VAN".into(), "T-CYB".into()];
        // 1 for the §8-1-3 digivolve draw + 1 for the copied [On Play] draw.
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still there");
        assert_eq!(
            me.stack(),
            vec![
                "T-B5".to_string(),
                "T-CYB".to_string(),
                "EX9-073".to_string()
            ],
            "the trash card became the TOP digivolution card"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-VAN".to_string()],
            "only the [Cyborg] card was a candidate"
        );
        assert!(c.players[0].deck.is_empty(), "both draws happened");
    }

    // [When Attacking]: the third trigger of the same once-per-turn box.
    #[test]
    fn when_attacking_places_and_copies() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-073"]));
        g.players[0].hand = vec!["T-CYB".into()];
        g.players[0].deck = vec!["T-VAN".into()];
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["T-CYB".to_string(), "EX9-073".to_string()]
        );
        assert_eq!(c.players[0].hand, vec!["T-VAN".to_string()]);
    }

    // An opponent Option that bounces 1 of p0's Digimon to hand (an effect-driven general leave).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[], // colourless test helper — no §4-22 colour requirement
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    // [All Turns] battle deletion prevented: losing the battle would delete Machinedramon; paying
    // 2 [Cyborg] digivolution cards keeps it in play. Re-register effect[3] at
    // `When::WouldLeaveSelf` (the pre-fix state) and this fails — that poll discards `Prevent`.
    #[test]
    fn would_leave_prevents_battle_deletion_by_trashing_two_dvc() {
        let reg = registry();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-CYB", "T-CYB", "EX9-073"]));
        let mut big = inst(2, &["T-BIG"]);
        big.suspended = true; // attackable
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        // Hand/trash hold no Lv.5 [Cyborg]/[Ver.5], so the [When Attacking] copy box asks nothing;
        // the only pauses are the leave gate + the 2-card cost pick.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the leave was prevented");
        assert_eq!(
            me.stack(),
            vec!["EX9-073".to_string()],
            "both dvc were the cost"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-CYB".to_string(), "T-CYB".to_string()]
        );
    }

    // Declining the gate lets the battle deletion proceed normally.
    #[test]
    fn declining_the_leave_gate_lets_the_deletion_proceed() {
        let reg = registry();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-CYB", "T-CYB", "EX9-073"]));
        let mut big = inst(2, &["T-BIG"]);
        big.suspended = true;
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(c.players[0].battle.is_empty(), "deleted in battle");
        assert_eq!(
            c.players[0].trash,
            vec![
                "T-CYB".to_string(),
                "T-CYB".to_string(),
                "EX9-073".to_string()
            ]
        );
    }

    // "Leave the battle area" covers every leave kind: an opponent bounce is prevented too, and the
    // cost pool mixes ONE face-down digivolution card with ONE [Cyborg] under-card (both mapping
    // arms of the pick).
    #[test]
    fn would_leave_prevents_opponent_bounce_with_mixed_cost() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // p1's turn — p1 plays the bouncer
        g.memory = -3;
        let mut me = inst(1, &["T-CYB", "EX9-073"]);
        me.set_facedown_digivolution(vec!["T-VAN".into()]);
        g.players[0].battle.push(me);
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[
                Answer::Iids(vec![1]), // p1 bounces Machinedramon
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // the face-down card + the [Cyborg] under-card
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the bounce was prevented");
        assert_eq!(me.stack(), vec!["EX9-073".to_string()]);
        assert!(me.facedown_digivolution().is_empty());
        assert!(c.players[0].hand.is_empty(), "it did not return to hand");
        assert_eq!(
            c.players[0].trash,
            vec!["T-CYB".to_string(), "T-VAN".to_string()],
            "the [Cyborg] card goes by index first, then the bottom face-down card"
        );
    }
}
