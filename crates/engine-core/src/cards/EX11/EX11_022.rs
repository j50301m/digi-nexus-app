//! EX11-022 Karakurumon（カラクルモン） — Digimon / Yellow·Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Puppet]/[LIBERATOR].
//! Digivolve: Yellow·Purple Lv.4: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Yellow/purple Lv.4 w/[Puppet] trait: Cost 3
//! [Effect]
//!   ＜Scapegoat＞
//!   [On Play] [When Digivolving] You may play 1 [Puppet] trait Digimon card with 4000 DP or less from
//!     your hand or trash without paying the cost. At turn end, delete the Digimon this effect played.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.
//! [Security] (none)
//! Q&A:
//!   Q5809 — the [On Play] [When Digivolving]-played Digimon IS deleted at the end-of-turn deletion
//!     timing.
//!   Q5810 — that end-of-turn deletion and any simultaneously-triggering end-of-turn effect are
//!     turn-player-ordered.
//!
//! - digivolve: printed Yellow·Purple Lv.4 line = §4-24 two single-colour OR lines (cost 4); the SDC
//!   "Yellow/purple Lv.4 w/[Puppet] trait: Cost 3" = a colour+trait gate. §4-24: a "yellow/purple"
//!   dual-colour requirement splits into TWO single-colour OR lines (a Digimon whose colours include
//!   yellow OR purple + Lv.4 + [Puppet] qualifies).
//!
//! References: §16-32.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_022::LEAVE_DELETE_PICK;
use crate::decision::prompt::catalog::ex11_022::LEAVE_GATE;
use crate::decision::prompt::catalog::ex11_022::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_022::PLAY_PICK;

/// "a [Puppet]-trait Digimon card with 4000 DP or less" (the play candidate).
fn puppet_le4000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_dp_at_most(4000)
        && crate::card_query::catalog::ex11_022::TRAIT_EXACT_1.matches(&d)
}

