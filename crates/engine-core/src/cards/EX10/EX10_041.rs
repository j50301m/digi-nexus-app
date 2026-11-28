//! Q5122: direct effect-trash from deck/security triggers; reveal-then-trash does not.
//! Q2965: the standard purple/yellow evolution condition is an OR.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_041::GRANT_PICK;
use crate::decision::prompt::catalog::ex10_041::SEC_COST_GATE;

/// Grant 1 opponent Digimon ＜Security A. -1＞ until the end of their turn (the deck/security-trash
/// reactor's shared body). Skipped if the opponent has no Digimon.
fn grant_sec_atk_down(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

/// Deck-trash self-reactor (`ActiveAt::Deck`): when this card is effect-trashed from the deck.
fn when_trashed_from_deck(ctx: &Ctx) -> RunResult {
    let Event::DeckTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    grant_sec_atk_down(ctx)
}

/// Security box (`ActiveAt::Security`): reached ONLY via `security_effects_on_effect_trash` with an
/// `Event::SecurityRemoved` carrier (a direct effect-trash of this card from security — Q5122). No
/// printed `[Security]` effect, so no §13 reveal-check route.
fn when_trashed_from_security(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    grant_sec_atk_down(ctx)
}

/// `[On Play][When Digivolving]`: by trashing your top security card, mill your deck 2 and all opp
/// Digimon −3000 for the turn. §15-7-2 fail-closed: no own security card ⇒ the whole box is skipped.
const ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let me = ctx.controller;
        if ctx.game.security_len(me) == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SEC_COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let me = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::TrashTopDeck { player: me, n: 2 }],
                |ctx, _applied| {
                    let ops = vec![Op::AddTimedDigimonAura {
                        controller: ctx.controller,
                        dp: -3000,
                        restriction: None,
                        max_digivolution_cards: None,
                        max_level: None,
                        suspended: None,
                        side: AuraSide::Opponent,
                        duration: Duration::ThisTurn,
                    }];
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-041",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    security_effects_on_effect_trash: true,
    digivolve: &[
        // Printed Purple·Yellow Lv.3 line: purple OR yellow (Q2965,).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Evil] trait: Cost 2 (colourless).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["小悪魔型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top security card, trash the top 2 cards of your deck and all of your opponent's Digimon get -3000 DP for the turn.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、自分のデッキの上から2枚破棄し、ターン終了まで、相手のデジモン全てをDP-3000。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，並從我方卡組最上面廢除2張卡片，在回合結束前，對方全數數碼寶貝的DP值-3000。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，并丢弃我方卡组最上方的2张卡牌，且直到回合结束为止，对方所有数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from the deck or security stack, give 1 of your opponent's Digimon ＜Security A. -1＞ until their turn ends.",
                "このカードがデッキかセキュリティから効果で破棄されたとき、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "這張卡片因效果而從卡組或安全區中被廢除時，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "当此卡牌因效果从卡组或安防区中被丢弃时，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_trashed_from_deck(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_trashed_from_security(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
    ],
    // Inherited ＜Barrier＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon that mills the top of p0's deck (Wizardmon is the deck top).
    static DECK_MILLER: CardDef = CardDef {
        number: "T-DMILL",
        name: "DeckMiller",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashTopDeck { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon that effect-trashes the top of p0's security (Wizardmon on top of security).
    static SEC_MILLER: CardDef = CardDef {
        number: "T-SMILL",
        name: "SecMiller",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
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
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 4);
        assert!(
            CARD.security_effects_on_effect_trash,
            "reacts to a direct effect-trash from security"
        );
        // Printed Purple/Yellow Lv.3 cost-3 line — a colour list in ONE slot is an OR (Q2965,
        // ), so two single-colour lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3),
            "printed Purple Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3),
            "printed Yellow Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors.is_empty() && r.traits == ["小悪魔型"] && r.cost == 2),
            "SDC [Evil] Lv.3 cost-2 line"
        );
        assert_eq!(CARD.effects.len(), 4);
        assert!(
            CARD.persistent
                .iter()
                .any(|p| p.active_at == ActiveAt::Inherited),
            "inherited ＜Barrier＞"
        );
    }

    // Inherited ＜Barrier＞: live while Wizardmon is a digivolution card under an attacker.
    #[test]
    fn inherited_grants_barrier() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-041", "T-OPP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // effect[0]: an effect trashes Wizardmon from p0's DECK → 1 of p0's opponent's (p1's) Digimon
    // gains ＜Security A. -1＞. The trashing effect is p1's [Main] (its owner is irrelevant — the
    // reactor keys off Wizardmon's OWNER p0).
    #[test]
    fn deck_trash_grants_sec_atk_down() {
        let reg = Registry::new(vec![&CARD, &OPP, &DECK_MILLER]);
        let mut g = base();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.memory = -3; // p1-side memory so p1's turn stays stable (no memory-based turn end)
        g.players[0].deck = vec!["EX10-041".into()]; // Wizardmon on top of p0's deck
        g.players[1].battle.push(inst(9, &["T-DMILL"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // p0's opponent's Digimon (the grantee)
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![11]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].deck.iter().any(|x| x == "EX10-041"),
            "Wizardmon was milled from the deck"
        );
        assert!(
            crate::has_keyword(c, &reg, 11, Property::SecurityAttack(-1)),
            "the chosen opponent Digimon received ＜Security A. -1＞"
        );
    }

    // effect[1]: an effect trashes Wizardmon from p0's SECURITY → 1 of p1's Digimon gains ＜Sec A. -1＞.
    #[test]
    fn security_trash_grants_sec_atk_down() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_MILLER]);
        let mut g = base();
        g.turn = 1; // p1's turn
        g.memory = -3; // p1-side memory so p1's turn stays stable (no memory-based turn end)
        g.players[0].security = vec!["EX10-041".into()]; // Wizardmon on top of p0's security
        g.players[1].battle.push(inst(9, &["T-SMILL"])); // p1's [Main] effect-trashes p0's security
        g.players[1].battle.push(inst(11, &["T-OPP"])); // the grantee (p0's opponent's Digimon)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].security.iter().any(|s| s == "EX10-041"),
            "Wizardmon was trashed from security"
        );
        assert!(
            crate::has_keyword(c, &reg, 11, Property::SecurityAttack(-1)),
            "the opponent Digimon received ＜Security A. -1＞"
        );
    }

    // [On Play]: by trashing the top security card, mill deck 2 + all opp Digimon −3000. Pure `run`.
    #[test]
    fn on_play_trashes_security_mills_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-041"]));
        g.players[0].security = vec!["S".into()];
        g.players[0].deck = vec!["D".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // pay the security cost
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-041".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[2].test_run(&ctx).expect("no pause"));
        assert!(
            matches!(
                ops.first(),
                Some(crate::OpData::TrashSecurityTop { player: 0, n: 1 })
            ),
            "trashes own top security first"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashTopDeck { player: 0, n: 2 })),
            "mills own deck 2"
        );
        assert!(
            ops.iter().any(|op| matches!(
                op,
                crate::OpData::AddTimedDigimonAura {
                    controller: 0,
                    side: AuraSide::Opponent,
                    dp: -3000,
                    duration: crate::DurationData::ThisTurn,
                    ..
                }
            )),
            "opponent-wide -3000 DP period effect"
        );
    }

    // box #2 [On Play] (real drive): by trashing the top security card, mill deck 2 and all opp
    // Digimon get -3000 for the turn.
    #[test]
    fn on_play_real_trashes_security_mills_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.memory = 5; // exactly the play cost — stays on p0's side after paying (turn doesn't flip)
        g.players[0].hand = vec!["EX10-041".into()];
        g.players[0].security = vec!["S".into()];
        g.players[0].deck = vec!["D".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(c.players[0].security.is_empty(), "own top security trashed");
        assert_eq!(c.players[0].deck.len(), 1, "own deck milled 2");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "the opponent Digimon lost 3000 DP (5000 -> 2000) for the turn"
        );
    }

    // box #3 [When Digivolving] (real drive): the same body, via a real digivolve.
    #[test]
    fn when_digivolving_real_trashes_security_mills_and_debuffs() {
        // A Lv.3 [Evil]-trait source (the SDC cost-2 line accepts it — no colour requirement).
        static SRC3_EVIL: CardDef = CardDef {
            number: "T-SRC3E",
            name: "Src3Evilmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::EVIL],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3_EVIL, &OPP]);
        let mut g = base();
        g.memory = 2; // exactly the SDC line's cost — stays on p0's side after paying
        g.players[0].battle.push(inst(1, &["T-SRC3E"])); // the digivolve source
        g.players[0].hand = vec!["EX10-041".into()];
        g.players[0].deck = vec!["D".into(); 3];
        g.players[0].security = vec!["S".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].security.is_empty(), "own top security trashed");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "the opponent Digimon lost 3000 DP from [When Digivolving]"
        );
    }

    // [On Play] REVERT-PROOF: no own security card → the cost is unpayable → whole box skipped.
    #[test]
    fn on_play_no_op_without_security() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-041"]));
        g.players[0].deck = vec!["D".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-041".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no own security → unpayable → no-op"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
