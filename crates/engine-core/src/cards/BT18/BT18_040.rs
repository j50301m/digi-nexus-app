//! BT18-040 Dynasmon ACE（デュナスモンACE） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play cost 7 / Mega / Data /
//!   [Holy Warrior][Royal Knight].
//! Digivolve: Yellow·Red Lv.5: Cost 4.
//! Effect: [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without
//!           paying the cost.)
//!         ＜Raid＞
//!         [On Play] [When Digivolving] [When Attacking] By trashing your top security card, 1 of your
//!           opponent's Digimon gets -6000 DP until the end of their turn.
//!         [All Turns] While you have 3 or fewer security cards, this Digimon gains ＜Blocker＞ and gets
//!           +4000 DP.
//! Special Rule: ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_040::COST_GATE;
use crate::decision::prompt::catalog::bt18_040::TARGET_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT18-040");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// The public security cost is optional; the target is chosen after actual payment.
const ON_PLAY_DIGIVOLVING_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        let has_security = ctx.game.security_len(p) > 0;
        if !has_security {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the target is chosen only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -6000,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// `[All Turns]` `Scope::This`: while the controller has ≤3 security cards, SELF gains ＜Blocker＞ + 4000
/// DP. The gate reads the controller's live security count (a STATIC board read — no recursion).
fn while_few_security_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.security_len(pctx.controller) <= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT18-040",
    name: "デュナスモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Yellow·Red Lv.5 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "Dynasmon" too.
    also_named: &["デュナスモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Raid,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] By trashing your top security card, 1 of your opponent's Digimon gets -6000 DP until the end of their turn.",
                "【登場時】【進化時】【アタック時】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【登場時】【進化時】【攻擊時】從我方安全區最上面廢除1張卡片，並在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【登场时】【进化时】【攻击时】可丢弃我方安防区最上方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_DIGIVOLVING_ATTACKING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_DIGIVOLVING_ATTACKING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_DIGIVOLVING_ATTACKING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_few_security_condition,
            grants: &[Modifier::Keyword(Property::Blocker), Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "デュナスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "デュナスモン"));
        assert!(crate::test_name_is(&CARD, "デュナスモンACE"));
    }

    // [On Play]: trash the top security card → an opponent Digimon -6000 DP.
    #[test]
    fn on_play_trashes_security_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-040".into()];
        g.players[0].security = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // 11000 DP
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top security trashed (the cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            11000 - 6000,
            "opponent Digimon -6000 DP"
        );
    }

    // effect[3] [When Attacking]: same body, driven via Action::Attack.
    #[test]
    fn when_attacking_trashes_security_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-040"], false));
        g.players[0].security = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // 11000 DP
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The mandatory -6000 DP pick (min:1); decline the optional ＜Raid＞ redirect prompt
                // (also a ChooseDigimon with the same options, min:0) so the declared Player target stays.
                DecisionKind::ChooseDigimon {
                    options, min: 1, ..
                } if options.contains(&20) => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top security trashed (the cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            11000 - 6000,
            "opponent Digimon -6000 DP from the [When Attacking] box"
        );
    }

    // [All Turns]: with ≤3 security, Dynasmon gains ＜Blocker＞ and +4000 DP; with 4+ it does not.
    #[test]
    fn few_security_grants_blocker_and_dp() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-040"], false));
        g.players[0].security = vec!["T-JUNK".into(); 3]; // ≤3
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞ with ≤3 security"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000 + 4000,
            "+4000 DP with ≤3 security"
        );
        // 4 security → no buff.
        g.players[0].security = vec!["T-JUNK".into(); 4];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ with 4 security"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "no +4000 with 4 security"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal source blast-digivolves into the ACE for free.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // a Lv.5 yellow/red source
        g.players[0].hand = vec!["BT18-040".into()];
        g.players[0].security = vec!["T-JUNK".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [When Digivolving] -6000 DP target (the opponent's iid 10).
                DecisionKind::ChooseDigimon { options, min, .. } if min >= 1 => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                // Pay the security cost so the [When Digivolving] box runs to its target.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let pay = e.decision().is_some_and(|d| {
                        d.prompt
                            .label
                            .as_ref()
                            .is_some_and(|l| l.en == COST_GATE.en)
                    });
                    e.answer_choice(Answer::Bool(pay))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 0, "the security cost was paid");
        assert!(
            c.players[1].trash.iter().any(|card| card == "T-L5"),
            "the -6000 DP attacker lost the battle against the blocking ACE"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-040"),
            "blast-digivolved into the ACE"
        );
    }
    #[test]
    fn security_cost_is_optional_even_without_a_benefit() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD, &JUNK]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec![JUNK.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ));
            assert_eq!(e.game().players[0].security.len(), 1);
            assert_eq!(e.answer_choice(Answer::Bool(pay)), StepResult::Idle);
            assert_eq!(e.game().players[0].security.len(), usize::from(!pay));
            assert_eq!(e.game().players[0].trash.len(), usize::from(pay));
            assert_eq!(e.game().memory, 1);
        }
    }
}
