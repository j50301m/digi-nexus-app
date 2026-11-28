//! EX6-023 Gokuumon（ゴクウモン） — digimon / yellow·red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Beastkin].
//! Digivolve: colors yellow·red; cost 4; level 4.
//! Effect: 【登場時】【アタック時】相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。その後、デジクロスしていたなら、DP6000以下の相手のデジモン1体を消滅させる。【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、黄のデジモンカード1枚を手札に戻す。
//! [特殊登場] 〔デジクロス-2〕「サンゾモン」/「サゴモン」/「チョ・ハッカイモン」登場するとき、手札/バトルエリアからこのカードの下に置ける。1枚ごとに登場コストをマイナスする
//! Inherited: 【アタック時】[ターンに1回]相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_023::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_023::GRANT_PICK;
use crate::decision::prompt::catalog::ex6_023::LEAVE_PICK;

/// Shared `[On Play][When Attacking]` / inherited `[When Attacking]` body. `with_tail` is true only
/// for the printed `[On Play][When Attacking]` box (the inherited grant has no tail). The tail runs
/// ONLY on the `[On Play]` timing (Q3721) AND when this card was DigiXrosed
/// (the actual play receipt).
fn grant_then_maybe_delete(ctx: &Ctx, with_tail: bool) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 Digimon MAY gain ＜Security A. -1＞" — a single optional grant: labeled gate → labeled pick.
    let cands = ctx.all_digimons(Filter::any_digimon());
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &GRANT_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(-1),
            duration: until_their_turn_end(ctx),
        });
    }
    if !with_tail {
        return Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        });
    }
    if ops.is_empty() {
        xros_delete(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| xros_delete(ctx)))
    }
}

