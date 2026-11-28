//! BT17-041 ShineGreymon: Burst Mode ACE（シャイングレイモン：バーストモードACE） — Digimon / Yellow / Lv.7 / DP 15000 / play 8 / digivolve
//!   Yellow 5 from Lv.6 / Mega / Vaccine / [Light Dragon].
//! Effect: [Special Digivolution Condition] [Digivolve] [ShineGreymon]: Cost 4
//!         [Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] You may play 1 Tamer card from your hand without paying the
//!           cost. Then, 1 of your opponent's Digimon gets -5000 DP for the turn for each of your
//!           Tamers.
//!         [When Attacking] By suspending up to 2 of your yellow Tamers, for each one, this Digimon
//!           gains ＜Security A. +1＞ for the turn.
//! [Special Rule] ＜Overflow (-5)＞ (As this card moves from the battle area or under a card to
//!   another area, lose 5 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[3] `[When Attacking]`: "by suspending up to 2 of your YELLOW Tamers, for each one, gain
//!   ＜Security A. +1＞ for the turn" — an "up to 2" mass suspend pick (label only), then grant
//!   self `SecurityAttack(n)` (= n × +1) for the turn only after the full chosen cost succeeds.
//!
//! References: §2-3-1-2, §2-3-1-3, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_041::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt17_041::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt17_041::SUSPEND_TAMERS_PICK;

/// "1 Tamer card" — any Tamer (the ＜Blast Digivolve＞ pairing plays any Tamer from hand).
fn any_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
}

/// How many field Tamers the controller has (for the "-5000 per your Tamer" scaling).
fn your_tamer_count(ctx: &Ctx) -> i32 {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count() as i32
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT17-041");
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

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(play) =
        pick_free_play_from_zones_gated(ctx, &[Zone::Hand], any_tamer, &PLAY_TAMER_GATE)?
    else {
        return debuff_per_tamer(ctx);
    };
    Ok(Outcome::then_sequence(vec![play], |ctx, _| {
        debuff_per_tamer(ctx)
    }))
}

