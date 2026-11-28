//! BT23-037 Tentomon（テントモン） — Digimon / Green·Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Insectoid]/[Hudie]/[CS].
//! Digivolve: Green·Yellow Lv.2: Cost 1. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS]
//!   trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [CS] trait, reduce
//!     the digivolution cost by 1.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the
//!     [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't
//!     digivolve and is deleted at the end of your opponent's turn.
//! [Security] (none)
//! Q&A: Q5299 — the [Your Turn] cost cut does NOT trigger from the breeding area. Q5300 — the played
//!   Digimon can be suspended by e.g. ＜Alliance＞ afterwards (it enters unsuspended, normal rules).
//!   Q5565 — the played Digimon is deleted at every opponent-end timing; preventing deletion
//!   does not remove the "can't digivolve" restriction. Q5566 — the
//!   end-of-turn delete and other end-of-turn triggers are simultaneous; the turn player orders them.
//!
//! References: §1-3-9, §3-4-7-3, §8-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_037::PLAY_GATE;

/// "a Digimon card with the [CS] trait" — the digivolve-INTO predicate of the cost cut.
fn into_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_037::TRAIT_EXACT_1.matches(&d)
}

/// "1 play cost 5 or lower Digimon card with the [Hudie] trait" — the inherited play candidate.
fn hudie_digimon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::bt23_037::TRAIT_EXACT_2.matches(&d)
}

/// Q5565: prevented deletion does not cancel later opponent-end deletions.
fn inherited_play_hudie(ctx: &ActivationCtx) -> RunResult {
    let play = play_one_card_from_zones_gated(ctx, &[Zone::Hand], hudie_digimon_le5, &PLAY_GATE)?;
    let Outcome::Sequence(play_ops) = play else {
        return Ok(Outcome::Nothing);
    };
    if play_ops.is_empty() {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::then_sequence(play_ops, move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing); // the play was blocked — no instance to lock or delete
        };
        Ok(Outcome::Sequence(vec![
            Op::Restrict {
                iid: played_iid.clone(),
                restriction: Restriction::Digivolve,
                duration: Duration::Permanent,
            },
            Op::ScheduleFutureLeave {
                repeat: true,
                iid: played_iid,
                when_turn_count: ctx.game.turn_count(),
                kind: FutureLeaveKind::Delete,
                at: FutureLeaveAt::OpponentTurnEnd,
            },
        ]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-037",
    name: "テントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't digivolve and is deleted at the end of your opponent's turn.",
            "【アタック時】[ターンに1回]自分の手札から、特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、相手のターン終了時、消滅する。",
            "【攻擊時】［每回合1次］從我方手牌中，1張擁有「蝴蝶」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在對方回合結束時消滅。",
            "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化，且当对方的回合结束时消灭。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_play_hudie(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_cs_digimon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.2 base (both for battle and breeding stacks).
    static G2: CardDef = CardDef {
        number: "T-G2",
        name: "Green2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain green Lv.3 (a digivolve-line-legal subject that is NOT Tentomon).
    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [CS] Lv.4 target whose printed line accepts a green Lv.3 for cost 3.
    static CS4: CardDef = CardDef {
        number: "T-CS4",
        name: "Cs4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A ≤5-cost [Hudie] Digimon (the inherited play candidate).
    static HUD: CardDef = CardDef {
        number: "T-HUD",
        name: "Hudmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    // A Lv.4 attacker top (carries the buried Tentomon's inherited box).
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Top4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A vanilla security filler.
    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    #[test]
    fn dual_lines_are_single_colour_or_split() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 0)
        );
    }

    // [Your Turn]: a battle-area Tentomon digivolving into a [CS] card pays 3 − 1 = 2.
    #[test]
    fn battle_digivolve_into_cs_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &G2, &CS4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G2", "BT23-037"]));
        g.players[0].hand = vec!["T-CS4".into()];
        g.players[0].deck = vec!["T-G2".into(); 2]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 8, "cost 3 − 1 = 2 paid (10 → 8)");
    }

    // "When THIS Digimon would digivolve": a battle-area Tentomon standing NEXT TO the digivolving
    // Digimon grants NO discount — the cross-instance WouldDigivolve pool polls this box for other
    // subjects and the self-iid gate must reject them. Reverting the gate fails this (pass-1 P1).
    #[test]
    fn bystander_tentomon_gives_no_discount_to_another_digimon() {
        let reg = Registry::new(vec![&CARD, &G2, &G3, &CS4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"])); // the digivolving Digimon (no Tentomon)
        g.players[0].battle.push(inst(2, &["BT23-037"])); // bystander Tentomon
        g.players[0].hand = vec!["T-CS4".into()];
        g.players[0].deck = vec!["T-G2".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            7,
            "full cost 3 paid (10 → 7) — no bystander discount"
        );
    }

    // Q5299: the SAME digivolve from the BREEDING area pays the full cost (no [Your Turn] trigger).
    // Reverting the WouldDigivolve authoring to a declarative `digivolve_cost_mods` fails this.
    #[test]
    fn breeding_digivolve_into_cs_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &G2, &CS4]);
        let mut g = base();
        g.players[0].breeding.push(inst(5, &["T-G2", "BT23-037"]));
        g.players[0].hand = vec!["T-CS4".into()];
        g.players[0].deck = vec!["T-G2".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 5
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 7, "full cost 3 paid (10 → 7) — Q5299");
    }

    // Inherited [When Attacking][OPT]: play a [Hudie] ≤5 for free; the played Digimon carries a
    // PERMANENT can't-digivolve restriction (Q5565) and a scheduled end-of-opponent-turn delete.
    #[test]
    fn inherited_attack_plays_hudie_with_lock_and_scheduled_delete() {
        let reg = Registry::new(vec![&CARD, &TOP4, &HUD, &VAN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-037", "T-TOP4"])); // Tentomon buried
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec![SecCard::down(("T-VAN".to_string()).into())];
        g.players[1].deck = vec!["T-VAN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-HUD"))
            .expect("the [Hudie] Digimon was played for free");
        assert!(
            played.buffs().iter().any(|b| matches!(
                (&b.kind, &b.duration),
                (
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::Permanent
                )
            )),
            "the played Digimon carries a PERMANENT can't-digivolve lock (Q5565)"
        );
        assert!(
            !c.pending_future_leaves.is_empty(),
            "its deletion is scheduled for the next end of the opponent's turn"
        );
    }

    // The inherited play is BLOCKED (§15-1-3 effect-play lock), so neither rider lands.
    // The forecast it replaces would have put a PERMANENT can't-digivolve lock and a scheduled
    // deletion on whichever card entered next — including the attacker's own side of the board.
    #[test]
    fn a_blocked_play_lands_neither_rider() {
        let reg = Registry::new(vec![&CARD, &TOP4, &HUD, &VAN]);
        let mut g = base();
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT23-037", "T-TOP4"]));
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec![SecCard::down(("T-VAN".to_string()).into())];
        g.players[1].deck = vec!["T-VAN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "the lock blocked the play — the [Hudie] Digimon stayed in hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Digivolve)))),
            "no can't-digivolve lock landed on anyone"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "no deletion is scheduled against a card this effect never played: {:?}",
            c.pending_future_leaves
        );
    }
}
