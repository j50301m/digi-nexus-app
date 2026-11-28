//! EX6-026 Cho-Hakkaimon（チョ・ハッカイモン） (豬八戒獸 / チョ・ハッカイモン) — Digimon / Yellow·Black / Lv.5 / DP 7000 /
//!   play cost 7 / Ultimate / Data / [Puppet] / C.
//! Digivolve: Yellow·Black Lv.4: Cost 4 (§4-24 dual-colour requirement = colour OR → the source Lv.4
//!   must be yellow OR black; authored as TWO single-colour `DigivolveReq` lines).
//! [Effect]
//!   [On Play] [When Attacking] 1 Digimon may gain ＜Security A. -1＞ until the end of your
//!     opponent's turn. Then, if DigiXrosing, this Digimon gets +3000 DP and ＜Blocker＞ until the
//!     end of your opponent's turn.
//!   [All Turns] When this Digimon would leave the battle area, return 1 yellow Digimon card from
//!     its digivolution cards to the hand.
//! [Special Play Condition]
//!   DigiXros -2: [Sanzomon]/[Gokuumon]/[Sagomon]
//! [Inherited] [When Attacking] [Once Per Turn] 1 Digimon may gain ＜Security A. -1＞ until the end
//!   of your opponent's turn.
//! [Security] (none)
//! Q&A (Mar. 28, 2024): Q3738 (the slot accepts ONE of the three, not one each), Q3739 (the tail
//!   activates ONLY at the DigiXros play moment, never on a later [When Attacking]), Q3740 (grant
//!   may hit your own Digimon), Q3741–Q3743 (would-leave scope — same family as EX6-023).
//!
//! - digixros / grant / would-leave: identical shape to EX6-023 (see that file's header).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_026::GRANT_PICK;
use crate::decision::prompt::catalog::ex6_026::LEAVE_PICK;

fn grant_then_maybe_buff_self(ctx: &Ctx, with_tail: bool) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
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
        xros_buff_self(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| xros_buff_self(ctx)))
    }
}

fn xros_buff_self(ctx: &Ctx) -> RunResult {
    if !ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration,
        },
    ]))
}

fn on_play_or_attack(ctx: &Ctx) -> RunResult {
    grant_then_maybe_buff_self(ctx, true)
}

fn inherited_grant(ctx: &Ctx) -> RunResult {
    grant_then_maybe_buff_self(ctx, false)
}

/// [All Turns] `When::WouldLeaveSelf`: return 1 yellow Digimon dv card of the leaving instance to
/// the hand (mandatory; non-prevent). Fires on ANY leave incl. becoming a DigiXros material.
fn return_yellow_on_leave(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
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
    number: "EX6-026",
    name: "チョ・ハッカイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    // Printed "Yellow/Black Lv.4 cost 4" = §4-24 colour OR → two single-colour lines (a source that is
    // yellow OR black qualifies). `DigivolveReq.colors` is AND-all, so `&[Yellow,Black]` would wrongly
    // require BOTH colours.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["サンゾモン", "ゴクウモン", "サゴモン"]),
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
                "[On Play] [When Attacking] 1 Digimon may gain ＜Security A. -1＞ until the end of your opponent's turn. Then, if DigiXrosing, this Digimon gets +3000 DP and ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】【アタック時】相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。その後、デジクロスしていたなら、相手のターン終了まで、このデジモンをDP+3000し、≪ブロッカー≫を得る。",
                "【登場時】【攻擊時】在對方回合結束前，可以造成1隻數碼寶貝《S攻擊-1》。之後，若有進行數碼合體，在對方回合結束前，此數碼寶貝的DP值+3000，並獲得《格擋》。",
                "【登场时】【攻击时】直到对方的回合结束为止，可以给与1只数码宝贝《安防攻击-1》效果。此后，若进行了数码合体，则直到对方的回合结束为止，此数码宝贝的DP+3000，并获得《阻挡者》效果。",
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

    static SANZO: CardDef = CardDef {
        number: "T-SANZO",
        name: "サンゾモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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

    // Test bodies for the [When Attacking] head, the would-leave return and the inherited box.
    static T_FOE: CardDef = CardDef {
        number: "T-FOE2",
        name: "Foe2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static T_CARR: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static T_YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static T_DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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

    // [When Attacking] (effect index 1): attacking grants a chosen Digimon (possibly your own)
    // ＜Security A. -1＞; the "if DigiXrosing" tail never runs on an attack.
    #[test]
    fn when_attacking_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &T_FOE]);
        let mut g = base();
        g.turn_count = 6;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX6-026"]));
        let mut target = inst(10, &["T-FOE2"]);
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

    // [All Turns] would-leave (effect index 2): an effect deletion returns the yellow Digimon
    // digivolution card to the hand.
    #[test]
    fn effect_deletion_returns_yellow_digivolution_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &T_YEL, &T_DEL]);
        let mut g = base();
        g.turn_count = 6;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-YEL", "EX6-026"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "it left the battle area"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YEL".to_string()),
            "the yellow digivolution card returned to the hand"
        );
    }

    // Inherited [When Attacking] (effect index 3): the same grant fires off the CARRIER's attack.
    #[test]
    fn inherited_when_attacking_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &T_FOE, &T_CARR]);
        let mut g = base();
        g.turn_count = 6;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX6-026", "T-CARR"]));
        let mut target = inst(10, &["T-FOE2"]);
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
            "the buried copy's inherited box granted ＜Security A. -1＞"
        );
    }

    // Played via DigiXros: this Digimon gets +3000 DP and ＜Blocker＞.
    #[test]
    fn digixros_play_buffs_self() {
        let reg = Registry::new(vec![&CARD, &SANZO]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-026".into(), "T-SANZO".into()];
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
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&GRANT_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("EX6-026"))
            .expect("Cho-Hakkaimon on the field");
        // base 7000 + 3000 = 10000, and ＜Blocker＞ granted.
        assert_eq!(crate::effective_dp(c, &reg, me.iid), 10000, "+3000 DP");
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::Blocker),
            "＜Blocker＞ granted"
        );
    }

    // [When Attacking] never runs the self-buff tail (Q3739), even when DigiXrosed.
    #[test]
    fn when_attacking_does_not_buff_self() {
        let reg = Registry::new(vec![&CARD, &SANZO]);
        let mut g = base();
        g.players[0].battle = vec![inst(1, &["T-SANZO", "EX6-026"])];
        g.players[1].security = vec![SecCard::down("T-SANZO".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "no +3000 on [When Attacking] (Q3739)"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ on [When Attacking]"
        );
    }
}
