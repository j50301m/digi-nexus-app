//! EX10-073 Deusmon（デウスモン） — Digimon / Black·White / Lv.6 / DP 13000 / play cost 13 / God/Appmon / God /
//!   [Omnipotence]/[Leviathan].
//! Digivolve: 黒 Lv.5から5; 全 極から5 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Warudamon] & [Cometmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Security A. +1＞ ＜Link +1＞ (Add 1 to this Digimon's maximum links.)
//!   [When Digivolving] [End of Opponent's Turn] You may link 1 Digimon card from your hand to this
//!     Digimon without paying the cost. Then, you may link 1 Digimon card from this Digimon's
//!     digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, delete 1 of
//!     your opponent's Digimon with the lowest play cost.
//!
//! References: Q5188, Q5396.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_073::DELETE_LOWEST;
use crate::decision::prompt::catalog::ex10_073::LINK_DVC_PICK;
use crate::decision::prompt::catalog::ex10_073::LINK_HAND_PICK;

/// A Digimon card with a ＜Link＞ box (Q5396) — the free-link candidate.
fn digimon_with_link(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.link().is_some()
}

/// `[When Digivolving]`/`[End of Opponent's Turn]`: two chained gated free-link halves onto ITSELF —
/// half 1 from the hand, half 2 from own digivolution cards. Both re-validate the ＜Link＞ condition
/// against this host (`link_condition_ok`, Q5396).
fn free_link_hand_then_dvc(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    // ── half 1: "link 1 Digimon card from your hand to this Digimon…" ──
    let mut hand_cands: Vec<(usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(digimon_with_link)
                && ctx.link_condition_ok(c, p, &me)
            {
                hand_cands.push((i, c.clone()));
            }
        }
    }
    if !hand_cands.is_empty() {
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some((idx, _)) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &LINK_HAND_PICK)?
            .first()
            .and_then(|&j| hand_cands.get(j).cloned())
        {
            return Ok(Outcome::then_sequence(
                vec![Op::LinkCardWithPayment {
                    host: me.clone(),
                    source: LinkCardSource::Hand(idx),
                    payment: Payment::WithoutPaying, // 「コストを支払わずに」
                }],
                move |ctx, _| link_from_dvc(ctx, me),
            ));
        }
    }
    link_from_dvc(ctx, me)
}

