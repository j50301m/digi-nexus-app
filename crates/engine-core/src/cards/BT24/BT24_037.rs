//! BT24-037 Silphymon（シルフィーモン） — Digimon / Yellow·Red / Lv.5 / DP 8000 / play 8 / Ultimate / Free /
//!   [Beastkin]/[Iliad]/[TS].
//! Digivolve: Yellow·Red Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[TS] trait: Cost 3
//!   [DNA Digivolve] Yellow Lv.4 + red/green Lv.4: Cost 0 (the red/green OR = TWO `DnaReq` lines).
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the turn. Then,
//!     1 of your Digimon may attack. If DNA digivolving, 1 of your Digimon gains
//!     ＜Security A. +1＞ and +5000 DP for the turn.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower yellow, red or [TS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower yellow, red or [TS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A: Q5616 — DP→0 waits for the post-effect §17 rule check. Q5617 — the
//!   "1 of your Digimon may attack" is declinable. Q5618/Q5619 — the leave-play pool = a Lv.4 or
//!   lower YELLOW or RED Digimon card, OR a Lv.4 or lower [TS]-trait Digimon card (top AND
//!   inherited boxes alike).
//!
//! The DNA grant follows attack declaration; attack resolution waits for this effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_037::DEBUFF_PICK;

use crate::decision::prompt::catalog::bt24_037::ATTACK_PICK;
use crate::decision::prompt::catalog::bt24_037::GRANT_PICK;
use crate::decision::prompt::catalog::bt24_037::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_037::PLAY_PICK;

