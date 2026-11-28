//! EX12-048 SeitenGokuumon.
//! digimon; yellow, red, blue; play cost 13; level 6; DP 13000.
//! Traits: Tathāgata, Shambala, SW.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! yellow/red/blue Lv.5: Cost 5.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Gokuumon] in text or w/[Shambala] trait: Cost 4
//! ＜Rush＞ ＜Raid＞ ＜Piercing＞ ＜Security A. +1＞[On Play] [When Digivolving] 1 of your opponent's Digimon gets -8000 DP until their turn ends. It further gets -3000 DP for each of this Digimon's level 5 digivolution cards. Then, this Digimon may attack.[All Turns] When this Digimon would leave the battle area other than by your effects, you may play 2 level 5 cards with [Gokuumon] in their texts or the [SW] trait from its digivolution cards without paying the costs.
//! [Special Play Condition] Assembly -6: 3 [Gokuumon]/[Sagomon]/[Cho-Hakkaimon]/[Sanzomon] w/different names
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex12_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_048::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_048::LEAVE_PLAY_GATE;
use crate::decision::prompt::catalog::ex12_048::LEAVE_PLAY_PICK;

/// The Assembly slot: one of the four Journey-West crew names (§2-3-1-2 exact, alias-aware).
fn journey_west_crew(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GOKUUMON.matches(&d)
        || query::PRINTED_1.matches(&d)
        || query::PRINTED_2.matches(&d)
        || query::PRINTED_3.matches(&d)
}

/// box2's playable under-card: a Lv.5 Digimon card with [Gokuumon] in its text or the [SW] trait.
fn lv5_gokuumon_text_or_sw(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && (crate::card_query::catalog::ex12_048::TEXT_GOKUUMON.matches(&d)
            || crate::card_query::catalog::ex12_048::TRAIT_EXACT_1.matches(&d))
}

/// box1 `[On Play]`/`[When Digivolving]`: the scaled debuff, then "this Digimon may attack".
fn debuff_then_may_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "for each of this Digimon's level 5 digivolution cards" — the stack BELOW the top (§4-4-2).
    let lv5_under = ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| d.printed_level().equal_to(5))
            .count()
    });
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -8000 - 3000 * lv5_under as i32,
            duration: until_their_turn_end(ctx),
        });
    }
    // "Then, this Digimon may attack." — no target wording ⇒ the unrestricted optional attack
    // (decline allowed; the printed ＜Rush＞ covers the play-turn sickness).
    ops.push(Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    });
    Ok(Outcome::Sequence(ops))
}

