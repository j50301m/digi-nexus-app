//! BT22-056 Guardromon（ガードロモン） — Digimon / Black·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Free /
//!   [Machine][CS].
//! Digivolve: Black·Yellow Lv.3: Cost 3 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, if
//!     this Digimon's stack has 2 or more same-level cards, ＜De-Digivolve 1＞ 1 of your opponent's
//!     Digimon.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q4908, Q4909.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_056::DEDIG_PICK;
use crate::decision::prompt::catalog::bt22_056::DP_PICK;

/// Q4908: whether `iid`'s stack has 2+ cards of the SAME level (among ALL stacked cards).
fn stack_has_two_same_level<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    stack_has_same_level_pair(game, registry, iid)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "1 of your opponent's Digimon gets -3000 DP for the turn."
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        dedigivolve_opponent(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            dedigivolve_opponent(ctx)
        }))
    }
}

fn dedigivolve_opponent(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, if this Digimon's stack has 2+ same-level cards, ＜De-Digivolve 1＞ 1 opponent Digimon."
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(ops));
    };
    if stack_has_two_same_level(ctx.game, ctx.registry, me)
        && let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)?
    {
        ops.push(Op::DeDigivolve { iid: t, max: 1 });
    }
    Ok(Outcome::Sequence(ops))
}
pub static CARD: CardDef = CardDef {
    number: "BT22-056",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::CS],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, if this Digimon's stack has 2 or more same-level cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、相手のデジモン1体を≪退化1≫。",
            "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，將對方1隻數碼寶貝《退化1》。",
            "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Another Lv.3 to bury under the source so the digivolved stack has 2 same-level (Lv.3) cards.
    static SRC3B: CardDef = CardDef {
        number: "T-S3B",
        name: "Source3bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE_LO: CardDef = CardDef {
        number: "T-FLO",
        name: "FoeLomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with 2 same-level cards (Lv.3 over Lv.3): -3000 DP to one foe AND
    // ＜De-Digivolve 1＞ another.
    #[test]
    fn digivolve_debuffs_and_dedigivolves_with_same_level_stack() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SRC3B, &FOE, &FOE_LO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // Source = Lv.3 over a Lv.3 → after digivolving Guardromon on top, 2 same-level (Lv.3) cards.
        g.players[0].battle.push(inst(1, &["T-S3B", "T-S3"]));
        g.players[0].hand = vec!["BT22-056".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 7000 → -3000 target
        g.players[1].battle.push(inst(11, &["T-FLO", "T-FOE"])); // Lv.5 over Lv.4 → ＜De-Digivolve＞ target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            // Route by the prompt: the ＜De-Digivolve 1＞ pick → iid 11 (the Lv.5-over-Lv.4 stack
            // with a digivolution card to trash); the -3000 DP pick → iid 10 (the 7000 foe). Both
            // picks offer options [10, 11], so an `options`-based match can't tell them apart.
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEDIG_PICK) =>
                {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 10), 4000);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![11])) // ＜De-Digivolve 1＞
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // -3000 DP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 3000,
            "the foe got -3000 DP"
        );
        let dedig = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("foe on field");
        assert_eq!(
            dedig.stack(),
            vec!["T-FLO"],
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
    }

    // [On Play] (effect index 0): playing Guardromon (a bare stack — no same-level pair) only
    // debuffs 1 opponent Digimon; the ＜De-Digivolve 1＞ clause is skipped.
    #[test]
    fn on_play_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-056".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 7000 - 3000);
    }

    // Inherited [Opponent's Turn] +2000 DP: live only on the opponent's turn.
    #[test]
    fn inherited_plus_2000_on_opponent_turn() {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.next_iid = 40;
        // A top over Guardromon (the inherited box is live).
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILL, &TOP]);
        g.players[0].battle.push(inst(1, &["BT22-056", "T-TOP"]));
        g.turn = 1; // opponent's turn → +2000 live
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000 + 2000,
            "+2000 on the opponent's turn"
        );
        g.turn = 0; // your turn → no bonus
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no bonus on your turn"
        );
    }
    #[test]
    fn zero_dp_waits_until_after_the_dedigivolution_step() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SRC3B, &FOE, &FOE_LO]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S3B", "T-S3"]));
        g.players[0].hand = vec!["BT22-056".into()];
        g.players[0].deck = vec!["T-S3".into()];
        g.players[1].battle.push(inst(10, &["T-S3"]));
        g.players[1].battle.push(inst(11, &["T-FLO", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DEDIG_PICK.text())
        );
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 0);
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.committed().players[1].battle[0].stack(), vec!["T-FLO"]);
    }
}
