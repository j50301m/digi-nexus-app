//! EX9-032 Karakurumon（カラクルモン） — Yellow/Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//!   Puppet/LIBERATOR, Data.
//! Digivolve: Yellow/Purple Lv.4: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Puppet] trait: Cost 3.
//! Effect: [On Play] [When Digivolving] By deleting 1 of your Tokens or other [Puppet] trait Digimon,
//!         this Digimon may digivolve into a Digimon card with the [Puppet] trait in the hand without
//!         paying the cost.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by
//!         your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.
//! Security: (none)
//!
//! - digivolve: printed Yellow/Purple Lv.4 line = §4-24 two single-colour OR lines (cost 4); the SDC
//!   "Lv.4 w/[Puppet] trait: Cost 3" = one trait line (no colour gate).
//!
//! References: §15-7-5, §16-26.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_032::DIGIVOLVE_CARD_PICK;
use crate::decision::prompt::catalog::ex9_032::DIGIVOLVE_DELETE_PICK;
use crate::decision::prompt::catalog::ex9_032::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex9_032::LEAVE_DELETE_PICK;
use crate::decision::prompt::catalog::ex9_032::LEAVE_GATE;

/// The "1 of your Tokens or OTHER [Puppet] trait Digimon" delete candidates — a controller's
/// battle-area Token (§4-21) OR a [Puppet]-trait Digimon, always EXCLUDING `host` (the "other"
/// self-exclusion, §1). Shared by the digivolve cost and the leave-prevent cost.
fn token_or_other_puppet(ctx: &Ctx, host: Iid) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                d.is_token()
                    || (d.is_digimon()
                        && crate::card_query::catalog::ex9_032::TRAIT_EXACT_1.matches(&d))
            })
        })
        .collect()
}

/// The §16-26 free-digivolve targets: distinct [Puppet]-trait Digimon hand cards whose printed
/// lines accept `host`'s current top (cost waived, requirements re-validated).
fn blast_targets(ctx: &Ctx, host: Iid) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex9_032::TRAIT_EXACT_1.matches(&d)
        });
        if ok && ctx.blast_digivolve_sources(card).contains(&host) {
            out.push(hand_index);
        }
    }
    out
}

/// `[On Play]`/`[When Digivolving]`: optional "by deleting 1 Token/other [Puppet], digivolve this
/// into a [Puppet] hand card for free."
const ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let del_cands = token_or_other_puppet(ctx, me);
            // §15-7-5: the offer stands whenever the delete cost is payable — the hand [Puppet] card the
            // digivolve needs is read after it (the deletion can change what the line accepts).
            if del_cands.is_empty() {
                return Vec::new();
            }
            del_cands
        },
        prompt: &DIGIVOLVE_DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // §15-8-3-7: the hand list, and the "does this line accept self" read, are taken on the
        // post-cost board.
        let into_cards = blast_targets(ctx, me.clone());
        let Some(into) = ctx
            .pick_from_cards_prompt(
                into_cards
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                0,
                1,
                &DIGIVOLVE_CARD_PICK,
            )?
            .first()
            .and_then(|&i| into_cards.get(i))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::WithoutPaying,
        }]))
    }),
});

