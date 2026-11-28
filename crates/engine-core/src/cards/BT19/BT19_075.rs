//! BT19-075 MoonMillenniummon（ムーンミレニアモン） — Digimon / Purple / Lv.7 / DP 15000 / play 15 / Mega / Virus /
//!   [Wicked God].
//! Digivolve: Purple Lv.6: Cost 5.
//! Special Digivolution Condition: [Digivolve] [Millenniummon]: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Your opponent trashes cards in their hand until they have 5 left.
//!     For every 2 this effect trashed, delete 1 of your opponent's Tamers.
//!   [All Turns] When this Digimon would leave the battle area, by deleting 1 of your [Composite] trait
//!     Digimon, it doesn't leave.
//!   [All Turns] [Once Per Turn] When other Digimon or Tamers are deleted, trash your opponent's top
//!     security card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3135 — the opponent (not the MoonMillenniummon player) chooses which cards in their hand to
//!   trash for the [On Play]/[When Digivolving] effect.
//!
//! References: §15-7, §15-8-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_075::DELETE_TAMER_PICK;
use crate::decision::prompt::catalog::bt19_075::LEAVE_GATE;
use crate::decision::prompt::catalog::bt19_075::LEAVE_PICK;
use crate::decision::prompt::catalog::bt19_075::OPP_TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: the opponent trashes down to 5 (Q3135 — opp chooses), then
/// delete `floor(trashed / 2)` of the opponent's Tamers.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let to_trash = ctx.game.hand_len(opp).saturating_sub(5);
    if to_trash == 0 {
        return Ok(Outcome::Nothing);
    }
    let n = to_trash.min(u8::MAX as usize) as u8;
    // Q3135: the OPPONENT chooses which of their own hand cards to trash (chooser = opp).
    let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, n, n, &OPP_TRASH_PICK)?;
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: opp,
            indices,
        }],
        move |ctx, applied| {
            // "For every 2 this effect trashed, delete 1 of your opponent's Tamers" — counted on
            // the cards the trash really took.
            let tamer_kills = applied.count(0) / 2;
            if tamer_kills == 0 {
                return Ok(Outcome::Nothing);
            }
            let opp_tamers: Vec<Iid> = ctx
                .game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid())
                .collect();
            if opp_tamers.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ≤ `tamer_kills` (capped to the opponent's Tamer count) — the controller picks which.
            let cap = (tamer_kills.min(opp_tamers.len())).min(u8::MAX as usize) as u8;
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx.pick_from_iids_prompt(opp_tamers, cap, cap, &DELETE_TAMER_PICK)?,
                }
                .into_ops(),
            ))
        },
    ))
}

