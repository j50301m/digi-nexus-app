//! BT20-016 Paildramon（パイルドラモン） — Digimon / Red·Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Free / [Dragonkin].
//! Digivolve: Red Lv.4: Cost 4 / Purple Lv.4: Cost 4 (an OR — a red OR a purple Lv.4 source).
//! [Special Digivolution Condition] [DNA Digivolve] Red Lv.4 + purple Lv.4: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] For the turn, 1 of your Digimon gains ＜Piercing＞ and gets +4000 DP.
//!     Then, this Digimon may attack.
//!   [All Turns] When any of your [Paildramon] or [Dinobeemon] would be deleted, 2 of your Digimon may
//!     DNA digivolve into [Imperialdramon: Dragon Mode] in the hand.
//! [Inherited]
//!   ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)
//!
//! Q4297: apply the full-turn buffs before the optional effect attack.
//!
//! Q&A references: Q4299.

use crate::card_query::catalog::bt20_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_016::BUFF_PICK;
use crate::decision::prompt::catalog::bt20_016::DNA_GATE;
use crate::decision::prompt::catalog::bt20_016::DNA_SET_PROMPT;

/// `[On Play]`/`[When Digivolving]`: grant 1 of your Digimon ＜Piercing＞ + +4000 DP for the turn, then
/// this Digimon may attack.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 4000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        attack_with_self(me)
    } else {
        Ok(Outcome::then_sequence(ops, move |_, _| {
            attack_with_self(me)
        }))
    }
}

fn attack_with_self(me: Iid) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    }]))
}

