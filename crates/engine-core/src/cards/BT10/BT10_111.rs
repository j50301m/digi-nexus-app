//! BT10-111 Shoutmon (King Version)（シャウトモン キングVer.） — Red Digimon, Lv.4, DP 4000, play cost 5, Champion, Data,
//!         [Mini Dragon]/[Xros Heart].
//! (NOTE: the dump lists Lv.3, which is WRONG — and not because one face overwrote another: the
//!  official card list reports Lv.3 on BOTH faces, so no cross-face comparison can ever raise this
//!  card. The printed card is the source. `world.digimoncard.com/images/cardlist/card/BT10-111.png`
//!  reads `Lv. 4` on the name row; the Lv.3 on the left edge is the DIGIVOLVE COST panel — from
//!  Lv.3, cost 2 — which is the requirement quoted below, not this card's own level.)
//! Digivolve: Red Lv.3: Cost 2.
//! Rule: The name of this card/Digimon is also treated as [Shoutmon].
//! Effect: [On Play] You may return 1 card with a DigiXros requirement from your trash to your hand.
//!         When you would DigiXros this turn, this Digimon may replace 1 of the DigiXros requirements.
//!         ＜Material Save 1＞ (When this Digimon would be deleted, you may place 1 card in this
//!         Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!         Tamers.)
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/[Xros Heart] in traits.
//! Inherited: [Your Turn] While this Digimon has [Shoutmon] in its name, it gets +2000 DP.
//! Security: (none)

use crate::card_query::catalog::bt10_111 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_111::RETURN_PICK;
// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt10_111::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt10_111::MATERIAL_SAVE_PROMPT;

/// `[On Play]`: optionally return a DigiXros-requirement card from the trash to hand, THEN grant the
/// M9b "may replace 1 DigiXros requirement this turn" wildcard permission to this Digimon.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may return 1 card with a DigiXros requirement from your trash to your hand."
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| !d.digixros().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            && let Some((trash_idx, _)) = cands.get(j).cloned()
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            });
        }
    }
    // "When you would DigiXros this turn, this Digimon may replace 1 of the DigiXros requirements."
    // (M9b: grant the one-turn wildcard permission to self — unconditional.)
    if let Some(me) = ctx.self_iid.clone() {
        ops.push(Op::GrantXrosWildcard { iid: me });
    }
    Ok(Outcome::Sequence(ops))
}

/// ＜Material Save 1＞: when this would be deleted, save 1 matching under-card under a Tamer.
fn material_save_box(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 1, &MAT_SAVE_GATE, &MATERIAL_SAVE_PROMPT)
}

