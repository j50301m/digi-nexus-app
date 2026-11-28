//! BT25-016 GrapLeomon（グラップレオモン） — Digimon / Red·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beastkin]/[Iliad]/[TS].
//! Digivolve: Red Lv.4: Cost 4 / Green Lv.4: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your
//!     Digimon may attack.
//!   [All Turns] When a Digimon with 13000 DP or more attacks, this Digimon may digivolve into
//!     [Marsmon] or [Callismon] in the hand without paying the cost.
//! [Inherited]
//!   ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)
//! Q&A: Q6264 — triggers for EITHER side's attack. Q6262 — a passive "[All Turns] while suspended
//!   +1000" that reaches 13000 via the declaration suspend DOES trigger (the suspend and the buff
//!   are simultaneous with the attack). Q6263 — a `[When Attacking]` buff that only LATER pushes
//!   the DP to 13000+ does NOT trigger (the DP is read "upon the attack").
//!
//! Q&A references: Q2698.

use crate::card_query::catalog::bt25_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_016::DP_PICK;

use crate::decision::prompt::catalog::bt25_016::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt25_016::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_016::DIGIVOLVE_PICK;

/// `[On Play]`/`[When Digivolving]`: +3000 to 1 of your Digimon, then 1 of your Digimon may
/// attack (the unqualified "may attack" idiom — player OR Digimon target, declinable).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(yours, 1, 1, &DP_PICK)?
        .first()
        .cloned()
    else {
        return then_may_attack(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| then_may_attack(ctx),
    ))
}

/// "Then, 1 of your Digimon may attack." — asked on the board the +3000 left (§15-8-3-7);
/// skipped while inside an attack (Q2698 idiom).
fn then_may_attack(ctx: &Ctx) -> RunResult {
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() || ctx.game.current_attack().is_some() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(yours, 0, 1, &ATTACKER_PICK)?
            .first()
            .map(|attacker| {
                vec![Op::EndOfTurnAttack {
                    attacker: attacker.clone(),
                    suspend: true,
                }]
            })
            .unwrap_or_default(),
    ))
}

/// `[All Turns]` (shared by the `WhenYouAttack` / `WhenOpponentAttacks` boxes): a 13000+ DP
/// Digimon (either side, effective DP at trigger time) attacked → this Digimon may digivolve
/// into [Marsmon]/[Callismon] in the hand for free.
fn attack_trigger(ctx: &Ctx) -> bool {
    let Event::Attacking {
        facts: Some(ref facts),
        ..
    } = ctx.event.clone()
    else {
        return false;
    };
    facts.dp().matches(|dp| dp >= 13000)
}