fn link_from_dvc(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;

    // ── half 2: "Then, link 1 Digimon card from this Digimon's digivolution cards to this
    // Digimon…" ── (own-stack source, below the top). The candidate check reads the live stack; the
    // `LinkCard` op re-resolves + re-validates at apply time, so it is safe even after half 1.
    let mut dvc_cands: Vec<(usize, CardId)> = Vec::new();
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(digimon_with_link)
                && ctx.link_condition_ok(c, p, &me)
            {
                dvc_cands.push((si, c.clone()));
            }
        }
    }
    if !dvc_cands.is_empty() {
        let locations: Vec<_> = dvc_cands
            .iter()
            .map(|&(position, _)| (me.clone(), position))
            .collect();
        if let Some(card) = ctx
            .choose_under_locations_prompt(&locations, (0, 1), &LINK_DVC_PICK)?
            .first()
            .cloned()
        {
            return Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
                host: me,
                source: LinkCardSource::OwnStack(card),
                payment: Payment::WithoutPaying, // 「コストを支払わずに」
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

/// NEW-1 `[All Turns][Once Per Turn]` `When::LinkCardsTrashed` (subject-keyed to THIS host — no host
/// gate needed): delete 1 of the opponent's Digimon with the lowest play cost.
fn link_trashed_delete_lowest(ctx: &Ctx) -> RunResult {
    common::delete_one_lowest_opponent(
        ctx,
        |ctx, iid| ctx.game.effective_play_cost(ctx.registry, &iid),
        &DELETE_LOWEST,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX10-073",
    name: "デウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 5. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::OMNIPOTENCE, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "コメットモン",
            from_name: "ワルダモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ワルダモン",
            from_name: "コメットモン",
            cost: 0,
        },
    ],
    properties: &[Property::SecurityAttack(1), Property::LinkPlus(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Opponent’s Turn]",
                "【進化時】【相手のターン終了時】",
                "【進化時】【對方回合結束時】",
                "【进化时】【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Opponent’s Turn] You may link 1 Digimon card from your hand to this Digimon without paying the cost. Then, you may link 1 Digimon card from this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【進化時】【相手のターン終了時】自分の手札から、デジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。その後、このデジモンの進化元から、デジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【進化時】【對方回合結束時】從我方手牌中，1張數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。之後，從此數碼寶貝的進化元中，1張數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【进化时】【对方的回合结束时】可以从我方的手牌中，不支付费用将1张数码宝贝卡牌与此数码宝贝链接。此后，可以从此数码宝贝的进化源中，不支付费用将1张数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, delete 1 of your opponent’s Digimon with the lowest play cost.",
                "【お互いのターン】[ターンに1回]このデジモンのリンクカードが効果で破棄されたとき、最も登場コストが低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］此數碼寶貝的連線卡片因效果而被廢除時，消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当此数码宝贝的链接卡牌因效果被丢弃时，消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_link_hand_then_dvc(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_link_hand_then_dvc(ctx),
            },
        ),
        Effect::new(
            When::LinkCardsTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_trashed_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Digimon link card with a ＜Link＞ box (the free-link candidate / trashable link).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "T-LINK",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives NEW-1).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "T-LTRASH",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Two opponent Digimon with distinct play costs (the LOW one is the delete target).
    static OPP_LO: CardDef = CardDef {
        number: "T-OPPLO",
        name: "T-OPPLO",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-OPPHI",
        name: "T-OPPHI",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        assert!(pairs.contains(&("ワルダモン", "コメットモン")));
        assert!(pairs.contains(&("コメットモン", "ワルダモン")));
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::LinkPlus(1)));
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "linkable as an Appmon for App Fusion"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 5)
        );
    }

    // A black Lv.5 digivolve source without a ＜Link＞ box; tests can place a separate linkable
    // card beneath it to exercise the own-stack half.
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // box #0 [When Digivolving] (real drive): both chained free-link halves reach their own pauses.
    #[test]
    fn when_digivolving_free_links_from_hand() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LINK]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK", "T-SRC5"], &[])); // the digivolve source
        g.players[0].hand = vec!["EX10-073".into(), "T-LINK".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut hand_linked = false;
        let mut dvc_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo if !hand_linked => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } if !hand_linked => {
                    hand_linked = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    let host = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("the digivolved Deusmon");
                    assert!(
                        host.links().iter().any(|c| c == "T-LINK"),
                        "the hand link is committed before the under-card question"
                    );
                    dvc_gate_seen = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            hand_linked && dvc_gate_seen,
            "both linked halves reached their live pauses"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved Deusmon");
        assert_eq!(host.stack_top().map(String::as_str), Some("EX10-073"));
        assert_eq!(
            host.links(),
            vec!["T-LINK".to_string(), "T-LINK".to_string()],
            "both hand and under-card links resolved for free"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-LINK"));
        assert_eq!(c.memory, 10 - 5, "only the digivolve cost 5 was paid");
    }

    // box #1 [End of Opponent's Turn] (real drive): the same body at the end of the opponent's turn.
    #[test]
    fn end_of_opponent_turn_free_links_from_hand() {
        let reg = Registry::new(vec![&CARD, &LINK, &OPP_LO]);
        let mut g = base();
        g.turn = 1; // the opponent's turn; advancing out of Main ends it
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK", "EX10-073"], &[]));
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-OPPLO".into(); 3];
        g.players[1].deck = vec!["T-OPPLO".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut declined_hand = false;
        let mut accepted_dvc = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } if !declined_hand => {
                    declined_hand = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    let host = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("デウスモン");
                    assert!(
                        host.links().is_empty(),
                        "the declined hand link did not resolve"
                    );
                    assert!(
                        e.game().players[0].hand.iter().any(|c| c == "T-LINK"),
                        "declining the first half kept the hand card available"
                    );
                    accepted_dvc = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            declined_hand && accepted_dvc,
            "declining the first half still reaches the second"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-LINK".to_string()]),
            "the under-card link resolved after the hand half was declined"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-LINK"));
    }

    // NEW-1: when an effect trashes one of Deusmon's link cards, delete the opponent's LOWEST
    // play-cost Digimon (forced when the min is unique — no pick).
    #[test]
    fn link_trashed_deletes_lowest_cost_opp() {
        let reg = Registry::new(vec![&CARD, &LINK, &LINK_TRASHER, &OPP_LO, &OPP_HI]);
        let mut g = base();
        let mut host = inst(1, &["EX10-073"], &["T-LINK"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-LTRASH"], &[]));
        g.players[1].battle.push(inst(10, &["T-OPPLO"], &[])); // cost 3 — deleted
        g.players[1].battle.push(inst(11, &["T-OPPHI"], &[])); // cost 12 — survives
        let mut e = Engine::new(g, &reg);
        // The min is unique (cost 3) → no tie pick; the whole chain resolves without a decision.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest play-cost opponent Digimon (cost 3) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher play-cost opponent Digimon survives"
        );
    }
}
