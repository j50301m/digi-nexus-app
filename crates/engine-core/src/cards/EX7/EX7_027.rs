//! EX7-027 Chaperomon（シャペロモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Virus,
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   ＜Overclock ([Puppet] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or other
//!     [Puppet] trait Digimon, this Digimon attacks a player without suspending.)
//!   [When Digivolving] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand
//!     without paying the cost.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by
//!   your effects, by deleting 1 of your Tokens or other [Puppet] trait Digimon, it doesn't leave.
//! [Security] (none)
//!
//! References: §15-7, §16-34.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_027::LEAVE_GATE;
use crate::decision::prompt::catalog::ex7_027::LEAVE_PICK;
use crate::decision::prompt::catalog::ex7_027::PLAY_PUPPET_GATE;

/// A hand card that is a level-3 Digimon with the [Puppet] trait.
fn is_level3_puppet(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_level().equal_to(3)
        && crate::card_query::catalog::ex7_027::TRAIT_EXACT_1.matches(&def)
}

/// `[When Digivolving]`: may play 1 level-3 [Puppet] Digimon from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_level3_puppet, &PLAY_PUPPET_GATE)
}

/// Inherited `[All Turns][Once Per Turn]`: when the host would leave other than by your effects, by
/// deleting 1 Token/[Puppet] Digimon, it doesn't leave.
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
        // dispatched to OTHER instances by the M7 board-observer sweep; another card's leave must
        // neither prompt nor burn the `[Once Per Turn]` here.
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
                                || crate::card_query::catalog::ex7_027::TRAIT_EXACT_1.matches(&d)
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
    number: "EX7-027",
    name: "シャペロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost.",
                "【進化時】自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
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

    // A level-3 [Puppet] Digimon to play for free.
    static PUP3: CardDef = CardDef {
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
    // A non-[Puppet] level-3 Digimon (not a candidate) + a spare [Puppet] to sacrifice.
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
    // A Lv.6 host that sits ON TOP of Chaperomon (so the INHERITED ＜would leave＞ protects it).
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
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    // A Yellow Lv.4 to digivolve Chaperomon onto, plus a non-[Puppet] deck filler.
    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn candidate_predicate_only_level3_puppet() {
        assert!(is_level3_puppet(LiveCard::loose(&PUP3)));
        assert!(
            !is_level3_puppet(LiveCard::loose(&HOST)),
            "a Lv.6 host is not a level-3 [Puppet] candidate"
        );
    }

    // [When Digivolving]: opt in → play the level-3 [Puppet] Digimon from hand for free.
    #[test]
    fn plays_level3_puppet_free() {
        let reg = Registry::new(vec![&CARD, &PUP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX7-027"])];
        g.players[0].hand = vec!["T-PUP3".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-027".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        zone: Zone::Hand,
                        ..
                    }
                )),
                "plays the level-3 [Puppet] Digimon for free, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: the same `[When Digivolving]` (effect[0]) driven through `Engine` —
    // the sibling above builds a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn when_digivolving_plays_level3_puppet_through_engine() {
        let reg = Registry::new(vec![&CARD, &PUP3, &YEL4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].hand = vec!["EX7-027".into(), "T-PUP3".into()];
        g.players[0].deck = vec!["T-FIL".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "the level-3 [Puppet] Digimon was played from hand"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUP3".to_string()),
            "it left the hand"
        );
        assert_eq!(
            c.memory,
            6 - 3,
            "only the digivolution cost was paid — the play was free"
        );
    }

    // Inherited W6: the opponent bounces the host (a leave "other than by your effects"); by deleting a
    // [Puppet] Digimon, the host doesn't leave. Reverting the prevent (or the delete cost) fails this.
    #[test]
    fn inherited_would_leave_prevents_opponent_bounce_by_deleting_a_puppet() {
        let reg = Registry::new(vec![&CARD, &PUP, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's bounce effect
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        // p0's host stack [Chaperomon (buried), Hostmon (top)] + a separate [Puppet] to sacrifice.
        g.players[0].battle = vec![inst(1, &["EX7-027", "T-HOST"]), inst(2, &["T-PUP"])];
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
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // p1 bounces the host
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // p0's WouldLeave gate: pay
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2])) // p0 sacrifices the [Puppet]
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
    }

    // W6 negative: a leave caused BY YOUR OWN effect does NOT trigger the prevention.
    #[test]
    fn would_leave_does_not_trigger_on_your_own_effect() {
        let reg = Registry::new(vec![&CARD, &PUP, &HOST]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX7-027", "T-HOST"]), inst(2, &["T-PUP"])];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-027".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(0), // caused by the controller's OWN effect
                battle: false,
                kind: LeaveKind::default(),
            },
            When::WouldLeave,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a leave caused by your own effect does not trigger the inherited prevention"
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
        g.players[0].battle = vec![inst(1, &["EX7-027", "T-HOST"]), sac];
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
