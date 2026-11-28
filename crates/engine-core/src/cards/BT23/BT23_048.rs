//! BT23-048 Gotsumon（ゴツモン） — Digimon / Black·Red / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Rock]·[Hudie]·[CS].
//! Digivolve: Black·Red Lv.2: Cost 1. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS]
//!   trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hudie] trait and 1 Tamer
//!     card or Option card with the [CS] trait among them to the hand. Return the rest to the
//!     bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the
//!     [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't
//!     digivolve and is deleted at the end of your opponent's turn.
//! [Security] (none)
//!
//! References: Q5316, Q5567, Q5568, §15-6, §4-24.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_048::GROUP_HUDIE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_048::GROUP_CS_TAMER_OPTION;

use crate::decision::prompt::catalog::bt23_048::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_048::REVEAL_CS_TO;
use crate::decision::prompt::catalog::bt23_048::REVEAL_HUDIE;

/// Group A: "1 card with the [Hudie] trait" (any card type).
fn hudie_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt23_048::TRAIT_EXACT_1.matches(&d)
}
/// Group B: "1 Tamer card or Option card with the [CS] trait".
fn cs_tamer_or_option(d: &impl CardTraits) -> bool {
    (d.is_tamer_card() || d.is_option_card())
        && crate::card_query::catalog::bt23_048::TRAIT_EXACT_2.matches(&d)
}
/// The inherited play candidate: "1 play cost 5 or lower Digimon card with the [Hudie] trait".
fn hudie_digimon_le5(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::bt23_048::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = top of deck = `Vec` tail).
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A "1 card with the [Hudie] trait", group B "1 Tamer/Option
            // card with the [CS] trait" — "two DISTINCT offsets" is the window's unconditional cross-role
            // exclusion.
            let hudie_offsets = offsets_where(hudie_trait);
            let cs_offsets = offsets_where(cs_tamer_or_option);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_HUDIE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HUDIE.clone()),
                            eligible: joint_first_role_cands(&hudie_offsets, &cs_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_CS_TO.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_CS_TAMER_OPTION.clone()),
                            eligible: cs_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][Once Per Turn]`: the gated free play + the two riders on the played
/// instance (digivolve lock + scheduled end-of-opponent-turn deletion).
fn inherited_when_attacking_play(ctx: &ActivationCtx) -> RunResult {
    let play =
        play_one_card_from_zones_gated(ctx, &[Zone::Hand], |d| hudie_digimon_le5(&d), &PLAY_GATE)?;
    let Outcome::Sequence(play_ops) = play else {
        return Ok(play); // no candidate / declined → nothing played, no riders
    };
    if play_ops.is_empty() {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::then_sequence(play_ops, move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing); // the play was blocked — no instance to lock or delete
        };
        Ok(Outcome::Sequence(vec![
            // "can't digivolve" — PERMANENT (Q5567: surviving the scheduled deletion keeps the lock).
            Op::Restrict {
                iid: played_iid.clone(),
                restriction: Restriction::Digivolve,
                duration: Duration::Permanent,
            },
            // Q5567: prevented deletion does not cancel later opponent-end deletions.
            Op::ScheduleFutureLeave {
                repeat: true,
                iid: played_iid,
                when_turn_count: ctx.game.turn_count(),
                kind: FutureLeaveKind::Delete,
                at: FutureLeaveAt::OpponentTurnEnd,
            },
        ]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-048",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Black·Red Lv.2 cost 1" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ROCK,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hudie] trait and 1 Tamer card or Option card with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「フーディエ」を持つカード1枚と特徴に「CS」を持つテイマーカード/オプションカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「蝴蝶」特徵的卡片和1張擁有「CS」特徵的馴獸師卡/行動卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Hudie”特征的卡牌和1张拥有“CS”特征的驯兽师卡牌/选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't digivolve and is deleted at the end of your opponent's turn.",
                "【アタック時】[ターンに1回]自分の手札から、特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、相手のターン終了時、消滅する。",
                "【攻擊時】［每回合1次］從我方手牌中，1張擁有「蝴蝶」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在對方回合結束時消滅。",
                "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化，且当对方的回合结束时消灭。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUDIE_CARD: CardDef = CardDef {
        number: "T-HUD",
        name: "フーディエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static CS_OPTION: CardDef = CardDef {
        number: "T-CSOPT",
        name: "CsOption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big top for the attacker carrying the inherited Gotsumon.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weak security Digimon so the attack's check resolves without ending the game.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 → add the [Hudie] card + the [CS] Option, the filler to the deck bottom.
    #[test]
    fn on_play_adds_hudie_and_cs_tamer_or_option() {
        let reg = Registry::new(vec![&CARD, &HUDIE_CARD, &CS_OPTION, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-048".into()];
        // tail = top: revealed top 3 = HUDIE(o0), CS_OPTION(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-CSOPT".into(), "T-HUD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HUD".to_string()),
            "the [Hudie] card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CSOPT".to_string()),
            "the [CS] Option was added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to deck bottom"
        );
    }

    // Inherited [When Attacking]: play a ≤5-cost [Hudie] Digimon free; it carries the PERMANENT
    // digivolve lock and the scheduled end-of-opponent-turn deletion.
    #[test]
    fn inherited_plays_hudie_with_lock_and_scheduled_delete() {
        let reg = Registry::new(vec![&CARD, &HUDIE_CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50; // the played Hudie gets iid 50
        g.players[0].battle.push(inst(1, &["BT23-048", "T-TOP"]));
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 50 && i.stack_top().map(String::as_str) == Some("T-HUD")),
            "the [Hudie] Digimon was played from hand for free"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 50)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "the played Digimon can't digivolve (Q5567 — permanent lock)"
        );
        assert!(
            c.pending_future_leaves.iter().any(|fl| fl.iid == 50
                && fl.kind == FutureLeaveKind::Delete
                && fl.when_turn_count == 4
                && fl.repeat),
            "its deletion is scheduled for the end of the opponent's turn"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "Erika Test",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "ケラモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::HUDIE],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT23-048".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }

    // The inherited play is BLOCKED (§15-1-3 effect-play lock), so neither the permanent
    // can't-digivolve lock nor the scheduled deletion may land — the forecast they used to ride on
    // pointed at whichever instance took the number the blocked play left free.
    #[test]
    fn a_blocked_play_lands_neither_rider() {
        let reg = Registry::new(vec![&CARD, &HUDIE_CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT23-048", "T-TOP"]));
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "the lock blocked the play — the [Hudie] Digimon stayed in hand"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "the carrier did not inherit a lock meant for a card that never entered"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "no deletion is scheduled against a card this effect never played: {:?}",
            c.pending_future_leaves
        );
    }
}