/// box2 `[All Turns]`: this Digimon would leave other than by YOUR effects → may play 2 matching
/// Lv.5 digivolution cards free; the leave proceeds afterwards.
fn on_would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::WouldLeave { by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "other than by your effects": a battle deletion (no player) or an opponent-effect leave
    // both open the window; only the controller's own effects don't.
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| lv5_gokuumon_text_or_sw(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_PLAY_GATE, |ctx| {
        // "play 2": forced up to availability once the gate is taken (§15-10-2-1 do-what-you-can).
        let n = cands.len().min(2) as u8;
        let mut idxs = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(
                &me,
                lv5_gokuumon_text_or_sw,
                n,
                n,
                &LEAVE_PLAY_PICK,
            ),
        )?;
        idxs.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: idxs
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-048",
    name: "セイテンゴクウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[
        crate::TypeTrait::TATH_GATA,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Gokuumon] in text: Cost 4.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            in_text: Some(TextToken::Gokuumon),
            ..DigivolveReq::EMPTY
        },
    ],

    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: journey_west_crew,
            count: 3,
        }]),
        distinct_names: true,
    }),
    properties: &[
        Property::Rush,
        Property::Raid,
        Property::Piercing,
        Property::SecurityAttack(1),
    ],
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -8000 DP until their turn ends. It further gets -3000 DP for each of this Digimon's level 5 digivolution cards. Then, this Digimon may attack.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-8000。このデジモンの進化元のLv.5のカード1枚ごとに、このDPマイナス効果の数値-3000。その後、このデジモンでアタックできる。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-8000。此數碼寶貝的進化元每有1張Lv.5的卡片，此DP值減少效果的數值-3000。之後，可以使用此數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-8000。此数码宝贝的进化源中每有1张Lv.5的卡牌，此DP减少效果的数值再-3000。此后，可以用此数码宝贝进行攻击。",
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
                "[All Turns] When this Digimon would leave the battle area other than by your effects, you may play 2 level 5 cards with [Gokuumon] in their texts or the [SW] trait from its digivolution cards without paying the costs.",
                "【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.5の、「ゴクウモン」の記述があるか特徴「SW」を持つカード2枚をコストを支払わず登場できる。",
                "【雙方回合】此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，2張Lv.5、有記載「孫悟空獸」或擁有「SW」特徵的卡片不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场2张Lv.5，且记述有“悟空兽”或拥有“SW”特征的卡牌。",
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
                run: |ctx| debuff_then_may_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_then_may_attack(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_would_leave_self(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // A GREEN Lv.5 [Shambala] top — only the SDC trait line (cost 4) accepts it, so the
    // digivolve cost in the tests is unambiguous.
    static SHAM5: CardDef = CardDef {
        number: "T-SHAM548",
        name: "T-SHAM548",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    // A plain Lv.5 under-card (counts for the −3000 scaling; NOT box2-playable — no text/trait).
    static L5U: CardDef = CardDef {
        number: "T-L5U48",
        name: "T-L5U48",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A card NAMED Gokuumon — the text half via name-contains, deliberately WITHOUT [SW].
    static GOKU5: CardDef = CardDef {
        number: "T-GOKU48",
        name: "ゴクウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    // A Lv.5 [SW] under-card (the trait half).
    static SW5: CardDef = CardDef {
        number: "T-SW548",
        name: "T-SW548",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE48",
        name: "T-FOE48",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL48",
        name: "T-FILL48",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's iid 1 — an OPPONENT-effect leave.
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL48",
        name: "T-OPPDEL48",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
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
    // A p0 Tamer whose [Main] deletes p0's own iid 1 — a YOUR-effect leave (no window).
    static SELF_DELETER: CardDef = CardDef {
        number: "T-SELFDEL48",
        name: "T-SELFDEL48",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &SHAM5,
            &L5U,
            &GOKU5,
            &SW5,
            &FOE,
            &FILL,
            &OPP_DELETER,
            &SELF_DELETER,
        ])
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "three §4-24 colour lines + the Shambala SDC half + the [Gokuumon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Gokuumon)
                    && r.level == Some(5)
                    && r.cost == 4),
            "the [Gokuumon]-in-text SDC half"
        );
        assert!(
            (GOKU5.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gokuumon).matches(&GOKU5)),
            "Q6823: the Lv.5 bound rides on the text half"
        );
        assert!(
            !(FOE.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gokuumon).matches(&FOE))
        );
        let asm = CARD.assembly.as_ref().expect("Assembly -6");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots[0].count, 3);
        assert!(asm.distinct_names, "w/different names");
        assert!(journey_west_crew(LiveCard::loose(&GOKU5)));
        assert!(!journey_west_crew(LiveCard::loose(&SW5)));
        assert_eq!(CARD.properties.len(), 4);
        assert!(CARD.properties.contains(&Property::Rush));
    }

    // Box coverage: [On Play] (effect[0]) — same handler as [When Digivolving], driven
    // from a hard play with no digivolution cards (flat -8000, no scaling).
    #[test]
    fn on_play_debuff_flat_with_no_digivolution_cards() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-048".into()];
        g.players[1].battle.push(inst(10, &["T-FOE48"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        labels.first().map(|label| label.en.as_ref()),
                        Some("decline")
                    );
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            15000 - 8000,
            "no digivolution cards under a fresh play — flat -8000"
        );
        assert_eq!(c.memory, 10 - 13, "hard play paid 13");
    }

    // [When Digivolving]: −8000 − 3000 × 2 Lv.5 digivolution cards = −14000 until their turn
    // ends; the trailing optional attack is declined.
    #[test]
    fn digivolving_debuff_scales_with_lv5_under_cards() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-L5U48", "T-SHAM548"]));
        g.players[0].hand = vec!["EX12-048".into()];
        g.players[0].deck = vec!["T-FILL48".into(); 2]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE48"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                // Two qualifying digivolve lines (the Shambala SDC 4 vs the colour line 5) —
                // mode 0 = the cheaper cost.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])), // the debuff pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "15000 − (8000 + 3000 × 2 Lv.5 digivolution cards)"
        );
        let hit = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            hit.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-14000))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "one op, until their turn ends"
        );
        assert_eq!(c.memory, 10 - 4, "the Shambala SDC line costs 4");
    }

    // [All Turns]: an OPPONENT-effect delete opens the window — both matching Lv.5 digivolution
    // cards play for free, then this card still leaves.
    #[test]
    fn opponent_effect_leave_plays_two_lv5_under_cards_free() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-GOKU48", "T-L5U48", "T-SW548", "EX12-048"]));
        g.players[1].battle.push(inst(10, &["T-OPPDEL48"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The forced 2-of-2 pick: the Gokuumon-text card + the [SW] card (the plain
                // T-L5U48 is not a candidate).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-GOKU48")),
            "the [Gokuumon]-text Lv.5 played free (no [SW] needed)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-SW548")),
            "the [SW] Lv.5 played free"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave proceeded (run-ops-don't-prevent)"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "EX12-048"));
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-L5U48"),
            "the non-matching under-card left with the stack"
        );
        assert_eq!(c.memory, 0, "both plays were free");
    }

    // A leave caused by YOUR OWN effect does not open the window.
    #[test]
    fn own_effect_leave_offers_nothing() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-GOKU48", "T-SW548", "EX12-048"]));
        g.players[0].battle.push(inst(2, &["T-SELFDEL48"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::Idle,
            "\"other than by your effects\" — your own delete opens no window"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GOKU48")
                && c.players[0].trash.iter().any(|x| x == "T-SW548"),
            "the whole stack went to the trash — nothing was played out"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ゴクウモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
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
        g.players[0].hand = vec!["EX12-048".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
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
        assert_eq!(c.memory, 10 - 4, "the cost-4 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-048"),
            "digivolved onto the source"
        );
    }
}