/// Q5618/Q5619: a Lv.4-or-lower Digimon card that is yellow OR red OR has the [TS] trait.
fn le4_yellow_red_or_ts(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (d.printed_colors().contains(&Color::Yellow)
            || d.printed_colors().contains(&Color::Red)
            || crate::card_query::catalog::bt24_037::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]/[When Digivolving]`: -5000 → optional attack → the "if DNA digivolving" grant.
fn debuff_attack_grant(ctx: &Ctx) -> RunResult {
    let dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: -5000,
            duration: Duration::ThisTurn,
        });
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // "Then, 1 of your Digimon may attack." (Q5617 declinable; Q5223 idiom: a new attack can't be
        // declared while one is in flight — the clause is skipped then.)
        if ctx.game.current_attack().is_none() {
            let attackers = ctx.all_digimons(Filter::your_digimon());
            if !attackers.is_empty()
                && let Some(a) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), true, &ATTACK_PICK)?
            {
                ops.push(Op::EndOfTurnAttack {
                    attacker: a,
                    suspend: true,
                });
            }
        }
        let next = move |ctx: &Ctx| -> RunResult {
            let mut ops = Vec::new();
            // "If DNA digivolving, 1 of your Digimon gains ＜Security A. +1＞ and +5000 DP for the turn."
            if dna
                && let Some(t) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)?
            {
                ops.push(Op::GrantKeyword {
                    targets: vec![t.clone()],
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                });
                ops.push(Op::ModifyDp {
                    iid: t,
                    delta: 5000,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(if ops.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(ops)
            })
        };
        if ops.is_empty() {
            next(ctx)
        } else {
            Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
        }
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// `[All Turns][OPT]` (top + inherited): when this Digimon would leave other than by YOUR effects,
/// you may play 1 Lv.≤4 yellow/red/[TS] Digimon card from its digivolution cards for free
/// (BT23-032 verbatim idiom).
fn would_leave_play_under(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    // "other than by your effects" — an own-effect leave is excluded; a battle/rule leave
    // (`by_player: None`) and an opponent-effect leave both qualify.
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Digivolution cards only — never the active top (the window's index domain).
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| le4_yellow_red_or_ts(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-037",
    name: "シルフィーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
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
    // [DNA Digivolve] Yellow Lv.4 + red/green Lv.4: Cost 0 — the red/green OR = two lines.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, 1 of your Digimon may attack. If DNA digivolving, 1 of your Digimon gains ＜Security A. +1＞ and +5000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-5000。その後、自分のデジモン1体でアタックできる。ジョグレス進化していたなら、ターン終了まで、自分のデジモン1体は≪Sアタック+1≫を得て、DP+5000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-5000。之後，可以使用我方1隻數碼寶貝進行攻擊。若進行合體進化，在回合結束前，我方1隻數碼寶貝獲得《S攻擊+1》、DP值+5000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-5000。此后，可以用我方的1只数码宝贝进行攻击。若进行了合步进化，则直到回合结束为止，我方的1只数码宝贝获得《安防攻击+1》效果，且DP+5000。",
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
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower yellow, red or [TS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「TS」を持つか黄/赤のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「TS」特徵或黃色/紅色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“TS”特征或颜色为黄色/红色的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower yellow, red or [TS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「TS」を持つか黄/赤のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「TS」特徵或黃色/紅色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“TS”特征或颜色为黄色/红色的数码宝贝卡牌。",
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
                run: |ctx| debuff_attack_grant(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_attack_grant(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yell4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An effect-deletion driver (an Option that deletes 1 chosen Digimon).
    fn del_any(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::any_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_any(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(4) && r.cost == 3)
        );
        assert_eq!(CARD.dna.len(), 2, "red/green OR = two DnaReq lines");
        assert!(
            CARD.dna
                .iter()
                .all(|r| r.cost == 0 && r.left.color == Some(Color::Yellow))
        );
        assert!(CARD.dna.iter().any(|r| r.right.color == Some(Color::Red)));
        assert!(CARD.dna.iter().any(|r| r.right.color == Some(Color::Green)));
    }

    // The DNA grant follows either attack acceptance or refusal.
    #[test]
    fn dna_digivolve_fires_the_grant_branch() {
        for attack in [false, true] {
            let reg = Registry::new(vec![&CARD, &Y4, &G4, &OPP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["T-Y4"]));
            g.players[0].battle.push(inst(2, &["T-G4"]));
            g.players[0].hand = vec!["BT24-037".into()];
            g.players[0].deck = vec!["T-Y4".into(); 2];
            g.players[1].battle.push(inst(20, &["T-OPP"]));
            g.players[1].security = vec!["T-Y4".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 15 {
                guard += 1;
                let d = e.decision().expect("d");
                if matches!(e.decision().unwrap().kind, DecisionKind::ChooseMode { .. }) {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 20), 7000);
                }
                if d.prompt.label.as_ref() == Some(&GRANT_PICK) {
                    assert_eq!(
                        e.events()
                            .iter()
                            .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. })),
                        attack
                    );
                    assert_eq!(
                        e.game().players[1].security.len(),
                        3,
                        "attack resolution waits for the grant"
                    );
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                        e.answer_choice(Answer::Iids(vec![20]))
                    }
                    // The grant must precede the accepted attack's security checks.
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(attack))
                    }
                    DecisionKind::ChooseMode {
                        decline: Some(decline),
                        ..
                    } => e.answer_choice(Answer::Number(if attack {
                        1 - decline as i32
                    } else {
                        decline as i32
                    })),
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                        options.first().copied().into_iter().collect(),
                    )),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            let c = e.committed();
            assert_eq!(c.memory, 3, "DNA cost 0");
            assert_eq!(crate::effective_dp(c, &reg, 20), 12000 - 5000, "-5000");
            let merged = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("BT24-037"))
                .expect("Silphymon on the field");
            assert!(
                crate::has_keyword(c, &reg, merged.iid, Property::SecurityAttack(1)),
                "the DNA branch granted ＜Security A. +1＞"
            );
            assert_eq!(
                crate::effective_dp(c, &reg, merged.iid),
                8000 + 5000,
                "the DNA branch granted +5000 DP"
            );
            assert_ne!(r, StepResult::AwaitDecision);
            assert_eq!(
                c.players[1].security.len(),
                if attack { 1 } else { 3 },
                "the grant applies before security checks"
            );
        }
    }

    // A NORMAL digivolve (the yellow Lv.4 line): the -5000 fires, the DNA branch does not.
    #[test]
    fn normal_digivolve_skips_the_dna_branch() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].hand = vec!["BT24-037".into()];
        g.players[0].deck = vec!["T-Y4".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 12000 - 5000);
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "not a DNA digivolution → no ＜Security A. +1＞ grant"
        );
    }

    // WouldLeaveSelf (top box): an OPPONENT-effect deletion lets a Lv.≤4 yellow under-card be
    // played for free; Silphymon itself still leaves.
    #[test]
    fn would_leave_by_opponent_effect_plays_under_card() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4", "BT24-037"]));
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the §4-22 blue colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Silphymon still leaves (a non-preventing trigger)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "the Lv.4 yellow under-card was played for free"
        );
    }

    // "Other than by YOUR effects": an own-effect deletion never offers the gate.
    #[test]
    fn own_effect_leave_does_not_offer_the_play() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4", "BT24-037"]));
        g.players[0].battle.push(inst(2, &["T-OPP"])); // the deleter's blue colour source
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("the leave gate must not be offered for an own-effect leave")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "no under-card play on an own-effect leave"
        );
    }

    // Box coverage: [On Play] (effect[0], same body as [When Digivolving]) — playing
    // Silphymon from hand fires the -5000 (the DNA branch is skipped, not a digivolution).
    #[test]
    fn on_play_debuffs_and_skips_dna_branch() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-037".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 12000 - 5000, "-5000");
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-037"))
            .expect("Silphymon on the field");
        assert!(
            !crate::has_keyword(c, &reg, played.iid, Property::SecurityAttack(1)),
            "a plain play is not a DNA digivolution → no grant"
        );
    }

    // Box coverage: the inherited [All Turns][OPT] WouldLeaveSelf (effect[3]) — with
    // Silphymon buried, an opponent-effect deletion of the whole instance still lets a Lv.≤4
    // yellow under-card be played for free.
    #[test]
    fn inherited_would_leave_by_opponent_effect_plays_under_card() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        // bottom→top: the yellow Lv.4 material, Silphymon (buried → inherited active), the top.
        g.players[0]
            .battle
            .push(inst(1, &["T-Y4", "BT24-037", "T-OPP"]));
        g.players[1].battle.push(inst(20, &["T-OPP"])); // §4-22 colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the whole stacked instance still leaves"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "the buried Lv.4 yellow material was played for free"
        );
    }
}