/// The "1 of your Tokens or OTHER [Puppet] trait Digimon" delete candidates — a controller's
/// battle-area Token (§4-21) OR a [Puppet]-trait Digimon, always EXCLUDING `host` (§1 "other").
fn token_or_other_puppet(ctx: &Ctx, host: Iid) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                d.is_token()
                    || (d.is_digimon()
                        && crate::card_query::catalog::ex11_022::TRAIT_EXACT_1.matches(&d))
            })
        })
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: optionally play 1 [Puppet] ≤4000 DP from hand/trash for free,
/// then schedule that instance for end-of-turn deletion (Q5809). Built inline so the played iid can
/// be tied to the `Op::DeleteAtEndOfTurn` rider (`applied.played`, EX10-020 idiom).
fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidate (zone, index, card) triples across hand then trash.
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(puppet_le4000) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(puppet_le4000) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Trash => CardZone::Trash,
                _ => CardZone::Hand,
            })
            .collect();
        let pick = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(opts, zones, 1, 1, &PLAY_PICK),
        )?;
        let Some((zone, index, _)) = pick.first().and_then(|&j| cands.get(j).cloned()) else {
            return Ok(Outcome::Nothing);
        };
        // "the Digimon this effect played" is read off the post-op board (`applied.played`).
        // The source zone may be the trash, so BT23-014's from-trash lock blocks this play as well as
        // the §15-1-3 one — and a forecast `next_iid` would then name the next card that really enters.
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            |_ctx, applied| {
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // blocked play — nothing was played, nothing is deleted
                };
                // "At turn end, delete the Digimon this effect played" (Q5809/Q5810).
                Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                    duration: EndOfTurnDuration::EveryTurn,
                    iid: played_iid,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][Once Per Turn]` `When::WouldLeave` (EX9-032 idiom): when SELF would leave
/// other than by YOUR effects, by deleting 1 of your Tokens or OTHER [Puppet] Digimon, prevent it.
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
    number: "EX11-022",
    name: "カラクルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Yellow·Purple Lv.4 line = two single-colour OR lines.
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
        // [Special Digivolution Condition] "Yellow/purple Lv.4 w/[Puppet]: Cost 3" = §4-24 two
        // single-colour OR lines, each also gated on the [Puppet] trait.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Scapegoat],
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
                "[On Play] [When Digivolving] You may play 1 [Puppet] trait Digimon card with 4000 DP or less from your hand or trash without paying the cost. At turn end, delete the Digimon this effect played.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「パペット型」を持つDP4000以下のデジモンカード1枚をコストを支払わずに登場できる。ターン終了時、この効果で登場したデジモンを消滅させる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，1張擁有「玩偶型」特徵DP值4000以下的數碼寶貝卡不需耗費消耗值即可登場。回合結束時，消滅以此效果登場的數碼寶貝。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“玩偶型”特征且DP不高于4000的数码宝贝卡牌。当回合结束时，消灭通过此效果登场的数码宝贝。",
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
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方1隻指示物或我方其他擁有「玩偶型」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方1只替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并使此数码宝贝不会离开。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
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

    // A [Puppet] Lv.3 DP-2000 Digimon (a play candidate + a delete candidate).
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A [Puppet] Lv.4 DP-5000 Digimon (NOT a play candidate — DP > 4000 — but a valid Lv.4 base).
    static PUPPET4: CardDef = CardDef {
        number: "T-PUP4",
        name: "Puppet4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A Token (delete candidate for the leave prevent).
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Scapegoat));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        // The SDC trait lines exist at cost 3.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["パペット型"] && r.cost == 3 && r.level == Some(4))
        );
    }

    // A p1 Tamer whose [Main] deletes iid 1 — an OPPONENT effect leave, the only kind the inherited
    // box answers.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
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

    // [On Play] (effect index 0): the same free [Puppet] play + EOT delete rider, reached by paying
    // Karakurumon's printed play cost from hand.
    #[test]
    fn on_play_plays_puppet_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-022".into(), "T-PUP3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // T-PUP3, the only ≤4000 DP [Puppet]
            ],
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PUP3"))
            .expect("the [Puppet] was played");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the played [Puppet] is scheduled for end-of-turn deletion"
        );
        assert!(c.players[0].hand.is_empty(), "both cards left the hand");
        assert_eq!(
            c.memory,
            10 - 7,
            "only Karakurumon's own play cost was paid — the [Puppet] was free"
        );
    }

    // Inherited (effect index 2), through the Engine: the opponent's effect would delete the
    // carrier, and deleting the Token instead keeps it on the board.
    #[test]
    fn inherited_prevent_survives_an_opponent_effect_deletion() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3, &TOKEN, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -8; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-022", "T-PUP4"])); // carrier wearing the box
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        g.players[1].battle.push(inst(2, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![10])))), // delete the Token as the cost
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did not leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "the Token paid the prevent cost"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TOK"),
            "§4-7-10: a Token ceases to exist rather than going to the trash"
        );
    }

    // [When Digivolving]: play a [Puppet] ≤4000 DP from hand for free, scheduled for EOT deletion.
    #[test]
    fn when_digivolving_plays_puppet_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // Karakurumon digivolves from a Lv.4 [Puppet] base.
        g.players[0].battle.push(inst(1, &["T-PUP4"]));
        g.players[0].hand = vec!["EX11-022".into(), "T-PUP3".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The digivolve cost-line choice (PUPPET4 matches both the Yellow Lv.4 line and the
                // cheaper Yellow Lv.4 [Puppet] line → distinct costs prompt a ChooseMode) needs a Number.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PUP3"))
            .expect("the [Puppet] was played");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the played [Puppet] is scheduled for end-of-turn deletion"
        );
    }

    // Inherited: a leave by the OPPONENT's effect is prevented by deleting a Token.
    #[test]
    fn inherited_prevents_opponent_leave_by_deleting_token() {
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let reg = Registry::new(vec![&CARD, &PUPPET4, &TOKEN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (they're causing the leave)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PUP4", "EX11-022"]));
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-022".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1), // opponent's effect → NOT "your effects"
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let (outcome, resolved) = crate::sim::Sim::test_cost_body(&CARD.effects[2], &ctx, &answers)
            .expect("cost resolves");
        assert!(
            !resolved.players[0].battle.iter().any(|inst| inst.iid == 10),
            "the Token actually left"
        );
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
    }

    // Inherited: a leave by the CONTROLLER's OWN effect is NOT prevented ("other than by your effects").
    #[test]
    fn inherited_does_not_prevent_own_effect_leave() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PUP4", "EX11-022"]));
        g.players[0].battle.push(inst(10, &["T-TOK"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-022".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(0), // controller's own effect
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[2].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // §15-7-2 (Q5599): the Token meant to pay the inherited W6 can't be deleted by effects,
    // so the cost goes unpaid and the carrier leaves after all.
    #[test]
    fn an_undeletable_token_lets_the_carrier_leave() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3, &TOKEN, &KILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-022", "T-PUP4"]));
        let mut sac = inst(10, &["T-TOK"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(2, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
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

    // The [On Play] free play is BLOCKED (§15-1-3 effect-play lock), so the [Puppet] stays
    // in hand and no end-of-turn delete is scheduled — Karakurumon itself entered on the number the
    // forecast used to hand out, and must not be the one deleted.
    #[test]
    fn a_blocked_play_schedules_no_end_of_turn_delete() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].hand = vec!["EX11-022".into(), "T-PUP3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUP3"),
            "the effect-play lock blocked the free play — the [Puppet] stayed in hand"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played by the effect, so nothing is scheduled for deletion: {:?}",
            c.pending_eot_deletes
        );
    }
}
