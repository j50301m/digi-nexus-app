//! BT15-101 MetalGarurumon（メタルガルルモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 / digivolve Blue 4 from Lv.5
//! Traits: Cyborg · Form Mega · Attribute Data
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name: Cost 4
//! [Effect]
//!   While you have a Tamer with [Matt Ishida] in its name and your opponent has a 10000 DP or higher
//!     Digimon, one of your [Gabumon] may digivolve into this card in your hand for a digivolution cost
//!     of 4, ignoring its digivolution requirements.
//!   ＜Evade＞
//!   [When Digivolving] 3 of your opponent's Digimon and Tamers can't suspend until the end of their
//!     turn.
//!   [All Turns] [Once Per Turn] When this Digimon becomes suspended, you may unsuspend it.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2598 — the conditional [Gabumon]→MetalGarurumon line (cost 4, ignore-reqs) may be used by an
//!   EFFECT that digivolves a battle-area [Gabumon] while the [Matt Ishida]-Tamer + opp-≥10000-DP
//!   condition holds.

use crate::card_query::catalog::bt15_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_101::CANT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt15_101::UNSUSPEND_SELF_GATE;

/// N6 condition: "while you have a Tamer with [Matt Ishida] in its name AND your opponent has a
/// Digimon with 10000 DP or higher". Evaluated in `Sim::digivolve_costs` (NOT collect_modifiers), so
/// reading effective DP here does NOT recurse.
fn matt_and_opp_10000(c: &PersistentCtx) -> bool {
    let opp = 1 - c.controller;
    let has_matt = c.game.battle(c.controller).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::PRINTED_1))
    });
    let opp_big = c.game.battle(opp).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && c.dp(&inst.iid()) >= 10000
    });
    has_matt && opp_big
}

/// The opponent's battle-area Digimon AND Tamers, excluding any already-chosen iids. Tamers have no
/// `Filter` constructor, so build the iid list by hand (the BT12-083 idiom).
fn opponent_digimon_or_tamers(ctx: &Ctx, chosen: &[Iid]) -> Vec<Iid> {
    let mut targets: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| !chosen.contains(iid))
        .collect();
    let opp = 1 - ctx.controller;
    {
        targets.extend(
            ctx.game
                .battle(opp)
                .filter(|i| !chosen.contains(&i.iid()))
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid()),
        );
    }
    targets
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut chosen: Vec<Iid> = Vec::new();
    // "3 of your opponent's Digimon and Tamers can't suspend" — three independent mass picks.
    for _ in 0..3 {
        let cands = opponent_digimon_or_tamers(ctx, &chosen);
        if cands.is_empty() {
            break;
        }
        let Some(victim) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &CANT_SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            break;
        };
        chosen.push(victim);
    }
    Ok(ops_or_nothing(
        Simultaneous::Restrict {
            targets: chosen,
            restriction: Restriction::Suspend,
            duration: Duration::UntilNextTurn,
        }
        .into_ops(),
    ))
}

fn may_unsuspend_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // self-trigger: only when THIS Digimon becomes suspended
    }
    if !ctx.activation_gate(&UNSUSPEND_SELF_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-101",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name: Cost 4
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("ガブモン"), // bare "[Gabumon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 4,
        condition: matt_and_opp_10000,
    }],
    properties: &[Property::Evade],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 3 of your opponent's Digimon and Tamers can't suspend until the end of their turn.",
                "【進化時】相手のターン終了まで、相手のデジモン/テイマー3体はレストできない。",
                "【進化時】在對方回合結束前，對方3隻數碼寶貝/馴獸師無法休息。",
                "【进化时】直到对方的回合结束为止，对方的3只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon becomes suspended, you may unsuspend it.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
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
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| may_unsuspend_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURUMON5: CardDef = CardDef {
        number: "T-GARU5",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIGFOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALLFOE: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn evade_icon_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-101"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガルルモン") && r.cost == 4 && r.level == Some(5))
        );
    }

    // [When Digivolving]: 3 opp Digimon AND Tamers can't suspend. A Tamer target gets the restriction.
    #[test]
    fn when_digivolving_restricts_three_incl_tamer() {
        let reg = Registry::new(vec![&CARD, &GARURUMON5, &SMALLFOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GARU5"])); // a Lv.5 [Garurumon]-name source
        g.players[0].hand = vec!["BT15-101".into()];
        g.players[0].deck = vec!["T-GABU".into(); 5];
        // Opponent: 2 Digimon + 1 Tamer (3 targets total).
        g.players[1].battle.push(inst(20, &["T-SML"]));
        g.players[1].battle.push(inst(21, &["T-SML"]));
        g.players[1].battle.push(inst(22, &["T-OTAM"])); // the Tamer target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("Garurumon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let picks: [crate::Iid; 3] = [20, 21, 22];
        let mut idx = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    let pick = picks.get(idx).copied().unwrap_or(20);
                    idx += 1;
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        for &iid in &[20, 21, 22] {
            let inst = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .expect("target on field");
            assert!(
                inst.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
                "iid {iid} can't suspend (Digimon or Tamer)"
            );
        }
        // The Tamer (iid 22) specifically received the restriction.
        let tamer = c.players[1].battle.iter().find(|i| i.iid == 22).unwrap();
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the Tamer target got the can't-suspend restriction"
        );
    }

    // Conditional line: with [Matt Ishida] + an opp ≥10000-DP Digimon, a [Gabumon] may digivolve into
    // MetalGarurumon for cost 4 (ignore reqs).
    #[test]
    fn gabumon_conditional_digivolve_with_matt_and_big_opp() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &MATT, &BIGFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"])); // the [Gabumon] source
        g.players[0].battle.push(inst(2, &["T-MATT"])); // [Matt Ishida] Tamer
        g.players[0].hand = vec!["BT15-101".into()];
        g.players[0].deck = vec!["T-GABU".into(); 5];
        g.players[1].battle.push(inst(10, &["T-BIG"])); // an opp with 11000 DP (≥10000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // resolve the [When Digivolving] restrict picks against the big opp (and decline extras).
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT15-101"),
            "Gabumon digivolved into MetalGarurumon (conditional line)"
        );
    }

    // Without the condition (small opp), the [Gabumon] conditional line is NOT available.
    #[test]
    fn gabumon_no_conditional_line_without_big_opp() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &MATT, &SMALLFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"]));
        g.players[0].battle.push(inst(2, &["T-MATT"]));
        g.players[0].hand = vec!["BT15-101".into()];
        g.players[0].deck = vec!["T-GABU".into(); 5];
        g.players[1].battle.push(inst(10, &["T-SML"])); // 5000 DP — condition not met
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no conditional line → the digivolve is rejected"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-GABU")),
            "Gabumon did NOT digivolve (condition unmet)"
        );
    }

    // [All Turns][OPT]: when MetalGarurumon becomes suspended, it may unsuspend itself.
    #[test]
    fn may_unsuspend_when_suspended() {
        let reg = Registry::new(vec![&CARD, &SMALLFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // MetalGarurumon attacks a player → it suspends on declaration → the [All Turns] box offers
        // an unsuspend.
        g.players[0].battle.push(inst(1, &["BT15-101"]));
        g.players[1].security = vec![SecCard::down("T-SML".into())];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // unsuspend self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "MetalGarurumon unsuspended itself after becoming suspended"
        );
    }
}