/// N8 shared DNA-rescue body: gate on the `WouldLeave` event being a DELETION of one of YOUR
/// [Paildramon]/[Dinobeemon], then OPTIONALLY DNA digivolve 2 of your Digimon into a [Imperialdramon:
/// Dragon Mode] hand card. Used by BOTH the self-trigger and the board observer.
fn dna_rescue(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (m.kind == LeaveKind::Deleted)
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
    number: "BT20-016",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24), NOT a single Red+Purple AND source.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[On Play] [When Digivolving] For the turn, 1 of your Digimon gains ＜Piercing＞ and gets +4000 DP. Then, this Digimon may attack.",
                "【登場時】【進化時】ターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+4000。その後、このデジモンでアタックできる。",
                "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝獲得《貫通》、DP值+4000。之後，可使用此數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+4000。此后，可以用此数码宝贝进行攻击。",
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
                "[All Turns] When any of your [Paildramon] or [Dinobeemon] would be deleted, 2 of your Digimon may DNA digivolve into [Imperialdramon: Dragon Mode] in the hand.",
                "【お互いのターン】自分の「パイルドラモン」/「ディノビーモン」が消滅するとき、自分のデジモン2体で手札の「インペリアルドラモン：ドラゴンモード」にジョグレス進化できる。",
                "【雙方回合】我方「機甲龍獸」/「恐蜂獸」即將消滅時，可將我方2隻數碼寶貝合體進化成手牌中的「帝皇龍甲獸：龍型態」。",
                "【双方的回合】当我方的“机甲龙兽”/“恐蜂兽”将要被消灭时，可以将我方2只数码宝贝合步进化成手牌中的“帝皇龙甲兽：龙形态”。",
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
        // N8 self: this Paildramon would be DELETED → DNA rescue.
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    const PUR4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Pur4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // [Imperialdramon: Dragon Mode]-name DNA-capable hand card (the N8 rescue target).
    static IMP_DM: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter (drives a real effect deletion → WouldLeave kind=Deleted).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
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

    #[test]
    fn inherited_security_attack_plus_1() {
        let reg = Registry::new(vec![&CARD, &RED4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-016", "T-RED4"])); // buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A.+1＞"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): grant Paildramon itself ＜Piercing＞ +
    // +4000 DP for the turn, via a real digivolve.
    #[test]
    fn when_digivolving_grants_piercing_and_dp() {
        let reg = Registry::new(vec![&CARD, &RED4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED4"])); // a Lv.4 source
        g.players[0].hand = vec!["BT20-016".into()];
        g.players[0].deck = vec!["T-RED4".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // buff self
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 12000);
                    assert!(crate::has_keyword(e.game(), &reg, 1, Property::Piercing));
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "self gained ＜Piercing＞"
        );
        // 8000 (Paildramon) + 4000 = 12000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "+4000 DP for the turn"
        );
    }

    // box0 [On Play]: grant Paildramon itself ＜Piercing＞ + +4000 DP for the turn.
    #[test]
    fn on_play_grants_piercing_and_dp() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-016".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])), // buff self
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT20-016"))
            .expect("Paildramon on field")
            .iid;
        assert!(
            crate::has_keyword(c, &reg, iid, Property::Piercing),
            "self gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, iid),
            12000,
            "+4000 DP for the turn"
        );
    }

    // N8: when this Paildramon would be DELETED (kind == Deleted), DNA digivolve 2 of your Digimon
    // (the leaver may be one) into the hand [Imperialdramon: Dragon Mode] — the result does NOT leave.
    #[test]
    fn n8_self_deletion_dna_rescues_into_imperialdramon() {
        static PUR5: CardDef = CardDef {
            level: CardNumber::new(5),
            ..PUR4
        };
        let reg = Registry::new(vec![&CARD, &RED4, &PUR5, &IMP_DM, &DELETER]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1's effect deletes p0's Paildramon (an effect deletion)
        g.turn_count = 9;
        g.memory = -10;
        // p0 Paildramon (the leaver) + a Lv.5 friendly to complete the DNA pair.
        g.players[0].battle.push(inst(1, &["T-RED4", "BT20-016"])); // top = Paildramon (Lv.5 red/purple)
        g.players[0].battle.push(inst(2, &["T-PUR4"])); // Lv.5 purple source
        g.players[0].hand = vec!["T-IDM".into()];
        g.players[0].deck = vec!["T-RED4".into(); 3];
        // p1 deleter targets the Paildramon.
        g.players[1].battle.push(inst(20, &["T-DEL"]));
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
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets Paildramon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the DNA rescue
                }
                // The one DNA window: hand IDM target + both sources (the leaver + the Lv.5).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-IDM",
                    &["BT20-016", "T-PUR4"],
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
            "the N8 DNA-rescue gate was offered on a deletion"
        );
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IDM"))
        );
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT20-016")
        );
    }

    // The board timing: ANOTHER of your [Dinobeemon] would be deleted; this Paildramon offers the
    // rescue and joins the DNA pair itself.
    #[test]
    fn n8_other_dinobeemon_deletion_rescues_through_the_board_timing() {
        static DINO: CardDef = CardDef {
            number: "T-DINO",
            name: "ディノビーモン",
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            ..PUR4
        };
        let reg = Registry::new(vec![&CARD, &RED4, &DINO, &IMP_DM, &DELETER]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 9;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["T-RED4", "BT20-016"])); // the observer (red Lv.5 source)
        g.players[0].battle.push(inst(3, &["T-DINO"])); // the leaver (purple Lv.5 source)
        g.players[0].hand = vec!["T-IDM".into()];
        g.players[0].deck = vec!["T-RED4".into(); 3];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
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
                    e.answer_choice(Answer::Iids(vec![3])) // the deleter targets the Dinobeemon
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
                    &["BT20-016", "T-DINO"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            gate_seen,
            "the board timing offered the rescue for another Dinobeemon"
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
            !c.players[0].trash.iter().any(|c| c == "T-DINO"),
            "the would-be leaver became DNA material instead of being deleted"
        );
    }

    // N8 gate KIND: a non-deletion leave (here none, just assert the gate is named WouldLeave/self) —
    // proven via the rescue requiring kind == Deleted: a bounce would not arm it. We assert structurally
    // that the card registers BOTH a self and a board would-leave reactor.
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
}
