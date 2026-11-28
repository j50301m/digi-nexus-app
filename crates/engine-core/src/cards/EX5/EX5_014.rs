//! EX5-014 Apollomon（アポロモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]·[Olympos XII]·[Light Fang].
//! Digivolve: Red·Blue Lv.5: Cost 4 (§4-24 dump row `["red","blue"]` = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Light Fang]/[Night Claw] trait: Cost 4.
//! [Effect]
//!   [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)
//!   [Your Turn] For every 3 cards in this Digimon's digivolution cards, this Digimon gains
//!     ＜Security A. +1＞.
//!   [Your Turn] [Once Per Turn] When a card is removed from your opponent's security stack, delete 1
//!     of your opponent's Digimon with DP less than or equal to this Digimon's DP.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q3551.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_014::DELETE_PROMPT;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}
/// box3 `[Your Turn][OPT]`: opponent's security removed → delete 1 opponent Digimon with DP ≤ self.
fn opp_security_removed_delete(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_dp = ctx.dp(&me);
    // Q3551: the effect activates on the FIRST removal even with no target → burn the OPT with an
    // EMPTY Ops when nothing qualifies.
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(my_dp),
        false,
        &DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Sequence(Vec::new())),
    }
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "EX5-014",
    name: "アポロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed "Red·Blue Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Light Fang]/[Night Claw] trait: Cost 4 (OR → 2 lines).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::LIGHT_FANG,
    ],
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
                "[When Digivolving] ＜Blitz＞",
                "【進化時】≪進撃≫",
                "【進化時】《進擊》",
                "【进化时】《进击》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is removed from your opponent's security stack, delete 1 of your opponent’s Digimon with DP less than or equal to this Digimon’s DP.",
                "【自分のターン】［ターンに1回］相手のセキュリティが減ったとき、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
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
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_security_removed_delete(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.digivolution_count(pctx.self_iid.as_ref()?)
                    .triples()
                    .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000), // ≤ 12000 → deletable by box3
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HUGE: CardDef = CardDef {
        number: "T-HUGE",
        name: "Hugemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000), // > 12000 → NOT deletable by box3
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // A p0 helper that trashes the opponent's (p1's) security top → fires Event::SecurityRemoved.
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 4)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"オリンポス十二神")
        );
    }

    // [When Digivolving]: self gains ＜Blitz＞ for the turn.
    #[test]
    fn when_digivolving_grants_blitz() {
        let reg = Registry::new(vec![&CARD, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.players[0].battle.push(inst(1, &["T-R5"]));
        g.players[0].hand = vec!["EX5-014".into()];
        g.players[0].deck = vec!["T-R5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "gained ＜Blitz＞"
        );
    }

    // box2 [Your Turn]: 3 digivolution cards → ＜Security A. +1＞; only on your turn.
    #[test]
    fn per_three_dvc_grants_one_security_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        // 3 under-cards + Apollomon top → digivolution-card count = 3 → +1 Security Attack.
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "T-UND", "EX5-014"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "3 digivolution cards → ＜Security A. +1＞ on your turn"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no grant on the opponent's turn ([Your Turn])"
        );
    }

    // box2: fewer than 3 digivolution cards → no ＜Security A.＞.
    #[test]
    fn fewer_than_three_dvc_no_security_attack() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "EX5-014"])); // count = 2
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "2 digivolution cards → no ＜Security A.＞"
        );
    }

    // box3 [Your Turn][OPT]: opponent's security removed → delete an opponent Digimon with DP ≤ 12000
    // (the 15000 one survives).
    #[test]
    fn opp_security_removed_deletes_le_self_dp() {
        let reg = Registry::new(vec![&CARD, &SEC_TRASHER, &FOE, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-014"])); // Apollomon (DP 12000)
        g.players[0].battle.push(inst(2, &["T-STR"]));
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 9000 ≤ 12000 → deletable
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 > 12000 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤12000 opponent is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤12000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >12000 opponent survives"
        );
    }

    // box3 Q3551: with NO legal target, the first removal STILL consumes the [Once Per Turn] — a
    // second removal in the same turn does nothing even if a target then exists. Revert-proof:
    // returning `Outcome::Nothing` instead of empty Ops would let the second removal delete iid 11.
    #[test]
    fn opt_burns_on_first_removal_without_target() {
        let reg = Registry::new(vec![&CARD, &SEC_TRASHER, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-014"]));
        g.players[0].battle.push(inst(2, &["T-STR"]));
        // Two security cards → two separate removals when the trasher runs twice.
        g.players[1].security = vec![
            SecCard::down("T-HUGE".into()),
            SecCard::down("T-HUGE".into()),
        ];
        // Only target is >12000 → no legal delete; the FIRST removal still burns the OPT.
        g.players[1].battle.push(inst(11, &["T-HUGE"]));
        let mut e = Engine::new(g, &reg);
        // First removal (no target → OPT consumed).
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // Second removal (same turn) — the box is at cap, so even a now-eligible target is untouched.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the OPT was consumed on the first (targetless) removal → no second-removal delete"
        );
    }
}