fn debuff_per_tamer(ctx: &Ctx) -> RunResult {
    let tamers = your_tamer_count(ctx);
    if tamers == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -5000 * tamers,
        duration: Duration::ThisTurn,
    }]))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::SuspendCards {
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i.iid())
                            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            count: CostCardCount::UpTo(2),
            prompt: &SUSPEND_TAMERS_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            // The entire selected cost must complete; scale the reward by actual suspend reports.
            let n = applied
                .reports()
                .iter()
                .map(|report| report.count())
                .sum::<usize>() as i32;
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::SecurityAttack(n),
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-041",
    name: "シャイングレイモン：バーストモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [ShineGreymon]: Cost 4 (w/[ShineGreymon] in name).
        DigivolveReq {
            cost: 4,
            name_exact: Some("シャイングレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    // §2-3-1-4: "ACE" is a name suffix — match "ShineGreymon: Burst Mode" too.
    also_named: &["シャイングレイモン：バーストモード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 Tamer card from your hand without paying the cost. Then, 1 of your opponent's Digimon gets -5000 DP for the turn for each of your Tamers.",
                "【登場時】【進化時】自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。その後、ターン終了まで、相手のデジモン1体を自分のテイマー1体ごとに、DP-5000。",
                "【登場時】【進化時】從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。之後，在回合結束前，我方每有1隻馴獸師，對方1隻數碼寶貝的DP值-5000。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。此后，直到回合结束为止，我方的场上每存在1张驯兽师，对方1只数码宝贝的DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By suspending up to 2 of your yellow Tamers, for each one, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【アタック時】黄の自分のテイマー2体までをレストさせることで、この効果でレストした1体ごとに、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【攻擊時】使我方至多2隻黃色馴獸師休息，每有1隻以此效果休息的馴獸師，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【攻击时】可将我方的最多2张黄色驯兽师转换为休息状态，通过此效果每有1张转换为休息状态的驯兽师，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHINE6: CardDef = CardDef {
        number: "T-SG6",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_alias_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-041"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve),
            "＜Blast Digivolve＞"
        );
        assert!(
            crate::test_name_is(&CARD, "シャイングレイモン：バーストモード"),
            "ACE-stripped alias"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("シャイングレイモン") && r.cost == 4)
        );
        assert!(CARD.properties.contains(&Property::Overflow(5)));
    }

    // [On Play]: play a yellow Tamer free, then opp -5000 per your Tamer (2 Tamers after play → -10000).
    #[test]
    fn on_play_plays_tamer_and_debuffs_per_tamer() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-041".into(), "T-YT".into()];
        g.players[0].battle.push(inst(1, &["T-YT"], false)); // 1 existing Tamer
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 11000 → -10000 = 1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the Tamer
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .filter(|i| i.stack_top().map(String::as_str) == Some("T-YT"))
                            .count(),
                        2,
                        "play must finish before the DP question"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YT") && i.iid != 1),
            "the Tamer was played from hand"
        );
        // 2 Tamers (the existing + the played) → -10000 → 11000 - 10000 = 1000.
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "-5000 × 2 Tamers");
        let mut r = e.act(Action::Pass);
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                _ => panic!("unexpected end-turn decision: {:?}", e.decision()),
            });
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            11000,
            "the DP reduction ends with this turn"
        );
    }

    // [When Attacking]: suspend 2 yellow Tamers → gain ＜Security A. +2＞ for the turn.
    #[test]
    fn when_attacking_suspends_tamers_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-041"], false)); // the attacker
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // yellow Tamer #1
        g.players[0].battle.push(inst(3, &["T-YT"], false)); // yellow Tamer #2
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2, 3])) // suspend both yellow Tamers
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("t2")
                .suspended,
            "Tamer 2 suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("t3")
                .suspended,
            "Tamer 3 suspended"
        );
        // ＜Security A. +2＞ (= 2 × +1) → with 3 security, the player attack checks 3 cards (+2 over 1).
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the attack checks exactly three security cards"
        );
    }

    // Both Tamers are legal before either member of the simultaneous cost changes.
    #[test]
    fn simultaneous_suspend_cost_checks_both_tamers_before_either_changes() {
        static LOCKED_AFTER_FIRST: CardDef = CardDef {
            number: "T-SECOND-TAMER",
            name: "Second Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if is_suspended(ctx.game, &ctx.game.test_reference(2)) {
                        vec![Modifier::Restrict(Restriction::Suspend)]
                    } else {
                        vec![]
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &LOCKED_AFTER_FIRST, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["BT17-041"], false),
            inst(2, &["T-YT"], false),
            inst(3, &["T-SECOND-TAMER"], false),
        ];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2, 3])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "two simultaneous suspends grant two extra checks"
        );
    }

    // Regression: "up to 2 of your yellow Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a candidate — it is
    // suspended for the grant. (The printed read answered "blue" and offered nothing.)
    #[test]
    fn when_attacking_offers_a_tamer_that_is_yellow_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-041"], false));
        let mut tamer = inst(2, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut offered = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    offered = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(offered, "the Tamer is yellow NOW ⇒ offered as a cost");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended,
            "suspended for the ＜Security A. +1＞ grant"
        );
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: a legal source blasts into this card for free.
    #[test]
    fn hand_counter_blast_digivolve() {
        let reg = Registry::new(vec![&CARD, &SHINE6, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → the counter window opens when they attack
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SG6"], false)); // the blast source (Yellow Lv.6 ShineGreymon)
        g.players[0].hand = vec!["BT17-041".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    let selected = labels
                        .iter()
                        .position(|label| label.en.contains("ShineGreymon"))
                        .expect("the original exact-name condition is offered");
                    e.answer_choice(Answer::Number(selected as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // blast source = iid 1
                }
                // After the blast, the On Play/When Digivolving box may offer a Tamer play + debuff —
                // decline both (the blast is what we test).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-041")),
            "blast-digivolved into ShineGreymon: Burst Mode ACE"
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play], but via a real digivolve): play a yellow
    // Tamer free, then opp -5000 per your Tamer (2 Tamers after play → -10000).
    #[test]
    fn when_digivolving_plays_tamer_and_debuffs_per_tamer() {
        let reg = Registry::new(vec![&CARD, &SHINE6, &YELLOW_TAMER, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SG6"], false)); // Yellow Lv.6 source
        g.players[0].hand = vec!["BT17-041".into(), "T-YT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // 1 existing Tamer
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 11000 → -10000 = 1000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0),        // digivolve-line pick (both lines accept "ShineGreymon")
                Answer::Indices(vec![0]), // play-the-Tamer gate
                Answer::Indices(vec![0]), // play the hand Tamer
                Answer::Iids(vec![10]),   // debuff target
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YT") && i.iid != 2),
            "the Tamer was played from hand"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "-5000 × 2 Tamers");
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. BT13-020 / BT25-104 [ShineGreymon: Burst Mode] and EX4-074 [ShineGreymon: Ruin Mode] all
    /// contain the bracketed name; so, through its ACE alias, does this card itself.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "シャイングレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "シャイングレイモン：バーストモード",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"], false));
        g.players[0].battle.push(inst(2, &["T-CT"], false));
        g.players[0].hand = vec!["BT17-041".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [ShineGreymon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[ShineGreymon: Burst Mode] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
