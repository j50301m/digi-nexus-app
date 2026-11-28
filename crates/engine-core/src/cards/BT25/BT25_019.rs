//! BT25-019 UltimateBrachiomon（アルティメットブラキモン） — Digimon / Red·Black / Lv.6 / DP 13000 / play 13 / Mega / Data /
//!   [Cyborg]/[X-Antibody]/[Titan]/[TS] (dump prints "X Antibody"; canonical trait is HYPHENATED).
//! Digivolve: Red Lv.5: Cost 5 / Black Lv.5: Cost 5.
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Dinosaur]/[TS] trait: Cost 4.
//! [Effect]
//!   ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's highest DP Digimon.
//!   [End of Your Turn] [Once Per Turn] If your opponent has 5 or more memory, their Digimon
//!     effects don't affect this Digimon until their turn ends. Then, if they have 5 or less,
//!     their Option effects don't affect this Digimon until their turn ends.
//!   (Rule) Trait: Has [Dinosaur] Type.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q6270, Q6271, Q6272–Q6277, §2-5, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_019::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: delete 1 of the opponent's highest-DP Digimon (mandatory;
/// ties are all "the highest").
fn delete_highest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opps.iter().map(|iid| ctx.dp(iid)));
    if !max.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opps.into_iter().filter(|iid| ctx.dp(iid) == max).collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[End of Your Turn][OPT]`: opponent-side memory ≥5 → Digimon-effect immunity; ≤5 →
/// Option-effect immunity; exactly 5 → both. "until their turn ends" = UntilNextTurn.
fn end_of_turn_immunities(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "End of YOUR Turn"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    let option_me = me.clone();
    let option_immunity = move |ctx: &Ctx| -> RunResult {
        // "Then, if they have 5 or less" — read on the board the first grant left (§15-8-3-7).
        Ok(Outcome::Sequence(if ctx.memory_for(opp) <= 5 {
            vec![Op::GrantImmunity {
                targets: vec![option_me],
                immunity: Immunity::OpponentOptionEffects,
                duration: Duration::UntilNextTurn,
            }]
        } else {
            Vec::new()
        }))
    };
    if ctx.memory_for(opp) < 5 {
        return option_immunity(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentDigimonEffects,
            duration: Duration::UntilNextTurn,
        }],
        move |ctx, _applied| option_immunity(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-019",
    name: "アルティメットブラキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dinosaur]/[TS] trait: trait "/" OR = two lines.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["恐竜型"],
    properties: &[Property::Reboot, Property::Blocker],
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's highest DP Digimon.",
                "【登場時】【進化時】最もDPの高い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值最高的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If your opponent has 5 or more memory, their Digimon effects don't affect this Digimon until their turn ends. Then, if they have 5 or less, their Option effects don't affect this Digimon until their turn ends.",
                "【自分のターン終了時】[ターン1回]メモリーが相手側の5以上なら、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。その後、メモリーが相手側の5以下なら、相手のターン終了まで、このデジモンは相手のオプションの効果を受けない。",
                "【我方回合結束時】［每回合1次］若記憶體在對方的5以上，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。之後，若記憶體在對方的5以下，在對方回合結束前，此數碼寶貝不受對方行動卡的效果影響。",
                "【我方的回合结束时】[每回合1次]若内存值为对方的5或更多，则直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。此后，若内存值不多于对方的5，则直到对方的回合结束为止，此数码宝贝不受到对方选项的效果影响。",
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
                run: |ctx| delete_highest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_highest(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_immunities(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP9K: CardDef = CardDef {
        number: "T-O9",
        name: "Opp9kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP5K: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
    // An expensive filler whose play crosses the memory deep into the opponent's side.
    static COSTLY: CardDef = CardDef {
        number: "T-COST",
        name: "Costlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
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
        g.memory = 13;
        g.next_iid = 40;
        g
    }

    // [On Play]: only the HIGHEST-DP opponent Digimon is a candidate.
    #[test]
    fn on_play_deletes_only_the_highest() {
        let reg = Registry::new(vec![&CARD, &OPP9K, &OPP5K]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-019".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        g.players[1].battle.push(inst(11, &["T-O9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![11],
                        "only the highest-DP Digimon is a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the highest died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower one stayed"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into UltimateBrachiomon deletes the
    // highest-DP opponent Digimon.
    #[test]
    fn when_digivolving_deletes_only_the_highest() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP9K, &OPP5K]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT25-019".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        g.players[1].battle.push(inst(11, &["T-O9"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the highest died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower one stayed"
        );
    }

    // [End of Your Turn] via Pass: the pass parks memory at the opponent's 3 (≤5) → the OPTION
    // immunity only.
    #[test]
    fn eot_low_opponent_memory_grants_option_immunity_only() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["BT25-019"]));
        g.players[1].deck = vec!["T-FILL".into(); 2]; // p1's turn draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "≤5 opponent memory → Option-effect immunity"
        );
        assert!(
            !mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "3 < 5 → no Digimon-effect immunity"
        );
    }

    // Overspending the last action (memory 5 → −7): end of turn sees the opponent at 7 (≥5) →
    // the DIGIMON immunity only.
    #[test]
    fn eot_high_opponent_memory_grants_digimon_immunity_only() {
        let reg = Registry::new(vec![&CARD, &COSTLY, &FILL]);
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT25-019"]));
        g.players[0].hand = vec!["T-COST".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // 5 − 12 = opponent's 7
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "≥5 opponent memory → Digimon-effect immunity"
        );
        assert!(
            !mods.contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "7 > 5 → no Option-effect immunity"
        );
    }

    // Exactly 5 on the opponent's side (memory 5 → play cost 10 = opponent's 5): BOTH grants.
    #[test]
    fn eot_exactly_five_grants_both() {
        static COST10: CardDef = CardDef {
            number: "T-C10",
            name: "Cost10mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST10, &FILL]);
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT25-019"]));
        g.players[0].hand = vec!["T-C10".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // 5 − 10 = opponent's 5
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
                && mods.contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "exactly 5 → BOTH immunities"
        );
    }
}
