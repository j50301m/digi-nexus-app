//! EX12-076 Susanoomon.
//! digimon; yellow, white, red; play cost 16; level 7; DP 16000.
//! Traits: Shaman, Shambala, SW, TB, TS.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! any color Lv.6: Cost 6.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.6 w/[Hybrid]/[Shambala]/[TS] trait: Cost 5
//! ＜Rush＞ ＜Raid＞ ＜Blocker＞[On Play] [When Digivolving] To all of your opponent's Digimon, give -3000 DP for the turn for each color in this Digimon's digivolution cards.[When Attacking] [Once Per Turn] Place 1 of your opponent's Digimon as the top security card. Then, if this Digimon has 4 or more colors in its digivolution cards, trash their top security card and ＜Recovery +1＞.(Rule) Trait: Has [Hybrid] Form.
//! [Special Play Condition] Assembly -9: 8 [Hybrid]/[Shambala] trait cards w/different names
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_076::PLACE_PICK;

/// The Assembly material / SDC trait halves: a [Hybrid] or [Shambala] trait card.
fn hybrid_or_shambala(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_076::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_076::TRAIT_EXACT_2.matches(&d)
}

/// box1 `[On Play][When Digivolving]`: −3000 DP for the turn to ALL opponent Digimon, per
/// distinct colour among this Digimon's digivolution cards.
fn debuff_per_color(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let n = distinct_colors_under(ctx.game, ctx.registry, me);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let delta = (-3000i32).saturating_mul(n as i32);
    let ops: Vec<Op> = vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: delta,
        restriction: None,
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }];
    Ok(Outcome::Sequence(ops))
}

/// box2 `[When Attacking][OPT]`: place 1 opponent Digimon as their top security card; then with
/// 4+ distinct colours under this, trash their top security card + ＜Recovery +1＞.
fn attack_place_then_burn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLACE_PICK)?
            .first()
            .cloned()
    {
        // §3-1-3-5: an effect-placed security card lands face DOWN unless specified —
        // this text specifies nothing, and the op routes to the card OWNER's stack.
        ops.push(Op::FieldToSecurity {
            iid,
            top: true,
            face_up: false,
        });
    }
    // Q7194: the "then" half reads THIS Digimon's digivolution-card colours on the
    // board as it stands AFTER the place (§15-8-3-7), never before it. A leave-reaction on the
    // placed card can take this Digimon off the board mid-effect, and a departed host has no
    // digivolution cards whose colours could be determined — so the burn half doesn't happen.
    if ops.is_empty() {
        // Nothing to place (empty opposing board / no pick): no step 1, judge on this board.
        return Ok(burn_half(ctx, me));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        Ok(burn_half(ctx, me))
    }))
}

/// "Then, if this Digimon has 4 or more colors in its digivolution cards, trash their top
/// security card and ＜Recovery +1＞." Judged on whatever board it is handed.
fn burn_half(ctx: &Ctx, me: Iid) -> Outcome {
    if distinct_colors_under(ctx.game, ctx.registry, me) < 4 {
        return Outcome::Nothing;
    }
    Outcome::Sequence(vec![
        Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        },
        // ＜Recovery +1＞ (§16-6): the top deck card onto YOUR security stack.
        Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        },
    ])
}

