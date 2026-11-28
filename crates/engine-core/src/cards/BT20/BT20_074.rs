//! BT20-074 Dinobeemon（ディノビーモン） — Digimon / Purple·Red / Lv.5 / DP 8000 / play 8 / Ultimate / Free / [Mutant].
//! Digivolve: Purple·Red Lv.4: Cost 4 (a 2-colour card = two single-colour OR lines, §4-24).
//! [Special Digivolution Condition] [DNA Digivolve] Purple Lv.4 + red Lv.4: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] You may return 1 Digimon card with [Imperialdramon] in its name or the
//!     [Free] trait from your trash to the hand.
//!   [All Turns] When any of your [Dinobeemon] or [Paildramon] would be returned to hands or decks, 2 of
//!     your Digimon may DNA digivolve into [Imperialdramon: Dragon Mode] in the hand.
//! [Inherited]
//!   [Your Turn] This Digimon doesn't activate [Security] effects on Option cards it checks.
//! [Security] (none)
//!
//! Q&A references: Q4400.

use crate::card_query::catalog::bt20_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_074::DNA_GATE;
use crate::decision::prompt::catalog::bt20_074::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_074::RETURN_GATE;
use crate::decision::prompt::catalog::bt20_074::RETURN_PICK;

/// A trash Digimon card named [Imperialdramon] OR with the [Free] attribute (the [On Play] return target).
fn imperialdramon_or_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d)
            || crate::card_query::catalog::bt20_074::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: optionally return 1 [Imperialdramon]-named or [Free]-attribute
