//! EX4-021 GreyKnightsmon（グレイナイツモン） — Digimon / Blue·Black / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Dark Knight]/[Blue Flare]/[Twilight]. Digivolve: Blue/Black 5 from Lv.5.
//! [Effect]
//!   [On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, all of your opponent's level 4
//!     or lower Digimon can't attack until the end of your opponent's turn.
//!   [All Turns] When this Digimon would be deleted or returned to your hand or deck, you may play 1
//!     [MetalGreymon] and 1 [DarkKnightmon] from this Digimon's digivolution cards without paying the
//!     costs.
//!   [Special Play Condition] DigiXros -2: Blue [MetalGreymon] × [DarkKnightmon]
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::ex4_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_021::PLAY_DARK_PICK;
use crate::decision::prompt::catalog::ex4_021::PLAY_METAL_PICK;

use crate::decision::prompt::catalog::ex4_021::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex4_021::PLAY_GATE;

fn on_play(ctx: &Ctx) -> RunResult {
    // (1) ＜De-Digivolve 1＞ 1 opponent Digimon.
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return lock_all_le_lv4(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 1 }],
        |ctx, _applied| lock_all_le_lv4(ctx),
    ))
}

/// Read recipients after De-Digivolve (§15-8-3-7).
fn lock_all_le_lv4(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Attack),
        max_digivolution_cards: None,
        max_level: Some(4),
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

