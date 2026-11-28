//! EX6-025 Sanzomon（サンゾモン） (三藏獸 / サンゾモン) — Digimon / Yellow / Lv.5 / DP 7000 / play cost 7 /
//!   Ultimate / Vaccine / [Monk] / C.
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   [On Play] [When Attacking] 1 Digimon may gain ＜Security A. -1＞ until the end of your
//!     opponent's turn. Then, if DigiXrosing, reveal the top 4 cards of your deck. Add 1 [Gokuumon],
//!     1 [Sagomon], 1 [Cho-Hakkaimon] and 1 [Shakamon] among them to the hand. Return the rest to
//!     the bottom of the deck.
//!   [All Turns] When this Digimon would leave the battle area, return 1 yellow Digimon card from
//!     its digivolution cards to the hand.
//! [Special Play Condition]
//!   DigiXros -2: [Gokuumon]/[Sagomon]/[Cho-Hakkaimon]
//! [Inherited] [When Attacking] [Once Per Turn] 1 Digimon may gain ＜Security A. -1＞ until the end
//!   of your opponent's turn.
//! [Security] (none)
//! Q&A (Mar. 28, 2024): Q3732 (the slot accepts ONE of the three, not one each), Q3733 (the tail
//!   activates ONLY at the DigiXros play moment, never on a later [When Attacking]), Q3734 (grant
//!   may hit your own Digimon), Q3735–Q3737 (would-leave scope — same family as EX6-023).
//!
//! - digixros / grant / would-leave: identical shape to EX6-023 (see that file's header).
//!
//! References: §15-15.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_025::ADD_PICK;
use crate::decision::prompt::catalog::ex6_025::GRANT_PICK;
use crate::decision::prompt::catalog::ex6_025::LEAVE_PICK;

use crate::decision::prompt::catalog::ex6_025::GROUP_CHO_HAKKAIMON;
/// The four names added, in printed order.
/// Group headings, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_025::GROUP_GOKUUMON;
use crate::decision::prompt::catalog::ex6_025::GROUP_SAGOMON;
use crate::decision::prompt::catalog::ex6_025::GROUP_SHAKAMON;
const ADD_GROUPS: [(&crate::NameRef, &HeadingRef); 4] = [
    (
        &crate::card_query::catalog::ex6_025::NAME_EXACT_1,
        &GROUP_GOKUUMON,
    ),
    (
        &crate::card_query::catalog::ex6_025::NAME_EXACT_2,
        &GROUP_SAGOMON,
    ),
    (
        &crate::card_query::catalog::ex6_025::NAME_EXACT_3,
        &GROUP_CHO_HAKKAIMON,
    ),
    (
        &crate::card_query::catalog::ex6_025::NAME_EXACT_4,
        &GROUP_SHAKAMON,
    ),
];

fn grant_then_maybe_search(ctx: &Ctx, with_tail: bool) -> RunResult {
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
        xros_search(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| xros_search(ctx)))
    }
}

fn xros_search(ctx: &Ctx) -> RunResult {
    if !ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let groups: Vec<RevealGroup> = ADD_GROUPS
                .iter()
                .map(|&(name, heading)| {
                    let eligible = revealed_offsets_where(&reveal, |d| d.matches_name(name));
                    RevealGroup {
                        label: GroupLabel::Text(heading.clone()),
                        min: u8::from(!eligible.is_empty()),
                        max: 1,
                        eligible,
                    }
                })
                .collect();
            let offsets = if groups.iter().all(|g| g.eligible.is_empty()) {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?
            };
            let mut ops = Vec::new();
            if !offsets.is_empty() {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets,
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn on_play_or_attack(ctx: &Ctx) -> RunResult {
    grant_then_maybe_search(ctx, true)
}

fn inherited_grant(ctx: &Ctx) -> RunResult {
    grant_then_maybe_search(ctx, false)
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
    number: "EX6-025",
    name: "サンゾモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MONK],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["ゴクウモン", "サゴモン", "チョ・ハッカイモン"]),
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
                "[On Play] [When Attacking] 1 Digimon may gain ＜Security A. -1＞ until the end of your opponent's turn. Then, if DigiXrosing, reveal the top 4 cards of your deck. Add 1 [Gokuumon], 1 [Sagomon], 1 [Cho-Hakkaimon] and 1 [Shakamon] among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】【アタック時】相手のターン終了まで、デジモン1体に≪Sアタック-1≫を与えることができる。その後、デジクロスしていたなら、自分のデッキの上から4枚オープンする。その中の「ゴクウモン」と「サゴモン」と「チョ・ハッカイモン」と「シャカモン」1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】【攻擊時】在對方回合結束前，可以造成1隻數碼寶貝《S攻擊-1》。之後，若有進行數碼合體，從我方卡組最上面翻開4張卡片。將其中「孫悟空獸」和「沙悟獸」和「豬八戒獸」和「釋迦獸」各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】【攻击时】直到对方的回合结束为止，可以给与1只数码宝贝《安防攻击-1》效果。此后，若进行了数码合体，则翻开我方卡组最上方的4张卡牌。将其中1张“悟空兽”、1张“沙悟兽”、1张“猪八戒兽”和1张“释迦兽”加入手牌。剩余的卡牌放回到卡组最下方。",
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

    static GOKUU: CardDef = CardDef {
        number: "T-GOKU",
        name: "ゴクウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SAGO: CardDef = CardDef {
        number: "T-SAGO",
        name: "サゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SHAKA: CardDef = CardDef {
        number: "T-SHAKA",
        name: "シャカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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
        g.players[0].battle.push(inst(1, &["EX6-025"]));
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
        g.players[0].battle.push(inst(1, &["T-YEL", "EX6-025"]));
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
        g.players[0].battle.push(inst(1, &["EX6-025", "T-CARR"]));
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

    // Played via DigiXros: reveal top 4, add the [Sagomon] + [Shakamon] among them, rest to bottom.
    #[test]
    fn digixros_play_reveals_and_adds_named_cards() {
        let reg = Registry::new(vec![&CARD, &GOKUU, &SAGO, &SHAKA, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-025".into(), "T-GOKU".into()];
        // Deck top 4 (tail = top): [Sagomon], [Shakamon], filler, filler.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-SHAKA".into(),
            "T-SAGO".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Hand(1)],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if label.as_ref() == Some(&GRANT_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseGrouped { .. } if label.as_ref() == Some(&ADD_PICK) => {
                    // revealed order = [Sagomon(0), Shakamon(1), filler(2), filler(3)];
                    // Sagomon group eligible {0}, Shakamon group eligible {1}, others empty.
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SAGO"),
            "[Sagomon] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SHAKA"),
            "[Shakamon] added"
        );
        // The two fillers went to the deck bottom (deck front), and are NOT in hand.
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "fillers not added"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "fillers returned to deck"
        );
    }

    // [When Attacking] never runs the reveal tail (Q3733), even when DigiXrosed.
    #[test]
    fn when_attacking_does_not_reveal() {
        let reg = Registry::new(vec![&CARD, &GOKUU, &SAGO, &FILL]);
        let mut g = base();
        g.players[0].battle = vec![inst(1, &["T-GOKU", "EX6-025"])];
        g.players[0].deck = vec!["T-FILL".into(), "T-SAGO".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_add = false;
        while r == StepResult::AwaitDecision && guard < 12 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&ADD_PICK) {
                saw_add = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_add,
            "[When Attacking] never runs the DigiXros reveal tail (Q3733)"
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "no card added to hand"
        );
    }
}