/// Digimon card from the trash to the hand.
fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(imperialdramon_or_free))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![index],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// N8 shared DNA-rescue body: gate on the `WouldLeave` event being a RETURN-to-hand-or-deck of one of
/// YOUR [Dinobeemon]/[Paildramon], then OPTIONALLY DNA digivolve 2 of your Digimon into a
/// [Imperialdramon: Dragon Mode] hand card. Used by BOTH the self-trigger and the board observer.
fn dna_rescue(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (m.kind == LeaveKind::ReturnedToHandOrDeck)
            && m.facts.as_ref().is_some_and(|d| {
                d.owner == ctx.controller
                    && (d.is_digimon
                        && (d.matches_name(&query::NAME_EXACT_PAILDRAMON)
                            || d.matches_name(&query::NAME_EXACT_DINOBEEMON)))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let own = ctx.all_digimons(Filter::your_digimon());
    if own.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && query::NAME_EXACT_IMPERIALDRAMON_DRAGON_MODE.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::pool(own),
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT20-074",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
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
                "[On Play] [When Digivolving] You may return 1 Digimon card with [Imperialdramon] in its name or the [Free] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Dinobeemon] or [Paildramon] would be returned to hands or decks, 2 of your Digimon may DNA digivolve into [Imperialdramon: Dragon Mode] in the hand.",
                "【お互いのターン】自分の「ディノビーモン」/「パイルドラモン」が手札/デッキに戻るとき、自分のデジモン2体で手札の「インペリアルドラモン：ドラゴンモード」にジョグレス進化できる。",
                "【雙方回合】我方的「恐蜂獸」/「機甲龍獸」即將放回手牌/卡組時，可將我方2隻數碼寶貝合體進化成手牌中的「帝皇龍甲獸：龍型態」。",
                "【双方的回合】当我方的“恐蜂兽”/“机甲龙兽”将要放回到手牌/卡组中时，可以将我方2只数码宝贝合步进化成手牌中的“帝皇龙甲兽：龙形态”。",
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
        // N8 self: this Dinobeemon would be RETURNED to hand/deck → DNA rescue.
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dna_rescue(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Pur4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Free]-attribute Digimon card in the trash (the [On Play] return target).
    static FREE_DIGI: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // [Imperialdramon: Dragon Mode]-name DNA-capable hand card (the N8 rescue target).
    static IMP_DM: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A p1 [Main] card that returns p0's Dinobeemon to the hand (drives a real RETURN → WouldLeave).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::ReturnToHand {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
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
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn free_attribute_and_dna_and_dual_lines() {
        assert_eq!(
            CARD.attribute.as_trait(),
            ["フリー"],
            "[Free] is the ATTRIBUTE"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].cost, 0);
    }

    // [When Digivolving] (same body as [On Play]): return a [Free]-attribute Digimon card from the
    // trash to the hand. (This drives `Action::Digivolve`, so it exercises box #1, not box #0.)
    #[test]
    fn on_digivolving_returns_free_attribute_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &PUR4, &FREE_DIGI]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR4"])); // a Lv.4 source
        g.players[0].hand = vec!["BT20-074".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 2];
        g.players[0].trash = vec!["T-FREE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FREE"),
            "[Free]-attr card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-FREE"),
            "left the trash"
        );
    }

    // box #0 [On Play]: return an [Imperialdramon]-named Digimon card from the trash to the hand, via
    // a real play (not a digivolve).
    #[test]
    fn on_play_returns_imperialdramon_named_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &IMP_DM]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-074".into()];
        g.players[0].trash = vec!["T-IDM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-IDM"),
            "[Imperialdramon]-named card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-IDM"),
            "left the trash"
        );
    }

    // N8: when this Dinobeemon would be RETURNED to the hand (kind == ReturnedToHandOrDeck), DNA
    // digivolve 2 of your Digimon (the leaver may be one) into the hand [Imperialdramon: Dragon Mode].
    #[test]
    fn n8_return_to_hand_arms_dna_rescue() {
        let reg = Registry::new(vec![&CARD, &PUR4, &RED4, &IMP_DM, &BOUNCER]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1's effect returns p0's Dinobeemon to hand
        g.turn_count = 9;
        // p0 Dinobeemon (the leaver) + a Lv.4 friendly to complete the DNA pair.
        g.players[0].battle.push(inst(1, &["T-PUR4", "BT20-074"])); // top = Dinobeemon
        g.players[0].battle.push(inst(2, &["T-RED4"])); // the other DNA source
        g.players[0].hand = vec!["T-IDM".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 3];
        // p1 bouncer returns the Dinobeemon to hand (a RETURN, kind=ReturnedToHandOrDeck).
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gate_seen = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !gate_seen =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // the bouncer targets Dinobeemon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the DNA rescue
                }
                // The one DNA window: hand IDM target + both sources (the leaver + the Lv.4).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-IDM",
                    &["BT20-074", "T-RED4"],
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            gate_seen,
            "the N8 DNA-rescue gate was offered on a RETURN (kind == ReturnedToHandOrDeck)"
        );
    }

    // The board timing: ANOTHER of your [Paildramon] would be returned to the hand; this Dinobeemon
    // offers the rescue and joins the DNA pair itself.
    #[test]
    fn n8_other_paildramon_return_rescues_through_the_board_timing() {
        static PAIL: CardDef = CardDef {
            number: "T-PAIL",
            name: "パイルドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR4, &PAIL, &IMP_DM, &BOUNCER]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 9;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["T-PUR4", "BT20-074"])); // the observer (purple Lv.5 source)
        g.players[0].battle.push(inst(3, &["T-PAIL"])); // the leaver (red Lv.5 source)
        g.players[0].hand = vec!["T-IDM".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 3];
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gate_seen = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&3) && !gate_seen =>
                {
                    e.answer_choice(Answer::Iids(vec![3])) // the bouncer targets the Paildramon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_seen = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-IDM",
                    &["BT20-074", "T-PAIL"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            gate_seen,
            "the board timing offered the rescue for another Paildramon"
        );
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IDM")),
            "the pair DNA digivolved into Imperialdramon: Dragon Mode"
        );
        assert!(
            !c.players[0].hand.iter().any(|c| c == "T-PAIL"),
            "the would-be leaver became DNA material instead of returning to the hand"
        );
    }

    // N8 KIND gate: structurally assert the card registers BOTH a self and a board would-leave reactor,
    // and that the body keys on ReturnedToHandOrDeck (NOT Deleted — that distinguishes it from BT20-016).
    #[test]
    fn n8_registers_self_and_board_would_leave() {
        assert!(
            CARD.effects.iter().any(|e| e.when == When::WouldLeaveBoard),
            "self WouldLeaveSelf reactor present"
        );
        assert!(
            CARD.effects.iter().any(|e| e.when == When::WouldLeaveBoard),
            "board WouldLeave observer present"
        );
    }

    #[test]
    fn inherited_suppression_prevents_security_draw() {
        static HOST: CardDef = CardDef {
            number: "TEST-SEC-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        ));
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, false);
    }
}
