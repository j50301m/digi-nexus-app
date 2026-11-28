//! EX6-033 Turuiemon（トゥルイエモン） — Digimon / Green·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Beastkin].
//! Digivolve: Green/Yellow Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Lopmon]/[Terriermon] in name: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - digivolve: the printed Green/Yellow Lv.3 line = §4-24 colour OR → two single-colour lines; the
//!   special line "[Digivolve] [Lopmon]/[Terriermon] in name: Cost 2" uses the wording "in name"
//!   (§2-3-1-3 contains, NOT a bare-bracket exact) → two `name`-contains lines (`name: Some(...)`),
//!   each cost 2. A source with [Lopmon] OR [Terriermon] anywhere in its name qualifies.
//!
//! - inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_033::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex6_033::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex6_033::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side).
fn suspend_one(ctx: &ActivationCtx) -> RunResult {
    // "Suspend 1 Digimon" — any Digimon on either side is a legal target (siblings ST18-01/BT3-057
    // don't pre-filter on suspend state; an already-suspended one is a legal no-op target).
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
        {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid: iid.clone() }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX6-033",
    name: "トゥルイエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Green/Yellow Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] "[Lopmon]/[Terriermon] in name: Cost 2" — "in name" =
        // §2-3-1-3 contains → two name-contains lines.
        DigivolveReq {
            cost: 2,
            name: Some("ロップモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name: Some("テリアモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストできる。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.3 with [Lopmon] in its name → satisfies the special contains line at cost 2.
    static LOPMON3: CardDef = CardDef {
        number: "T-LOP3",
        name: "ロップモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Turuiemon's INHERITED [When Attacking] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [Lopmon]/[Terriermon] "in name" special lines are present at cost 2 (contains, not exact).
    #[test]
    fn special_lopmon_terriermon_contains_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ロップモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("テリアモン") && r.cost == 2)
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [When Digivolving] via the [Lopmon]-in-name contains line at cost 2, then suspend on digivolve.
    #[test]
    fn digivolve_from_lopmon_contains_and_suspend() {
        let reg = Registry::new(vec![&CARD, &LOPMON3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-LOP3"])); // "Lopmon (X Antibody)" contains "Lopmon"
        g.players[0].hand = vec!["EX6-033".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // LOPMON3 is a Green Lv.3 with "Lopmon" in its name, so BOTH the Green Lv.3 line (cost 3)
        // and the [Lopmon]-in-name contains line (cost 2) match → the engine asks a `ChooseMode`
        // over the DISTINCT sorted costs `[2, 3]`; answer index 0 (the cheapest = the contains line
        // at cost 2). A wrong `Answer` variant for `ChooseMode` re-issues it forever, so answer per
        // decision kind (and cap the loop so a future regression fails fast instead of hanging).
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(
                guard < 30,
                "resume loop did not converge (a decision was never satisfied)"
            );
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // cheapest = cost 2
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2,
            "contains line = cost 2"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the [When Digivolving] suspend hit the opponent's Digimon"
        );
    }

    // effect[0] `[On Play]`: the same suspend body off a hard play from hand — the test above only
    // enters through the DIGIVOLVE box (effect[1]).
    #[test]
    fn on_play_suspends_one_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-033".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![10])))), // the opponent's Digimon
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "the [On Play] suspend hit the opponent's Digimon"
        );
        assert_eq!(c.memory, 0, "the printed play cost 5 was paid");
    }

    // Inherited [When Attacking]: 1 opponent Digimon gets -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_2000() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["EX6-033", "T-TOP"])]; // Turuiemon under a Lv.4 top
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-2000))),
            "-2000 DP applied to the opponent's Digimon"
        );
    }
}
