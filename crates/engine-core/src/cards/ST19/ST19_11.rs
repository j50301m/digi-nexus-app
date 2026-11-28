//! ST19-11 Chaperomon（シャペロモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Puppet], Virus.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. If
//!         there are 3 or more Digimon, it further gets -3000 DP.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by
//!            your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't
//!            leave.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]`: -3000 DP to 1 opponent Digimon (a further -3000
//!   if there are 3+ Digimon in play — total -6000).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_11::DEBUFF;
use crate::decision::prompt::catalog::st19_11::LEAVE_GATE;
use crate::decision::prompt::catalog::st19_11::LEAVE_PICK;

// [On Play] [When Digivolving] 1 opponent Digimon -3000 (a further -3000 if 3+ Digimon).
fn debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing);
    };
    // "If there are 3 or more Digimon" — count all field Digimon (both players, §4-3-1 incl. egg).
    let total = ctx.all_digimons(Filter::any_digimon()).len();
    let delta = if total >= 3 { -6000 } else { -3000 };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta,
        duration: Duration::ThisTurn,
    }]))
}

// Inherited [All Turns][Once Per Turn] When this would leave the battle area other than by your
// effects, by deleting 1 Token/[Puppet] Digimon, it doesn't leave.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        // "other than by your effects": your OWN effect causing the leave does not trigger this.
        if by_player == Some(ctx.controller) {
            return false;
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon would leave" — a SELF-replacement only. `When::WouldLeave` is also
        // dispatched to OTHER instances by the M7 board-observer sweep; another card's
        // leave must neither prompt nor burn the `[Once Per Turn]` here.
        if iid != host {
            return false;
        }
        // Your Tokens OR other [Puppet] Digimon (excluding the leaving host).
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
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                            d.is_token()
                                || crate::card_query::catalog::st19_11::TRAIT_EXACT_1.matches(&d)
                        })
                    })
                    .collect()
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST19-11",
    name: "シャペロモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. If there are 3 or more Digimon, it further gets -3000 DP.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。デジモンが3体以上いるなら、このDPマイナス効果の数値-3000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。若場上存在數碼寶貝3隻以上，此DP值減少效果的數值-3000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。若场上存在3只或更多数码宝贝，则此DP减少效果的数值再-3000。",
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
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方的1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并使此数码宝贝不会离开。",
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
                run: |ctx| debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUP: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    // An opponent Option that bounces 1 of YOUR Digimon to hand (an effect-driven leave).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[], // colourless test helper → no §4-22 colour requirement to satisfy
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    // A Option that bounces 1 of YOUR OWN Digimon to hand (a leave caused BY YOUR effect).
    fn self_bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static SELF_BOUNCER: CardDef = CardDef {
        number: "T-SBN",
        name: "SelfBouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| self_bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A host Digimon that ShinMonzaemon... no — a generic Lv.6 host that sits ON TOP of Chaperomon
    // (so Chaperomon's INHERITED ＜would leave＞ effect protects the host above it, §4-3-3).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // W6: Chaperomon's INHERITED effect protects the HOST above it. The opponent bounces the host (a
    // leave "other than by your effects"); by deleting a [Puppet] Digimon, the host doesn't leave.
    #[test]
    fn inherited_would_leave_prevents_opponent_bounce_by_deleting_a_puppet() {
        let reg = Registry::new(vec![&CARD, &PUP, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's bounce effect
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        // p0's host stack: [Chaperomon (digivolution card), Hostmon (top)] → the inherited ＜would
        // leave＞ benefits Hostmon. Plus a separate [Puppet] Digimon (iid 2) as the sacrifice.
        g.players[0].battle = vec![inst(1, &["ST19-11", "T-HOST"]), inst(2, &["T-PUP"])];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p1 picks which p0 Digimon to bounce → the host (iid 1).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // p0's WouldLeave gate: yes, pay to prevent.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // p0 picks the [Puppet] sacrifice (iid 2).
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host didn't leave (W6 paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Puppet] Digimon was deleted as the cost"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HOST"),
            "the host was NOT bounced to hand"
        );
    }

    // W6 negative: a leave caused BY YOUR OWN effect ("other than by your effects") does NOT trigger
    // the inherited prevention — even with a [Puppet] available to sacrifice, the host IS bounced.
    #[test]
    fn would_leave_does_not_trigger_on_your_own_effect() {
        let reg = Registry::new(vec![&CARD, &PUP, &SELF_BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0's OWN bounce effect
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        // p0's host stack [Chaperomon, Hostmon] + a [Puppet] that COULD be sacrificed (but won't be).
        g.players[0].battle = vec![inst(1, &["ST19-11", "T-HOST"]), inst(2, &["T-PUP"])];
        g.players[0].hand = vec!["T-SBN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p0 picks its own host (iid 1) to bounce. No WouldLeave gate should follow.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host WAS bounced — W6 must not fire on your own effect"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Puppet] was NOT sacrificed (no W6 offer for your own effect)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HOST"),
            "the host returned to hand"
        );
    }

    // A plain opponent Digimon (the -3000 DP target).
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // box #0 [On Play] (real drive): playing Chaperomon weakens 1 opponent Digimon by -3000 DP
    // (only 2 Digimon in play, so the "3 or more" second -3000 does not apply).
    #[test]
    fn on_play_weakens_opponent_by_3000() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-11".into()];
        g.players[1].battle = vec![inst(2, &["T-OPP4"])];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            5000 - 3000,
            "[On Play] applied -3000 DP"
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off the printed Yellow Lv.4 cost-3 line.
    #[test]
    fn when_digivolving_weakens_opponent_by_3000() {
        // A Yellow Lv.4 digivolve source.
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP4, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source
        g.players[0].hand = vec!["ST19-11".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(2, &["T-OPP4"])];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST19-11"),
            "the digivolve landed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000 - 3000,
            "[When Digivolving] applied -3000 DP"
        );
    }

    // §15-7-2 (Q5599): the only [Puppet] sacrifice can't be deleted by effects, so the W6
    // cost goes unpaid — and an unpaid cost buys no prevention. The host is bounced after all.
    #[test]
    fn an_undeletable_puppet_lets_the_bounce_through() {
        let reg = Registry::new(vec![&CARD, &PUP, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        let mut sac = inst(2, &["T-PUP"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![inst(1, &["ST19-11", "T-HOST"]), sac];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Puppet] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the host left"
        );
    }
}