fn xros_delete(ctx: &Ctx) -> RunResult {
    if !ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn on_play_or_attack(ctx: &Ctx) -> RunResult {
    grant_then_maybe_delete(ctx, true)
}

fn inherited_grant(ctx: &Ctx) -> RunResult {
    grant_then_maybe_delete(ctx, false)
}

/// [All Turns] `When::WouldLeaveSelf`: return 1 yellow Digimon digivolution card of THIS leaving
/// instance to the hand. Mandatory ("return 1"); no candidate ⇒ fizzles. Fires on ANY leave (no
/// "other than by your effects" clause), including becoming a DigiXros material (Q3724).
fn return_yellow_on_leave(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // a SELF-reaction only (a board sweep must not fire it)
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Below-top cards (digivolution cards) that are yellow Digimon.
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Yellow)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let locations: Vec<_> = cands
        .iter()
        .map(|&(position, _)| (me.clone(), position))
        .collect();
    let Some(selected) = ctx
        .choose_under_locations_prompt(&locations, (1, 1), &LEAVE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnDigivolutionCardToHand {
        card: selected,
        to_deck_bottom: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-023",
    name: "ゴクウモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    // Printed "Yellow/Red Lv.4 cost 4" = §4-24 colour OR → two single-colour lines (a source that is
    // yellow OR red qualifies). `DigivolveReq.colors` is AND-all, so `&[Yellow,Red]` would wrongly
    // require a source that is BOTH colours (the Chaosmon case).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    // DigiXros-2: ONE max-1 slot accepting one of [Sanzomon]/[Sagomon]/[Cho-Hakkaimon] (Q3720),
    // −2 per placed card.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["サンゾモン", "サゴモン", "チョ・ハッカイモン"]),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 Digimon may gain ＜Security A. -1＞ until the end of your opponent's turn.",
                "【アタック時】[ターンに1回]相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。",
                "【攻擊時】［每回合1次］在對方回合結束前，可以造成1隻數碼寶貝《S攻擊-1》。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，可以给与1只数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] 1 Digimon may gain ＜Security A. -1＞ until the end of your opponent's turn. Then, if DigiXrosing, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【アタック時】相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。その後、デジクロスしていたなら、DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】在對方回合結束前，可以造成1隻數碼寶貝《S攻擊-1》。之後，若有進行數碼合體，消滅對方1隻DP值6000以下數碼寶貝。",
                "【登场时】【攻击时】直到对方的回合结束为止，可以给与1只数码宝贝《安防攻击-1》效果。此后，若进行了数码合体，则消灭对方1只DP不高于6000的数码宝贝。",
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
                "[All Turns] When this Digimon would leave the battle area, return 1 yellow Digimon card from its digivolution cards to the hand.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、黄のデジモンカード1枚を手札に戻す。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將1張黃色數碼寶貝卡放回手牌。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，从此数码宝贝的进化源中，将1张黄色数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| on_play_or_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_attack(ctx),
            },
        ),
        // [All Turns] would-leave-self: return a yellow Digimon dv card to hand (non-prevent).
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_yellow_on_leave(ctx),
            },
        ),
        // Inherited [When Attacking][Once Per Turn]: the same optional grant (no tail).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_grant(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SAGOMON: CardDef = CardDef {
        number: "T-SAGO",
        name: "サゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPB",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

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

    // A carrier that buries Gokuumon so its inherited [When Attacking] box is the live one.
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // [When Attacking] (effect index 1): attacking grants ＜Security A. -1＞ to a chosen Digimon
    // (Q3728 — it may be your own). The "if DigiXrosing" tail never runs on an attack (Q3721).
    #[test]
    fn when_attacking_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.turn_count = 6;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX6-023"]));
        let mut target = inst(10, &["T-OPP"]);
        target.suspended = true; // attack a Digimon: no security check to unwind
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Bool(true), Answer::Iids(vec![1])],
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::SecurityAttack(-1)),
            "the chosen Digimon gained ＜Security A. -1＞"
        );
    }

    // Inherited [When Attacking] (effect index 3): the same grant fires off the CARRIER's attack
    // while Gokuumon is a digivolution card.
    #[test]
    fn inherited_when_attacking_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &OPP, &CARRIER]);
        let mut g = base();
        g.turn_count = 6;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX6-023", "T-CARR"]));
        let mut target = inst(10, &["T-OPP"]);
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Bool(true), Answer::Iids(vec![1])],
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::SecurityAttack(-1)),
            "the buried Gokuumon's inherited box granted ＜Security A. -1＞"
        );
    }

    // Played via DigiXros (place a [Sagomon] material): the tail deletes a ≤6000 DP opponent Digimon.
    #[test]
    fn digixros_play_fires_delete_tail() {
        let reg = Registry::new(vec![&CARD, &SAGOMON, &OPP, &OPP_BIG]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-023".into(), "T-SAGO".into()];
        g.players[1].battle = vec![inst(1, &["T-OPP"]), inst(2, &["T-OPPB"])];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Hand(1)],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if label.as_ref() == Some(&GRANT_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![])) // skip the grant, drive straight to the tail
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DELETE_PICK) =>
                {
                    // Only the ≤6000 DP opponent Digimon (iid 1) is offered.
                    assert_eq!(
                        options,
                        vec![1],
                        "only the ≤6000 DP opponent Digimon is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            before - c.memory,
            7 - 2,
            "DigiXros −2 for 1 material: cost 5"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the ≤6000 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the >6000 Digimon survived"
        );
    }

    // [When Attacking] NEVER runs the "if DigiXrosing" tail (Q3721), even when this card has
    // digivolution cards (was DigiXrosed) and a ≤6000 DP target is present.
    #[test]
    fn when_attacking_does_not_fire_delete_tail() {
        let reg = Registry::new(vec![&CARD, &SAGOMON, &OPP]);
        let mut g = base();
        // Gokuumon on the field WITH a digivolution card (as if DigiXrosed) — the tail must still
        // not fire on the [When Attacking] timing.
        g.players[0].battle = vec![inst(1, &["T-SAGO", "EX6-023"])];
        g.players[1].battle = vec![inst(2, &["T-OPP"])]; // a ≤6000 target
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_delete = false;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&DELETE_PICK) {
                saw_delete = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_delete,
            "[When Attacking] never runs the DigiXros tail (Q3721)"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "no delete happened"
        );
    }

    // An opponent Option that bounces 1 of p0's Digimon to hand (a leave "by them").
    fn opp_bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BNC: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| opp_bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    // [All Turns] would-leave: when this Digimon leaves, a yellow Digimon dv card returns to hand.
    #[test]
    fn leave_returns_yellow_digivolution_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &SAGOMON, &OPP, &BNC]);
        let mut g = base();
        g.turn = 1; // opponent's turn — an opponent bounce is a leave caused by them
        g.memory = -5;
        // Gokuumon on the field with a yellow [Sagomon] as a digivolution card underneath.
        g.players[0].battle = vec![inst(1, &["T-SAGO", "EX6-023"])];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() != Some(&LEAVE_PICK) => {
                    e.answer_choice(Answer::Iids(vec![1])) // opponent bounces Gokuumon
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&LEAVE_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0])) // return the yellow [Sagomon]
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SAGO"),
            "the yellow Digimon dv card returned to hand"
        );
    }
}
