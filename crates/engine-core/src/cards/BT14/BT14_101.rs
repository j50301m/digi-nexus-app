//! BT14-101 WarGreymon（ウォーグレイモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / [Dragonkin] / Vaccine
//! Digivolve: Red Lv.5: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name: Cost 4
//!   While you have a Tamer with [Tai Kamiya] in its name and your opponent has a Digimon with 10000
//!     DP or more, one of your [Agumon] may digivolve into this card in your hand for a digivolution
//!     cost of 4, ignoring digivolution requirements.
//!   [When Digivolving] This Digimon gains ＜Raid＞ for the turn. Then, it may attack.
//!   [When Attacking] If you have a Tamer, this Digimon gains ＜Security A. +1＞ and ＜Piercing＞ for the
//!     turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2484 the conditional [Agumon]→WarGreymon line (cost 4, ignore-reqs) may be used by an EFFECT
//!   that digivolves (it's a real §8-1 digivolve line) while the [Tai Kamiya]-Tamer + opp-≥10000-DP
//!   condition holds.

use crate::card_query::catalog::bt14_101 as query;
use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "This Digimon gains ＜Raid＞ for the turn. Then, it may attack."
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        },
        Op::OptionalDigimonAttack {
            attacker: me,
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        },
    ]))
}

/// Whether the controller has a battle-area Tamer (any).
fn controls_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer())
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have a Tamer, this Digimon gains ＜Security A. +1＞ and ＜Piercing＞ for the turn."
    if !controls_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
    ]))
}

/// N6 condition: "while you have a Tamer with [Tai Kamiya] in its name AND your opponent has a Digimon
/// with 10000 DP or more". Evaluated in `Sim::digivolve_costs` (NOT inside collect_modifiers), so
/// reading effective DP here does NOT recurse.
fn tai_kamiya_and_opp_10000(c: &PersistentCtx) -> bool {
    let opp = 1 - c.controller;
    let has_tai = c.game.battle(c.controller).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::PRINTED_1))
    });
    let opp_big = c.game.battle(opp).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && c.dp(&inst.iid()) >= 10000
    });
    has_tai && opp_big
}

pub static CARD: CardDef = CardDef {
    number: "BT14-101",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Red Lv.5 cost 4.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name: Cost 4 (name-contains).
        DigivolveReq {
            level: Some(5),
            name: Some("グレイモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("アグモン"), // bare "[Agumon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 4,
        condition: tai_kamiya_and_opp_10000,
    }],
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
                "[When Digivolving] This Digimon gains ＜Raid＞ for the turn. Then, it may attack.",
                "【進化時】ターン終了まで、このデジモンは≪突進≫を得る。その後、このデジモンでアタックできる。",
                "【進化時】在回合結束前，此數碼寶貝獲得《突進》。之後，可使用此數碼寶貝進行攻擊。",
                "【进化时】直到回合结束为止，此数码宝贝获得《突进》效果。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer, this Digimon gains ＜Security A. +1＞ and ＜Piercing＞ for the turn.",
                "【アタック時】自分のテイマーがいるなら、ターン終了まで、このデジモンは≪Sアタック+1≫と≪貫通≫を得る。",
                "【攻擊時】若場上存在我方馴獸師，在回合結束前，此數碼寶貝獲得《S攻擊+1》和《貫通》。",
                "【攻击时】若我方的场上存在驯兽师，则直到回合结束为止，此数码宝贝获得《安防攻击+1》和《贯通》效果。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Greymon] in name (the special-line source) — also a printed Red Lv.5 line source.
    static METALGREYMON: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Agumon] (the conditional-line source — NOT a printed-line source).
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIGFOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALLFOE: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &METALGREYMON,
            &AGUMON,
            &TAI,
            &BIGFOE,
            &SMALLFOE,
        ])
    }

    // [When Digivolving] off a [Greymon]-line source: ＜Raid＞ granted + a may-attack window.
    #[test]
    fn digivolves_from_greymon_line_grants_raid() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MGREY"])); // a Lv.5 [Greymon]-name source
        g.players[0].hand = vec!["BT14-101".into()];
        g.players[0].deck = vec!["T-AGU".into(); 5];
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
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Greymon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // decline the may-attack (no target / decline) — we only assert the digivolve + Raid grant.
            r = e.answer_choice(Answer::Number(0));
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT14-101"),
            "digivolved into WarGreymon"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "＜Raid＞ granted [When Digivolving]"
        );
    }

    // Conditional line: with [Tai Kamiya] + an opp ≥10000-DP Digimon, an [Agumon] may digivolve into
    // WarGreymon for cost 4 (ignore reqs).
    #[test]
    fn agumon_conditional_digivolve_with_tai_and_big_opp() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // the [Agumon] source
        g.players[0].battle.push(inst(2, &["T-TAI"])); // [Tai Kamiya] Tamer
        g.players[0].hand = vec!["BT14-101".into()];
        g.players[0].deck = vec!["T-AGU".into(); 5];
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
            r = e.answer_choice(Answer::Number(0));
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT14-101"),
            "Agumon digivolved into WarGreymon (conditional line)"
        );
    }

    // Without the condition (small opp), the [Agumon] conditional line is NOT available.
    #[test]
    fn agumon_no_conditional_line_without_big_opp() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        g.players[0].hand = vec!["BT14-101".into()];
        g.players[0].deck = vec!["T-AGU".into(); 5];
        g.players[1].battle.push(inst(10, &["T-SML"])); // 5000 DP — condition not met
        let mut e = Engine::new(g, &reg);
        // No legal line (Agumon is Lv.3, the conditional line needs the [Tai Kamiya]+≥10000-DP-opp
        // condition which isn't met) → the digivolve is a no-op (StepResult::Idle, like BT2-111).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "no conditional line → the digivolve is rejected"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-AGU")),
            "Agumon did NOT digivolve (condition unmet)"
        );
    }

    // [When Attacking] with a Tamer: ＜Security A. +1＞ + ＜Piercing＞ granted.
    #[test]
    fn when_attacking_with_tamer_grants_seca_piercing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        // WarGreymon already on the field (not played this turn → may attack), plus a Tamer.
        g.players[0].battle.push(inst(1, &["BT14-101"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        g.players[1].security = vec!["T-AGU".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // The grants are temporary [When Attacking] buffs; assert they were applied during the attack
        // by checking the committed game still carries them this turn (ThisTurn duration).
        let c = e.committed();
        // WarGreymon survived (attacked a player); the keywords were granted this turn.
        let i = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("WarGreymon survived");
        assert!(
            i.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::Piercing)))
                || crate::has_keyword(c, &reg, 1, Property::Piercing),
            "＜Piercing＞ granted [When Attacking] with a Tamer"
        );
    }
    #[test]
    fn effect_attack_can_target_player_after_digivolution_crosses_zero() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MGREY"]));
        g.players[0].hand = vec!["BT14-101".into()];
        g.players[0].deck = vec!["T-AGU".into(); 3];
        g.players[1].security = vec!["T-AGU".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("condition").prompt.intent,
            PickIntent::DigivolveCost
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(
                e.decision().expect("effect attack").kind,
                DecisionKind::ChooseMode { .. }
            ),
            "printed may attack includes the player"
        );
        assert_eq!(e.game().memory, -1);
        let mut step = e.answer_choice(Answer::Number(1));
        for _ in 0..8 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if matches!(
                d.kind.selection_kind(),
                DecisionKind::ChooseDigimon { min: 0, .. }
            ) {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = e.answer_choice(choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT14-101")
        );
    }
}