fn would_leave_play_pair(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::WouldLeave { kind, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !matches!(kind, LeaveKind::Deleted | LeaveKind::ReturnedToHandOrDeck) {
        return Ok(Outcome::Nothing);
    }
    // Offer only if at least one named under-card exists (§1-3-2 do-what-you-can).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let has_candidate = inst.under_cards(ctx.registry).any(|(_, d)| {
        query::NAME_EXACT_METALGREYMON.matches(&d) || query::NAME_EXACT_DARKKNIGHTMON.matches(&d)
    });
    if !has_candidate {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::PlayUpToNNamedFromDigivolution {
            host: me.clone(),
            name: "メタルグレイモン".into(),
            count: 1,
            optional: false,
            pick: PLAY_METAL_PICK.clone(),
        },
        Op::PlayUpToNNamedFromDigivolution {
            host: me,
            name: "ダークナイトモン".into(),
            count: 1,
            optional: false,
            pick: PLAY_DARK_PICK.clone(),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-021",
    name: "グレイナイツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_KNIGHT,
        crate::TypeTrait::BLUE_FLARE,
        crate::TypeTrait::TWILIGHT,
    ],
    // DigiXros -2: 青の「メタルグレイモン」 × 「ダークナイトモン」 — the 「青の」 is the slot's
    // own `colors`.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メタルグレイモン"]),
                colors: &[Color::Blue],
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ダークナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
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
                "[On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, all of your opponent's level 4 or lower Digimon can't attack until the end of your opponent's turn.",
                "【登場時】相手のデジモン1体を≪退化1≫。その後、次の相手のターン終了まで、Lv.4以下の相手のデジモン全てはアタックできない。",
                "【登場時】將對方1隻數碼寶貝《退化1》。之後，在下一個對方回合結束前，對方Lv.4以下的數碼寶貝全體無法攻擊。",
                "【登场时】将对方的1只数码宝贝《退化1》。此后，直到下个对方的回合结束为止，对方所有等级不高于Lv.4的数码宝贝无法攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted or returned to your hand or deck, you may play 1 [MetalGreymon] and 1 [DarkKnightmon] from this Digimon's digivolution cards without paying the costs.",
                "【お互いのターン】このデジモンが消滅するか、手札、デッキに戻るとき、このデジモンの進化元から、「メタルグレイモン」と「ダークナイトモン」1枚ずつをコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將消滅、或放回手牌、卡組時，從此數碼寶貝的進化元中，「機械暴龍獸」和「黑暗騎士獸」各1張不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要被消灭时，或将要放回到手牌、卡组时，可以从此数码宝贝的进化源中，不支付费用登场1张“机械暴龙兽”和1张“黑暗骑士兽”。",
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
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_pair(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METAL: CardDef = CardDef {
        number: "T-METAL",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DARK: CardDef = CardDef {
        number: "T-DARK",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The printed 「青の」 qualifier on the [MetalGreymon] slot — a BLACK MetalGreymon is NOT a
    // legal material (empty the slot's `colors` → fails).
    #[test]
    fn digixros_blue_qualifier_rejects_black_metalgreymon() {
        static BLACK_METAL: CardDef = CardDef {
            number: "T-BMETAL",
            name: "メタルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        assert!(
            CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&METAL)),
            "a BLUE MetalGreymon fills the slot"
        );
        assert!(
            !CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&BLACK_METAL)),
            "a BLACK MetalGreymon does NOT fill the Blue [MetalGreymon] slot"
        );
        // Engine-level: the DigiXros with the black MetalGreymon as a material is illegal (no-op).
        let reg = Registry::new(vec![&CARD, &BLACK_METAL, &DARK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BMETAL"], false));
        g.players[0].battle.push(inst(2, &["T-DARK"], false));
        g.players[0].hand = vec!["EX4-021".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-021".to_string()),
            "the DigiXros with a black MetalGreymon material was rejected (still in hand, r={r:?})"
        );
    }

    // The printed "Blue" qualifier asks what the material IS RIGHT NOW. A BLACK
    // [MetalGreymon] on the field that an effect also made blue is a blue Digimon (Q1728), so it
    // fills the Blue [MetalGreymon] slot — the same board
    // `digixros_blue_qualifier_rejects_black_metalgreymon` refuses without the grant.
    //
    // Revert proof: make the battle material's live view its print in
    // `Reader::xros_materials_accepted` (`sim/xros_link.rs`, the `XrosMaterial::Battle` arm) —
    //   `XrosMaterial::Battle(_) => self.registry.get(&candidate.display).map(crate::LiveCard::loose),`
    // — and this test goes red (the DigiXros is refused and EX4-021 stays in hand).
    #[test]
    fn digixros_blue_qualifier_accepts_a_metalgreymon_an_effect_made_blue() {
        static BLACK_METAL: CardDef = CardDef {
            number: "T-BMETAL21",
            name: "メタルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLACK_METAL, &DARK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        let mut metal = inst(1, &["T-BMETAL21"], false);
        metal.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(metal);
        g.players[0].battle.push(inst(2, &["T-DARK"], false));
        g.players[0].hand = vec!["EX4-021".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-021".to_string()),
            "the DigiXros was legal — the recoloured MetalGreymon filled the Blue slot"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-021")),
            "GreyKnightsmon is on the field"
        );
    }

    // [On Play] via DigiXros -2 ([MetalGreymon] × [DarkKnightmon]): De-Digivolve an opponent's Lv.5
    // and restrict all currently-Lv.≤4 opponents.
    // The "Then" locks on the board the ＜De-Digivolve 1＞ left: the opponent's ONLY Digimon is a Lv.5
    // that this effect's own peel brings to Lv.4. Reverting the two-step split leaves the lock reading
    // the pre-peel level, so nothing is restricted.
    #[test]
    fn the_lock_sees_the_level_its_own_peel_left() {
        let reg = Registry::new(vec![&CARD, &METAL, &DARK, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-METAL"], false));
        g.players[0].battle.push(inst(2, &["T-DARK"], false));
        g.players[0].hand = vec!["EX4-021".into()];
        // The opponent's only Digimon: a Lv.4 card under a Lv.5 top.
        g.players[1]
            .battle
            .push(inst(3, &["T-OPP4", "T-OPP5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().len()),
            Some(1),
            "the peel exposed the Lv.4 card"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 3).contains(&Modifier::Restrict(Restriction::Attack)),
            "the Digimon this effect peeled into range can't attack"
        );
    }

    #[test]
    fn digixros_on_play_dedigivolves_and_restricts_low_levels() {
        let reg = Registry::new(vec![&CARD, &METAL, &DARK, &OPP4, &OPP5, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-METAL"], false)); // material MetalGreymon
        g.players[0].battle.push(inst(2, &["T-DARK"], false)); // material DarkKnightmon
        g.players[0].hand = vec!["EX4-021".into()];
        // Opponent: a Lv.5 with a digivolution card (De-Digivolve target) + a Lv.4.
        g.players[1]
            .battle
            .push(inst(3, &["T-SRC5", "T-OPP5"], false)); // Lv.5 over Lv.5 dv card
        g.players[1].battle.push(inst(4, &["T-OPP4"], false)); // Lv.4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // De-Digivolve the Lv.5
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp5 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("Lv.5 survives");
        assert_eq!(
            opp5.stack().len(),
            1,
            "＜De-Digivolve 1＞ peeled the digivolution card"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 4).contains(&Modifier::Restrict(Restriction::Attack)),
            "the Lv.4 opponent can't attack"
        );
    }

    // [All Turns] WouldLeaveSelf: when GreyKnightsmon (over MetalGreymon + DarkKnightmon) is deleted,
    // both named under-cards are played back out for free.
    #[test]
    fn would_leave_plays_metal_and_dark() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &METAL, &DARK, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's side (their turn)
        g.next_iid = 40;
        // GreyKnightsmon over MetalGreymon + DarkKnightmon.
        g.players[0]
            .battle
            .push(inst(1, &["T-METAL", "T-DARK", "EX4-021"], false));
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete GreyKnightsmon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&PLAY_GATE)))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "GreyKnightsmon left (non-preventing)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-METAL")),
            "[MetalGreymon] was played from the digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DARK")),
            "[DarkKnightmon] was played from the digivolution cards"
        );
    }

    // A SECOND [MetalGreymon] printing — so a test can tell which one was played.
    static METAL2: CardDef = CardDef {
        number: "T-METAL2",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL21: CardDef = CardDef {
        number: "T-FILL21",
        name: "Fillmon21",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [MetalGreymon] digivolution cards, WHICH one "up to 1" plays is
    // the player's choice. Slot 0 is a non-qualifying filler, so the second candidate is the THIRD
    // slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_metalgreymon_is_played() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &METAL, &METAL2, &DARK, &FILL21, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(
            1,
            &["T-FILL21", "T-METAL", "T-METAL2", "T-DARK", "EX4-021"],
            false,
        ));
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut asked: Vec<(Option<PromptText>, Vec<crate::Iid>, Vec<usize>)> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards {
                    options,
                    piles,
                    positions,
                    ..
                } => {
                    asked.push((label.clone(), piles.clone(), positions.clone()));
                    if candidates.is_empty() {
                        candidates = options.clone();
                    }
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [MetalGreymon]
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&PLAY_GATE)))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-METAL".to_string(), "T-METAL2".to_string()],
            "both [MetalGreymon] digivolution cards were offered"
        );
        assert_eq!(
            asked.first().map(|(label, _, _)| label.clone()),
            Some(Some(PLAY_METAL_PICK.text().clone())),
            "the window says WHICH name it is asking about — the card's own label"
        );
        assert_eq!(
            asked.first().map(|(_, piles, _)| piles.clone()),
            Some(vec![1, 1]),
            "every option carries the host pile, so the UI can show each one's depth"
        );
        assert_eq!(
            asked.first().map(|(_, _, positions)| positions.clone()),
            Some(vec![1, 2]),
            "…and its REAL slot: the filler at slot 0 is not one of the two [MetalGreymon]"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-METAL2")),
            "the [MetalGreymon] the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-METAL")),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DARK")),
            "the other name's only card was played without a question"
        );
    }
    #[test]
    fn security_played_greyknightsmon_live_aura_lasts_until_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX4-021", "BT5-087");
            game.players[1 - owner]
                .battle
                .push(witness::instance(11, &["BT2-065"]));
            game.players[1 - owner].hand = vec!["ST1-03".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::Attack
            ));
            assert!(
                !crate::restriction_active(engine.game(), &registry, 11, Restriction::Attack),
                "a level6 control is outside the live level4 cap"
            );
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::restriction_active(engine.game(), &registry, 10, Restriction::Attack),
                    "the next opponent end has not occurred"
                );
            }
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: 1 - owner,
                        idx: 0
                    }
                ),
                StepResult::Idle
            );
            assert!(
                crate::restriction_active(engine.game(), &registry, 101, Restriction::Attack),
                "Q3461: new level4-or-lower recipients are covered"
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for target in [10, 101] {
                assert!(!crate::restriction_active(
                    engine.game(),
                    &registry,
                    target,
                    Restriction::Attack
                ));
            }
        }
    }
}