/// Inherited `[All Turns][Once Per Turn]` `When::WouldLeave` (W6): when SELF would leave other than
/// by YOUR effects, by deleting 1 of your Tokens or OTHER [Puppet] Digimon, prevent the leave.
static INHERITED_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        if by_player == Some(ctx.controller) {
            return false; // "other than by YOUR effects"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                token_or_other_puppet(ctx, host)
            },
            read: None,
            prompt: &LEAVE_DELETE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-032",
    name: "カラクルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Puppet] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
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
                "[On Play] [When Digivolving] By deleting 1 of your Tokens or other [Puppet] trait Digimon, this Digimon may digivolve into a Digimon card with the [Puppet] trait in the hand without paying the cost.",
                "【登場時】【進化時】自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、このデジモンを手札の特徴に「パペット型」を持つデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】消滅我方的指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「玩偶型」特徵的數碼寶貝卡。",
                "【登场时】【进化时】可消灭我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并可以不支付费用将此数码宝贝进化成手牌中拥有“玩偶型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方的指示物或我方1隻其他擁有「玩偶型」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PREVENT_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet] Lv.4 to satisfy the SDC line / a delete candidate.
    static PUPPET4: CardDef = CardDef {
        number: "T-PUP4",
        name: "Puppet4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A [Puppet] Lv.6 hand card whose line accepts a Lv.5 [Puppet] top (the free-digivolve target).
    static PUPPET6: CardDef = CardDef {
        number: "T-PUP6",
        name: "Puppet6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A Token to delete as the cost.
    static TOKEN: CardDef = CardDef {
        number: "T-TOK",
        name: "Puppet Token",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        token: true,
        ..CardDef::EMPTY
    };
    // A non-Puppet, non-token Digimon — must NOT be a delete candidate.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // Drivers for the inherited `When::WouldLeave` box: an effect-play whose [On Play] deletes the
    // highest-DP Digimon on one side. Highest-DP (not a pick) keeps the test's script about THIS
    // card's questions only. `OPP_DELETER` is played by the opponent (`by_player = Some(1)`,
    // preventable); `OWN_DELETER` by the controller (`Some(0)`, "your effects" — not preventable).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-DELO",
        name: "Oppdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OWN_DELETER: CardDef = CardDef {
        number: "T-DELS",
        name: "Selfdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(
                            crate::FilterData::your_digimon().exclude(ctx.self_iid.clone()),
                        )
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &PUPPET4,
            &PUPPET6,
            &TOKEN,
            &PLAIN,
            &OPP_DELETER,
            &OWN_DELETER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-PLAIN".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: delete a Token (cost) → free-digivolve self into a [Puppet] Lv.6 hand card.
    // §15-7-2: the Token can't be deleted by effects ⇒ the "by deleting" cost was not
    // executed ⇒ NO free blast digivolve (the [Puppet] Lv.6 stays in hand).
    #[test]
    fn an_undeletable_cost_withholds_the_free_digivolve() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        let mut token = inst(10, &["T-TOK"]);
        token.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(token);
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP6".into()];
        let mut e = Engine::new(g, &reg);
        // §15-7-4: a known unpayable cost offers neither payment nor its benefit.
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the cost was blocked — the Token is still there"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUP6".to_string()),
            "§15-7-2: the cost was not executed ⇒ no blast digivolve"
        );
    }

    #[test]
    fn on_play_deletes_token_and_free_digivolves() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP6".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 10),
            "the Token was deleted as the cost"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_bottom().is_some_and(|b| b == "EX9-032"))
            .expect("Karakurumon is still the base of its stack");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-PUP6"),
            "free-digivolved into the [Puppet] hand card"
        );
        assert_eq!(
            c.memory,
            9 - 7,
            "only the play cost was paid — the digivolution is free"
        );
    }

    #[test]
    fn declining_the_free_digivolve_keeps_the_deleted_token() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP6".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
                Answer::Indices(vec![]),
            ],
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 10));
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUP6".to_string())
        );
    }

    // The same box on the [When Digivolving] side, entered through the SDC [Puppet] Lv.4 line.
    #[test]
    fn when_digivolving_deletes_token_and_free_digivolves() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-PUP4"]));
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP6".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // A yellow Lv.4 [Puppet] base fits BOTH the colour line (4) and the SDC trait line
                // (3), so the engine asks which cost to pay before any card-effect question.
                Answer::Number(0),
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(me.stack(), ["T-PUP4", "EX9-032", "T-PUP6"]);
        assert!(c.players[0].battle.iter().all(|i| i.iid != 10));
        assert_eq!(c.memory, 9 - 3, "the cheaper SDC [Puppet] line");
    }

    // No delete candidate (only a non-Token non-[Puppet] Digimon): the whole optional is skipped —
    // no gate at all, so an unscripted pause would fail this test.
    #[test]
    fn no_delete_candidate_skips() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(10, &["T-PLAIN"]));
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP6".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_bottom().is_some_and(|b| b == "EX9-032"))
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-032"),
            "no free digivolve without a payable cost"
        );
        assert_eq!(c.players[0].hand, vec!["T-PUP6".to_string()]);
    }

    // Inherited W6: a leave caused by the OPPONENT's effect is prevented by deleting a Token.
    #[test]
    fn inherited_prevents_opponent_leave_by_deleting_token() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — they play the deleter
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["EX9-032", "T-PUP4"]));
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 10),
            "the Token paid for it"
        );
    }

    // Inherited W6: a leave caused by the CONTROLLER's OWN effect is not preventable ("other than by
    // your effects") — no gate is offered and the carrier is deleted with the Token still standing.
    #[test]
    fn inherited_does_not_prevent_own_effect_leave() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["EX9-032", "T-PUP4"]));
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[0].hand = vec!["T-DELS".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "your own effect deletes it"
        );
        assert!(c.players[0].battle.iter().any(|i| i.iid == 10));
    }

    // §15-7-2 (Q5599): the Token meant to pay the inherited W6 can't be deleted by effects,
    // so the cost goes unpaid and the carrier leaves after all.
    #[test]
    fn an_undeletable_token_lets_the_carrier_leave() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["EX9-032", "T-PUP4"]));
        let mut sac = inst(10, &["T-TOK"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the immune Token survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier left"
        );
    }

    // §15-7-5 (ruling 99): the delete cost stands on its own — with no [Puppet] hand card any of
    // its lines accept, the gate is still offered. Opting in really deletes the Token, no digivolve
    // follows, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_digivolve_gate_is_offered_with_no_reachable_puppet_in_hand() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        // T-PUP4 is a [Puppet] Digimon card, but it prints no digivolve line at all — nothing in
        // hand can ever accept this Lv.5 top.
        g.players[0].hand = vec!["EX9-032".into(), "T-PUP4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        let mut guard = 0;
        let mut saw_card_pick = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == DIGIVOLVE_CARD_PICK.en)
            {
                saw_card_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_card_pick, "the digivolve-target pick is never asked");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 10),
            "the cost really was paid — the Token was deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_bottom().is_some_and(|b| b == "EX9-032"))
            .expect("still on the field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX9-032"),
            "no digivolve — nothing in hand its lines accept"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUP4".to_string()),
            "the [Puppet] hand card stayed in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