fn big_attacker_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Bare-bracket [Marsmon]/[Callismon] = exact names (§2-3-1-2, alias-aware) whose printed
    // digivolution line accepts this Digimon (the cost is waived, the requirements are not).
    let cands: Vec<usize> = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::WithoutPaying, // "without paying the cost"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-016",
    name: "グラップレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
                "[On Play] [When Digivolving] 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may attack.",
                "【登場時】【進化時】ターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When a Digimon with 13000 DP or more attacks, this Digimon may digivolve into [Marsmon] or [Callismon] in the hand without paying the cost.",
                "【お互いのターン】DP13000以上のデジモンがアタックしたとき、このデジモンを手札の「マルスモン」/「カリスモン」にコストを支払わず進化できる。",
                "【雙方回合】DP值13000以上的數碼寶貝攻擊時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「瑪爾斯獸」/「卡利斯托獸」。",
                "【双方的回合】当DP为13000或更高的数码宝贝进行攻击时，可以不支付费用将此数码宝贝进化成手牌中的“玛尔斯兽”/“卡利斯兽”。",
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
        // [All Turns] "when a Digimon … attacks" — either side: two side-split broadcasts.
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| big_attacker_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| big_attacker_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Marsmon]-named Lv.6 whose special line (Lv.5 w/[TS]: Cost 3) accepts GrapLeomon.
    static MARS: CardDef = CardDef {
        number: "T-MARS",
        name: "マルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A 13000-DP attacker on our side.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A small attacker (never reaches 13000).
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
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
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: +3000 to itself for the turn, the attack declined.
    #[test]
    fn on_play_buffs_and_attack_declinable() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-016".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            10000,
            "+3000 for the turn"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into GrapLeomon buffs itself +3000, attack
    // declined.
    #[test]
    fn when_digivolving_buffs_and_attack_declinable() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SMALL"]));
        g.players[0].hand = vec!["BT25-016".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![1]), Answer::Iids(vec![])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 + 3000,
            "+3000 for the turn"
        );
    }

    // [All Turns] `WhenOpponentAttacks` (effect index 3): the opponent's 13000-DP Digimon attacks
    // → GrapLeomon digivolves into the hand [Marsmon] for free.
    #[test]
    fn opponent_big_attack_offers_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &MARS, &BIG, &FILL]);
        let mut g = base();
        g.memory = -5; // p1's turn's memory headroom
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["BT25-016"]));
        g.players[0].hand = vec!["T-MARS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(2, &["T-BIG"]));
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-MARS"),
            "GrapLeomon digivolved into [Marsmon]"
        );
    }

    // [All Turns]: our 13000-DP Digimon attacks → GrapLeomon digivolves into the hand [Marsmon]
    // for free (memory untouched by the digivolve).
    #[test]
    fn big_own_attack_offers_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &MARS, &BIG, &FILL]);
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT25-016"]));
        g.players[0].battle.push(inst(2, &["T-BIG"]));
        g.players[0].hand = vec!["T-MARS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-MARS"),
            "GrapLeomon digivolved into [Marsmon]"
        );
        assert_eq!(c.memory, 5, "\"without paying the cost\" — no memory paid");
    }

    // A sub-13000 attacker never opens the digivolve window.
    #[test]
    fn small_attack_is_silent() {
        let reg = Registry::new(vec![&CARD, &MARS, &SMALL, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-016"]));
        g.players[0].battle.push(inst(2, &["T-SMALL"]));
        g.players[0].hand = vec!["T-MARS".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(DIGIVOLVE_GATE.text()),
                "no digivolve offer under 13000 DP"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MARS"),
            "[Marsmon] stayed in hand"
        );
    }

    // The name half of the same filter: a 13000-DP attacker with a Digimon in hand that is NOT
    // [Marsmon] or [Callismon] gets no offer, however well its line would fit.
    #[test]
    fn a_hand_digimon_that_is_not_marsmon_is_not_offered() {
        // Its printed line accepts this Digimon; only the NAME keeps it out.
        static OTHER: CardDef = CardDef {
            number: "T-OTHER",
            name: "Othermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(5),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER, &BIG, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-016"]));
        g.players[0].battle.push(inst(2, &["T-BIG"]));
        g.players[0].hand = vec!["T-OTHER".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            assert_ne!(
                e.decision().expect("d").prompt.label.as_ref(),
                Some(DIGIVOLVE_GATE.text()),
                "the face names [Marsmon]/[Callismon], so nothing else is offered"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-OTHER"),
            "the unnamed Digimon stayed in hand"
        );
    }

    // Inherited ＜Security A. +1＞ while buried.
    #[test]
    fn inherited_security_attack_plus_1() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-016", "T-BIG"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞"
        );
    }

    // "Then, 1 of your Digimon may attack." is asked on the board the +3000 left.
    #[test]
    fn attack_question_arrives_after_the_buff_applied() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-016".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 1, .. } => {
                    e.answer_choice(Answer::Iids(vec![40]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if label.as_ref() == Some(&ATTACKER_PICK) =>
                {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 40),
                        10000,
                        "the +3000 is on the board when the attack question is asked"
                    );
                    checked = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(checked);
        assert_eq!(r, StepResult::Idle);
    }
}