pub static CARD: CardDef = CardDef {
    number: "EX12-076",
    name: "スサノオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::White, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
        crate::TypeTrait::TB,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["ハイブリッド体"],
    // The rainbow circle accepts any colour; trait alternatives have their own cost.
    digivolve: &[
        DigivolveReq {
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ハイブリッド体"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 9,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: hybrid_or_shambala,
            count: 8,
        }]),
        distinct_names: true,
    }),
    properties: &[Property::Rush, Property::Raid, Property::Blocker],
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
                "[On Play] [When Digivolving] To all of your opponent's Digimon, give -3000 DP for the turn for each color in this Digimon's digivolution cards.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン全てをこのデジモンの進化元の色1色ごとに、DP-3000。",
                "【登場時】【進化時】在回合結束前，此數碼寶貝的進化元每有1種顏色，對方全數數碼寶貝的DP值-3000。",
                "【登场时】【进化时】直到回合结束为止，此数码宝贝的进化源中每有1种颜色，对方所有数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Place 1 of your opponent's Digimon as the top security card. Then, if this Digimon has 4 or more colors in its digivolution cards, trash their top security card and ＜Recovery +1＞.",
                "【アタック時】[ターン1回]相手のデジモン1体をセキュリティの上に置く。その後、このデジモンの進化元が4色以上なら、相手のセキュリティを上から1枚破棄し、≪リカバリー+1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝放置在安全區上面。之後，若此數碼寶貝的進化元有4色以上，從對方安全區最上面廢除1張卡片、《復活+1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝置于其安防区最上方。此后，若此数码宝贝的进化源有4种或更多颜色，则丢弃对方安防区最上方的1张卡牌，且《恢复+1》。",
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
                run: |ctx| debuff_per_color(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_per_color(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack_place_then_burn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Four single-colour lv.3 under-cards (the distinct-colour counter's inputs).
    static RED: CardDef = CardDef {
        number: "T-RED76",
        name: "T-RED76",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE76",
        name: "T-BLUE76",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL76",
        name: "T-YEL76",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHT: CardDef = CardDef {
        number: "T-WHT76",
        name: "T-WHT76",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN76",
        name: "T-VAN76",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // 8 distinct-named [Hybrid] Digimon cards (all Red) — the Assembly material pool.
    static HYB1: CardDef = CardDef {
        number: "T-HYB176",
        name: "T-HYB176",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB2: CardDef = CardDef {
        number: "T-HYB276",
        name: "T-HYB276",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB3: CardDef = CardDef {
        number: "T-HYB376",
        name: "T-HYB376",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB4: CardDef = CardDef {
        number: "T-HYB476",
        name: "T-HYB476",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB5: CardDef = CardDef {
        number: "T-HYB576",
        name: "T-HYB576",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB6: CardDef = CardDef {
        number: "T-HYB676",
        name: "T-HYB676",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB7: CardDef = CardDef {
        number: "T-HYB776",
        name: "T-HYB776",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static HYB8: CardDef = CardDef {
        number: "T-HYB876",
        name: "T-HYB876",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A Red Lv.6 [Hybrid] base — matches the SDC trait digivolve line (cost 5).
    static BASE6: CardDef = CardDef {
        number: "T-BASE676",
        name: "T-BASE676",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };

    // "[All Turns] when this Digimon would leave the battle area, delete iid 1" — the ops-only
    // self observer (`When::WouldLeaveSelf`), i.e. the Q7194 reaction that takes the ATTACKER
    // off the board while the place half is resolving. iid 1 is Susanoomon in that test.
    static DRAG: CardDef = CardDef {
        number: "T-DRAG76",
        name: "T-DRAG76",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::WouldLeaveSelf,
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

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &RED, &BLUE, &YEL, &WHT, &VAN, &HYB1, &HYB2, &HYB3, &HYB4, &HYB5, &HYB6, &HYB7,
            &HYB8, &BASE6, &DRAG,
        ])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 200;
        g
    }

    // box1 direct body: 4 distinct colours under → -3000×4 = -12000 to EACH opponent Digimon.
    #[test]
    fn debuff_scales_with_distinct_colors_under() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(
            1,
            &["T-RED76", "T-BLUE76", "T-YEL76", "T-WHT76", "EX12-076"],
        ));
        g.players[1].battle.push(inst(10, &["T-VAN76"]));
        g.players[1].battle.push(inst(11, &["T-VAN76"]));
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX12-076".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::OnPlay,
            None,
            None,
            None,
            &no,
            0,
        );
        match debuff_per_color(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert_eq!(ops.len(), 1, "one whole-side DP effect");
                assert!(
                    ops.iter().any(|op| matches!(
                        op,
                        crate::OpData::AddTimedDigimonAura {
                            controller: 0,
                            side: AuraSide::Opponent,
                            dp: -12000,
                            duration: crate::DurationData::ThisTurn,
                            ..
                        }
                    )),
                    "-3000 × 4 colours across the opposing side: {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: [On Play] (effect[0]) — the sibling `debuff_scales_with_...` test
    // calls the handler directly via `Ctx::new` (never lands a DTCG_TRACE record), and a hard
    // PLAY has zero digivolution cards (n=0 → the handler legitimately no-ops). Assembly is the
    // only play path that gives a hard-played EX12-076 digivolution cards at [On Play] time.
    #[test]
    fn on_play_via_assembly_debuffs_by_material_color() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        g.players[0].hand = vec!["EX12-076".into()];
        g.players[0].trash = vec![
            "T-HYB176".into(),
            "T-HYB276".into(),
            "T-HYB376".into(),
            "T-HYB476".into(),
            "T-HYB576".into(),
            "T-HYB676".into(),
            "T-HYB776".into(),
            "T-HYB876".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-VAN76"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![0, 1, 2, 3, 4, 5, 6, 7],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                _ => Answer::Bool(false),
            };
            r = e.answer_choice(answer);
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 3000,
            "1 distinct colour (all-Red materials) under the freshly-assembled Digimon → -3000"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play], driven
    // through a real digivolve so the base card itself supplies a digivolution card colour.
    #[test]
    fn when_digivolving_debuffs_by_base_color() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE676"])); // Red Lv.6 [Hybrid] — matches the SDC line
        g.players[0].hand = vec!["EX12-076".into()];
        g.players[0].deck = vec!["T-VAN76".into(); 2]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-VAN76"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 3000,
            "1 distinct colour (the Red base) under the digivolved Digimon → -3000"
        );
    }

    // box2 engine-driven: 4 colours under → place their Digimon as their top security, trash
    // that top card, ＜Recovery +1＞ for you.
    #[test]
    fn attack_places_to_their_security_then_burns_and_recovers() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(
            1,
            &["T-RED76", "T-BLUE76", "T-YEL76", "T-WHT76", "EX12-076"],
        ));
        g.players[0].deck = vec!["T-RED76".into(); 2]; // the ＜Recovery +1＞ source
        g.players[1].battle.push(inst(10, &["T-VAN76"]));
        g.players[1].security = vec!["T-VAN76".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon left the battle area"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-VAN76"),
            "the just-placed top security card was trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ — your security gained 1"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the recovery came off your deck"
        );
        assert_eq!(
            c.players[1].security.len(),
            0,
            "their original card was checked by the attack; the placed one was trashed"
        );
    }

    // Q7194 (2026-08-18): the placed card's leave-reaction takes THIS Digimon off the board
    // while the place half resolves. Its digivolution cards' colours can no longer be
    // determined, so the "then, if 4+ colours" half must NOT be processed — even though the
    // pre-place board had all 4.
    #[test]
    fn host_dragged_off_by_the_place_cancels_the_burn_half() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(
            1,
            &["T-RED76", "T-BLUE76", "T-YEL76", "T-WHT76", "EX12-076"],
        ));
        g.players[0].deck = vec!["T-RED76".into(); 2]; // would be the ＜Recovery +1＞ source
        g.players[1].battle.push(inst(10, &["T-DRAG76"]));
        g.players[1].security = vec!["T-VAN76".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the reaction really dragged this Digimon off the board"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-DRAG76"),
            "Q7194: the burn half didn't run, so the just-placed card stays in their security"
        );
        assert_eq!(
            c.players[0].security.len(),
            0,
            "Q7194: no ＜Recovery +1＞ either"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the recovery never touched the deck"
        );
    }

    // box2 with only 3 colours under: place only — no security trash, no recovery.
    #[test]
    fn three_colors_place_only() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-RED76", "T-BLUE76", "T-YEL76", "EX12-076"]));
        g.players[0].deck = vec!["T-RED76".into(); 2];
        g.players[1].battle.push(inst(10, &["T-VAN76"]));
        g.players[1].security = vec!["T-VAN76".into(), "T-VAN76".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon was still placed into security"
        );
        assert_eq!(
            c.players[0].security.len(),
            0,
            "3 colours < 4 → no ＜Recovery +1＞"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the deck was untouched");
        // Their stack: [van, van] + placed on top → the attack checked the PLACED card (top),
        // leaving the 2 originals.
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no effect-trash — only the attack's own check consumed the placed top card"
        );
    }

    // The circle is available without any of the discounted traits.
    #[test]
    fn rainbow_circle_accepts_a_multicolour_source() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "Duomon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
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
        g.players[0].hand = vec!["EX12-076".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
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
        assert_eq!(c.memory, 10 - 6, "the cost-6 circle was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-076"),
            "digivolved onto the source"
        );
    }

    // A rainbow circle permits a single colour as well (BT7-112 official icon Q&A).
    #[test]
    fn rainbow_circle_accepts_a_single_colour_source() {
        static MONO6: CardDef = CardDef {
            number: "T-MONO676",
            name: "Monomon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static FILL: CardDef = CardDef {
            number: "T-MFILL76",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MONO6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-MONO676".to_string()]));
        g.players[0].hand = vec!["EX12-076".into()];
        g.players[0].deck = vec!["T-MFILL76".into(); 6];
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
        assert_eq!(
            c.memory,
            10 - 6,
            "the cost-6 circle accepts the mono-colour source"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-076"),
            "digivolved onto the source"
        );
    }
}