/// inherited `[Your Turn]` +2000 DP while this Digimon's name has [Shoutmon] (alias-aware).
fn inherited_shoutmon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-111",
    name: "シャウトモン キングVer.",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
    also_named: &["シャウトモン"],
    properties: &[Property::MaterialSave(1)],
    // DigiXros-2: 1 [Xros Heart]-trait Digimon slot.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["クロスハート"],
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may return 1 card with a DigiXros requirement from your trash to your hand. When you would DigiXros this turn, this Digimon may replace 1 of the DigiXros requirements.",
                "【登場時】自分のトラッシュから、デジクロス条件を持つカード1枚を手札に戻せる。このターンの間、自分がデジクロスするとき、このデジモンはデジクロス条件1枚の代わりにできる。",
                "【登場時】從我方廢卡區中，可將1張持有數碼合體條件的卡片放回手牌。此回合內，我方進行數碼合體時，此數碼寶貝可以替換1張數碼合體條件。",
                "【登场时】可以从我方的废弃区中，将1张拥有数码合体条件的卡牌放回到手牌中。本回合中，当我方将要数码合体时，此数码宝贝可以代替数码合体条件中的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 1＞ (When this Digimon would be deleted, you may place 1 card in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ1≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード1枚を自分のテイマー1体の下に置ける）",
                "《儲存資料1》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的1張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存-1》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的1张进化源卡牌置于我方1张驯兽师的下方）",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_box(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_shoutmon_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Xros Heart]-trait Digimon (a DigiXros material).
    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A DigiXros-requirement card sitting in the trash (the [On Play] return target).
    static XROS_CARD: CardDef = CardDef {
        number: "T-XROS",
        name: "シャウトモンX4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::XROS_HEART],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                traits: &["クロスハート"],
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Redドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer carrying the same trait — the line reads "1 Digimon card w/[Xros Heart]", so the trait
    // alone is not enough (§9-1-1: a card type is only what the face names).
    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "XrosHeartTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // also_named: the card is treated as [Shoutmon].
    #[test]
    fn also_named_shoutmon() {
        assert!(
            crate::test_name_is(&CARD, "シャウトモン"),
            "name alias [Shoutmon] (Q2042)"
        );
        assert!(
            crate::test_name_is(&CARD, "シャウトモン キングVer."),
            "printed name still matches"
        );
    }

    // The slot asks for a Digimon CARD with the trait: a Tamer that shares the trait is not a
    // material, so the DigiXros is a no-op and nothing is paid.
    #[test]
    fn digixros_rejects_a_tamer_that_shares_the_trait() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        // The Tamer sits in hand: the battle-area path already refuses a non-Digimon instance, so
        // the hand is where the slot's own card type has to do the work.
        g.players[0].hand = vec!["BT10-111".into(), "T-XHT".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Hand(1)],
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-111")),
            "a Tamer with [Xros Heart] does not fit a Digimon-card slot → no DigiXros"
        );
        assert_eq!(c.memory, before, "no cost paid (the DigiXros was a no-op)");
    }

    // DigiXros-2: place an [Xros Heart] material under it → cost 5 − 2 = 3.
    #[test]
    fn digixros_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT10-111".into()];
        g.players[0].battle = vec![inst(1, &["T-XH"])];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Battle(1)],
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before - e.committed().memory,
            3,
            "DigiXros -2: 5 − 2 = 3 paid"
        );
    }

    // [On Play]: return a DigiXros-requirement card from the trash to the hand.
    #[test]
    fn on_play_returns_digixros_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &XROS_CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT10-111".into()];
        g.players[0].trash = vec!["T-SRC3".into(), "T-XROS".into()]; // only T-XROS has a digixros req
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().all(|c| c == "T-XROS"),
                        "only DigiXros-req cards offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XROS"),
            "DigiXros card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-XROS"),
            "left the trash"
        );
    }

    // [On Play] M9b: grants the one-turn DigiXros-wildcard permission to itself.
    #[test]
    fn on_play_grants_xros_wildcard_to_self() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT10-111".into()];
        let mut e = Engine::new(g, &reg);
        // Empty trash → no return gate; the [On Play] just grants the wildcard.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let king = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-111"))
            .expect("Shoutmon King on field");
        assert!(
            king.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::XrosWildcard),
            "the one-turn DigiXros wildcard permission was granted to self"
        );
    }

    // A1 (review): `[On Play]` is a SELF-trigger — it must NOT re-fire when ANOTHER
    // Digimon is played later while Shoutmon King is on the field. With the bug (`When::WhenPlayed`,
    // a broadcast observer) the trash-return prompt would re-offer and a SECOND `XrosWildcard` buff
    // would be granted on each subsequent play. Revert `When::OnPlay` → `When::WhenPlayed` to fail.
    #[test]
    fn on_play_does_not_refire_when_another_digimon_is_played() {
        let reg = Registry::new(vec![&CARD, &XH, &XROS_CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        // Shoutmon King already on the field; a [Xros Heart] Digimon (XH) + a DigiXros-req card
        // (XROS_CARD) in hand — the latter sitting in the trash would re-offer the return prompt if
        // the broadcast bug were present.
        g.players[0].battle = vec![inst(1, &["BT10-111"])];
        g.players[0].hand = vec!["T-XH".into()];
        g.players[0].trash = vec!["T-XROS".into()]; // a DigiXros-req card → the return candidate
        let mut e = Engine::new(g, &reg);
        // Play a DIFFERENT [Xros Heart] Digimon (NOT Shoutmon King).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut prompts = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            prompts += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        // The self-trigger does not re-fire → NO decision was offered (the return gate / pick belong
        // to Shoutmon King's own [On Play], which already resolved when it entered earlier).
        assert_eq!(
            prompts, 0,
            "[On Play] did NOT re-offer its trash-return prompt on another play"
        );
        let c = e.committed();
        let king = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-111"))
            .expect("Shoutmon King still on field");
        // Shoutmon King carries NO XrosWildcard buff (its own [On Play] already resolved/aged out in
        // a prior turn; the second play must not grant a fresh one).
        assert!(
            !king
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::XrosWildcard),
            "no second XrosWildcard buff was granted by another Digimon's play"
        );
        // The DigiXros-req card stays in the trash (the return gate never re-fired).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-XROS"),
            "trash-return did not re-fire"
        );
    }

    // ＜Material Save 1＞: when this would be deleted, save 1 matching under-card under a Tamer.
    #[test]
    fn material_save_places_matching_under_card_under_tamer() {
        // An external delete of Shoutmon King fires its ＜Material Save＞ window.
        fn delete_first_opp(ctx: &Ctx) -> RunResult {
            let opp = 1 - ctx.controller;
            let iid = ctx.game.battle(opp).next().map(|i| i.iid());
            Ok(match iid {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }]),
                None => crate::OutcomeData::Nothing,
            })
        }
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            // Red so p1's Red T-XH satisfies the §4-22 colour requirement (a Blue option would be
            // illegal — p1 has no Blue source).
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_first_opp(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XH, &TAMER, &DELETER]);
        // p1 deletes p0's Shoutmon King.
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-XH", "BT10-111"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(3, &["T-XH"])); // p1 §4-22 Red colour source for the option
        g.players[1].hand = vec!["T-DEL".into()];
        // Drive: the Material Save window is p0's; p0 chooses to save the [Xros Heart] under-card.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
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
                // The §16-21 gate over the whole ＜Material Save＞ processing.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Shoutmon King is deleted (non-preventing save), but the [Xros Heart] under-card was saved
        // under the Tamer (iid 2), not trashed.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoutmon King deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer alive");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "the [Xros Heart] under-card was saved under the Tamer"
        );
    }

    // inherited [Your Turn] +2000 DP while name has [Shoutmon] (it is itself a [Shoutmon] via alias).
    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Shoutmon King is buried under a Lv.5 top? No — easier: a top whose name has [Shoutmon].
        // Use Shoutmon King itself as the inherited carrier UNDER a non-Shoutmon top: the persistent
        // reads the TOP card's name, so put a [Shoutmon]-named card on top.
        g.players[0].battle.push(inst(1, &["BT10-111", "T-SRC3"])); // King buried, Reddramon top (no Shoutmon)
        g.turn = 0;
        // Top is Reddramon (no [Shoutmon]) → no inherited buff (the buried King's inherited box reads
        // the carrier's TOP name).
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no buff when top name lacks [Shoutmon]"
        );
        // The inherited box only fires while the King is a DIGIVOLUTION card (buried). Bury a King
        // under a [Shoutmon]-named top (another King via the alias) → the top gets +2000 on your turn.
        let mut g2 = Game::new();
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.players[0]
            .battle
            .push(inst(2, &["BT10-111", "BT10-111"])); // King carrier over a King source
        g2.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 2, 6000);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 2),
            6000,
            "base 4000 + 2000 (top name has [Shoutmon])"
        );
        g2.turn = 1; // [Your Turn] only
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 2),
            4000,
            "no buff on the opponent's turn"
        );
    }
}