/// `[All Turns]` self-leave replacement: by deleting 1 of your [Composite] trait Digimon, this
/// Digimon doesn't leave (a §15-8-5 prevent on `When::WouldLeave`).
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // A SELF-replacement only: the board-observer sweep also delivers `WouldLeave` to OTHER instances.
        if iid != me {
            return false;
        }
        // "1 of your [Composite] trait Digimon" — exclude self (deleting the leaving Digimon to save it is
        // nonsensical; MoonMillenniummon carries [Wicked God], not [Composite], so this is just defensive).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(
                    Filter::your_digimon()
                        .with_trait(&crate::card_query::catalog::bt19_075::TRAIT_EXACT_1)
                        .exclude(Some(me)),
                )
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[All Turns][Once Per Turn]`: when ANY OTHER Digimon or Tamer (either side, not self) is deleted,
/// trash the opponent's top security card.
fn on_other_deleted_trash_security(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon || f.is_tamer)
    }) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    if ctx.game.security_len(opp) == 0 {
        return Ok(Outcome::Nothing); // nothing to trash
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-075",
    name: "ムーンミレニアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Millenniummon]: Cost 2 (bare-bracket name line).
        DigivolveReq {
            name_exact: Some("ミレニアモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WICKED_GOD],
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
                "[On Play] [When Digivolving] Your opponent trashes cards in their hand until they have 5 left. For every 2 this effect trashed, delete 1 of your opponent's Tamers.",
                "【登場時】【進化時】相手は自身の手札が5枚になるように手札を破棄する。この効果で破棄した2枚ごとに、相手のテイマー1体を消滅させる。",
                "【登場時】【進化時】對方廢除自身的手牌使手牌剩下5張。以此效果每廢除2張卡片，消滅對方1隻馴獸師。",
                "【登场时】【进化时】对方丢弃其手牌直到变成5张。通过此效果每丢弃2张，消灭对方的1张驯兽师。",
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
                "[All Turns] When this Digimon would leave the battle area, by deleting 1 of your [Composite] trait Digimon, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、特徴に「合成型」を持つ自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，消滅我方1隻擁有「合成型」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可消灭我方1只拥有“合成型”特征的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon or Tamers are deleted, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]他のデジモン/テイマーが消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］其他數碼寶貝/馴獸師消滅時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当其它的数码宝贝/驯兽师被消灭时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MILLEN: CardDef = CardDef {
        number: "T-MIL",
        name: "ミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A friendly [Composite] Digimon — the would-leave cost.
    static COMPOSITE: CardDef = CardDef {
        number: "T-COMP",
        name: "Compmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn name_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ミレニアモン") && r.cost == 2)
        );
    }

    // [When Digivolving] (Q3135): opp hand 9 → trashes down to 5 (4 trashed) → delete floor(4/2)=2 opp
    // Tamers. The opp chooses which hand cards to trash.
    #[test]
    fn opp_trashes_to_five_then_deletes_tamers_per_two() {
        let reg = Registry::new(vec![&CARD, &MILLEN, &OPP_TAMER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MIL"])); // a [Millenniummon] to digivolve onto
        g.players[0].hand = vec!["BT19-075".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].hand = vec!["T-FILL".into(); 9]; // 9 in hand → trash 4 to reach 5
        g.players[1].battle.push(inst(20, &["T-OTM"])); // 2 opp Tamers (both deletable: 4 trashed / 2 = 2)
        g.players[1].battle.push(inst(21, &["T-OTM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_hand_pick = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The Millenniummon source matches BOTH the printed Purple Lv.6 line (cost 5) and the
                // special name_exact line (cost 2), so §8-1-2-1 asks which to use — take the cost-2 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { max, .. } if !saw_hand_pick => {
                    saw_hand_pick = true;
                    assert_eq!(max, 4, "opp must trash exactly 4 (9 → 5)");
                    e.answer_choice(Answer::Indices((0..4).collect()))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&20) && options.contains(&21),
                        "both opp Tamers are targets"
                    );
                    e.answer_choice(Answer::Iids(vec![20, 21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 5, "opponent trashed down to 5");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 || i.iid == 21),
            "both opp Tamers deleted (4/2 = 2)"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_opp_trashes_to_five_then_deletes_tamers_per_two() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 15;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-075".into()];
        g.players[1].hand = vec!["T-FILL".into(); 9]; // 9 in hand → trash 4 to reach 5
        g.players[1].battle.push(inst(20, &["T-OTM"])); // 2 opp Tamers (both deletable: 4 trashed / 2 = 2)
        g.players[1].battle.push(inst(21, &["T-OTM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_hand_pick = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { max, .. } if !saw_hand_pick => {
                    saw_hand_pick = true;
                    assert_eq!(max, 4, "opp must trash exactly 4 (9 → 5)");
                    e.answer_choice(Answer::Indices((0..4).collect()))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&20) && options.contains(&21),
                        "both opp Tamers are targets"
                    );
                    e.answer_choice(Answer::Iids(vec![20, 21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 5, "opponent trashed down to 5");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 || i.iid == 21),
            "both opp Tamers deleted (4/2 = 2) via [On Play]"
        );
    }

    // [All Turns] would-leave: an opponent effect deleting MoonMillenniummon is PREVENTED by deleting a
    // friendly [Composite] Digimon.
    #[test]
    fn would_leave_prevented_by_deleting_composite() {
        // A p1 Digimon whose [Main] deletes p0's MoonMillenniummon (iid 1).
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &KILLER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-075"])); // the would-leave target
        g.players[0].battle.push(inst(2, &["T-COMP"])); // the [Composite] cost
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // box-2 might trash opp sec on the cost-delete
        g.players[1].battle.push(inst(20, &["T-KILL"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "MoonMillenniummon didn't leave (prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Composite] Digimon paid the cost"
        );
    }

    // [All Turns][OPT] box-3: when another Digimon is deleted, trash the opponent's top security card.
    #[test]
    fn other_deletion_trashes_opponent_security() {
        // A p0 Digimon whose [Main] deletes a separate friendly Digimon (iid 3) → fires box-3.
        static SELFKILL: CardDef = CardDef {
            number: "T-SK",
            name: "Selfkillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OPTION: CardDef = CardDef {
            number: "T-DELETED-OPTION",
            card_type: CardType::Option,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SELFKILL, &FILLER, &OPTION]);
        for target in [FILLER.number, OPTION.number] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 12;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT19-075"])); // MoonMillenniummon (box-3 reactor)
            g.players[0].battle.push(inst(2, &["T-SK"])); // the deleter
            g.players[0].battle.push(inst(3, &[target]));
            if target == OPTION.number {
                g.players[0].battle[2].buffs_mut().push(Buff::rule(
                    BuffKind::TreatTamerAsDigimon { dp: 3000 },
                    crate::DurationData::ThisTurn,
                ));
            } // the OTHER Digimon to be deleted
            g.players[1].security = vec![
                SecCard::down("T-FILL".into()),
                SecCard::down("T-FILL".into()),
            ];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(true));
            }
            let c = e.committed();
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 3),
                "the other Digimon was deleted"
            );
            assert_eq!(
                c.players[1].security.len(),
                1,
                "box-3 trashed the opponent's top security (2 → 1)"
            );
        }
    }

    // §15-7-2 (Q5599): the [Composite] Digimon meant to pay can't be deleted by effects, so
    // the cost goes unpaid and MoonMillenniummon leaves after all.
    #[test]
    fn an_undeletable_composite_lets_the_leave_through() {
        static KILLER2: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &KILLER2, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-075"]));
        let mut sac = inst(2, &["T-COMP"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-KILL"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Composite] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — MoonMillenniummon left"
        );
    }
}
