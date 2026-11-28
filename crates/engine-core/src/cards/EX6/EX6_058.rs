//! EX6-058 Creepymon（デーモン）.
//! Q3796: a deleted Digimon without a level cannot supply a mill count.
//! Q3798: the leaving card is not yet in trash during its WouldLeave effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_058::LOWEST_DP_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // Effective DP is the axis (§15-12: buffs are folded into `effective_dp`).
    let lowest = CardNumber::lowest(ids.iter().map(|i| ctx.dp(i)));
    if !lowest.exists() {
        return Ok(Outcome::Nothing); // opponent has no Digimon
    }
    let tied: Vec<Iid> = ids.into_iter().filter(|i| ctx.dp(i) == lowest).collect();
    let target = match tied.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(tied, 1, 1, &LOWEST_DP_PICK)?
            .into_iter()
            .next(),
    };
    let Some(iid) = target else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::DeleteWithFacts {
            iid: iid.clone(),
            read: DeletedFactKind::Level,
        }],
        move |ctx, applied| {
            let level = applied.deleted_level(iid);
            if !level.exists() {
                return Ok(Outcome::Nothing);
            }
            let deck_len = ctx.game.deck_len(p);
            Ok(Outcome::trash_top_deck_amount(
                p,
                level.capped(deck_len.min(u8::MAX as usize) as u8),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-058",
    name: "デーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // "Purple·Red Lv.5: Cost 4" — a 2-colour card's requirement satisfied by a Lv.5 source of
        // EITHER colour (§4-24 OR), so two single-colour lines (the ST10-04 convention).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with the lowest DP. Trash as many cards from the top of your deck as the level of the Digimon this effect deleted.",
                "【登場時】【進化時】最もDPの低い相手のデジモン1体を消滅させる。この効果で消滅したデジモンのLv.の数値分、自分のデッキの上から破棄する。",
                "【登場時】【進化時】消滅對方1隻DP值最低的數碼寶貝。從我方卡組最上面廢除和以此效果消滅的數碼寶貝的Lv.數值相同張數的卡片。",
                "【登场时】【进化时】消灭对方1只DP最低的数码宝贝。丢弃我方卡组最上方张数为通过此效果消灭的数码宝贝Lv.数值的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by battle, place 1 [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area.",
                "【お互いのターン】このデジモンがバトル以外でバトルエリアを離れるとき、自分のトラッシュから、特徴に「七大魔王」を持つカード1枚を育成エリアの自分の「大罪の門」の進化元の下に置く。",
                "【雙方回合】此數碼寶貝因對戰以外的原因離開戰鬥區時，從我方廢卡區中，將1張擁有「七大魔王」特徵的卡片放置在我方育成區「大罪之門」的進化元下面。",
                "【双方的回合】当此数码宝贝因战斗以外的方式将要离开战斗区时，从我方的废弃区中，将1张拥有“七大魔王”特征的卡牌置于我方养成区中“大罪之门”的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        // [All Turns] would-leave-self (not by battle): place 1 [Seven Great Demon Lords] card from
        // the trash under the controller's [Gate of Deadly Sins] in breeding. Shared Demon-Lord box.
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    demon_lord_leave_to_gate(
                        ctx,
                        &crate::card_query::catalog::ex6_058::NAME_EXACT_1,
                        &crate::card_query::catalog::ex6_058::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 purple source to digivolve Creepymon from (fires [When Digivolving]).
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-OPPLO",
        name: "Oppmon Low",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-OPPHI",
        name: "Oppmon High",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static OPP_LEVELLESS: CardDef = CardDef {
        number: "T-OPPLL",
        name: "Oppmon Levelless",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::ABSENT,
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &OPP_LO,
            &OPP_HI,
            &OPP_LEVELLESS,
            &FILLER,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    /// Drain a run to Idle, feeding the lowest-DP delete pick with `delete_pick` and declining any
    /// other yes/no. Returns the committed game.
    fn drive_to_idle(
        e: &mut Engine,
        mut r: StepResult,
        delete_pick: Vec<crate::Iid>,
    ) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&LOWEST_DP_PICK) => {
                    e.answer_choice(Answer::Iids(delete_pick.clone()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        r
    }

    // The §8-1-3 digivolve draw removes 1 card from the deck top BEFORE the [When Digivolving] mill,
    // so `deck_before - deck_after` = this draw + the mill. Tests digivolve, so isolate the mill.
    const DIGIVOLVE_DRAW: usize = 1;

    // A [Seven Great Demon Lords] card in the trash + the breeding [Gate of Deadly Sins] host + a
    // [Main] deleter — the would-leave box's board.
    static SGDL_TRASH: CardDef = CardDef {
        number: "T-SGDL",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static GATE_EGG: CardDef = CardDef {
        number: "T-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    // [On Play] (effect index 0): the same lowest-DP delete + level mill off a from-hand play (no
    // §8-1-3 draw on this path, so the deck delta is the mill alone).
    #[test]
    fn on_play_deletes_lowest_dp_and_mills_its_level() {
        let reg = reg();
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[1].battle = vec![inst(2, &["T-OPPLO"]), inst(3, &["T-OPPHI"])];
        for _ in 0..10 {
            g.players[0].deck.push("T-FILL".into());
        }
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            // The lowest-DP tier holds exactly one Digimon, so the pick is forced and nothing is asked.
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the lowest-DP (3000) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the higher-DP opponent survived"
        );
        assert_eq!(c.players[0].deck.len(), 6, "trashed 4 — the deleted level");
        assert_eq!(c.memory, 10 - 12, "the printed play cost was paid");
    }

    // (Q3796's family): the lowest-DP target is a Lv.4 that can't be deleted by effects —
    // it is chosen (forced), survives, and there is no "Digimon this effect deleted" ⇒ 0 cards
    // trashed, not 4.
    #[test]
    fn a_surviving_target_mills_nothing() {
        static IMMLO: CardDef = CardDef {
            number: "T-IMMLO",
            name: "Immunelowmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMLO, &OPP_HI, &FILLER]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[1].battle = vec![inst(2, &["T-IMMLO"]), inst(3, &["T-OPPHI"])];
        for _ in 0..10 {
            g.players[0].deck.push("T-FILL".into());
        }
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the immune lowest-DP target survives"
        );
        assert_eq!(
            c.players[0].deck.len(),
            10,
            "nothing was deleted by this effect ⇒ nothing milled"
        );
    }

    // [All Turns] would-leave (effect index 2) END-TO-END: an effect deletion (not a battle) places
    // an SGDL from the trash under the [Gate of Deadly Sins] in the breeding area.
    #[test]
    fn effect_deletion_places_sgdl_under_the_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL_TRASH, &GATE_EGG, &DELETER]);
        let mut g = base();
        g.players[0].battle = vec![inst(1, &["EX6-058"]), inst(9, &["T-DEL"])];
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Creepymon left the battle area"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SGDL".to_string(), "T-GATE".to_string()]),
            "the trash SGDL became the Gate's BOTTOM digivolution card"
        );
    }

    // box0: digivolve into Creepymon → delete the lowest-DP opponent (unique) and trash its LEVEL
    // (4) from the deck top.
    #[test]
    fn deletes_lowest_dp_and_mills_its_level() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[1].battle = vec![inst(2, &["T-OPPLO"]), inst(3, &["T-OPPHI"])];
        for _ in 0..10 {
            g.players[0].deck.push("T-FILL".into());
        }
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            drive_to_idle(&mut e, r, vec![2]),
            StepResult::Idle,
            "resolved to idle"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "lowest-DP (3000) opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "higher-DP opponent survived"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len() - DIGIVOLVE_DRAW,
            4,
            "trashed 4 (level of the deleted) from the deck top"
        );
    }

    // box0 Q3796: a level-less deleted Digimon trashes 0 cards from the deck.
    #[test]
    fn levelless_deleted_trashes_zero() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        // The level-less opponent (DP 1000) is the unique lowest-DP target.
        g.players[1].battle = vec![inst(2, &["T-OPPLL"]), inst(3, &["T-OPPHI"])];
        for _ in 0..10 {
            g.players[0].deck.push("T-FILL".into());
        }
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(drive_to_idle(&mut e, r, vec![2]), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "level-less (DP 1000) opponent deleted"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len() - DIGIVOLVE_DRAW,
            0,
            "no cards trashed for a level-less deleted (Q3796)"
        );
    }

    // box0: no opponent Digimon → the delete/mill is a clean no-op (still resolves to idle).
    #[test]
    fn no_opponent_digimon_noop() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        for _ in 0..5 {
            g.players[0].deck.push("T-FILL".into());
        }
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(drive_to_idle(&mut e, r, vec![]), StepResult::Idle);
        assert_eq!(
            deck_before - e.committed().players[0].deck.len() - DIGIVOLVE_DRAW,
            0,
            "no target → no mill"
        );
    }

    #[test]
    fn has_blocker_and_demon_lord_leave_box() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.effects.iter().any(|e| e.when == When::WouldLeaveSelf));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"七大魔王")
        );
    }

    #[test]
    fn mill_uses_the_level_after_immediate_de_digivolution() {
        static CHANGING: CardDef = CardDef {
            number: "T-CHANGING",
            name: "Changing",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.self_iid.clone().expect("subject"),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CHANGING, &OPP_LO, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-058".into()];
        g.players[0].deck = vec!["T-FILL".into(); 10];
        g.players[1]
            .battle
            .push(inst(2, &["T-OPPLO", "T-CHANGING"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            assert!(matches!(
                e.decision().expect("de-digivolve count").kind,
                DecisionKind::ChooseNumber { .. }
            ));
            e = Engine::restore(e.snapshot(), &reg);
            r = e.answer_choice(Answer::Number(1));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(
            e.committed().players[0].deck.len(),
            6,
            "the actual deleted level was 4, not the selected level 6"
        );
        assert!(
            e.committed().players[1]
                .trash
                .iter()
                .any(|c| c == "T-OPPLO")
        );
    }
}
