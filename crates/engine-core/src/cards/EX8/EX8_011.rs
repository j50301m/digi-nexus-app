//! EX8-011 Tyrannomon（ティラノモン） — Digimon / Red·Green / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Dinosaur]/[LIBERATOR].
//! Digivolve: Red/Green Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Reptile] trait: Cost 2.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [Start of Your Main Phase] [When Digivolving] This Digimon gets +3000 DP until the end of your
//!     opponent's turn.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// `[Start of Your Main Phase]`/`[When Digivolving]`: self +3000 DP until the end of the opponent's
/// turn.
fn self_plus_3000(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-011",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Reptile] trait: Cost 2 (trait-scoped, no colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["爬虫類型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] This Digimon gets +3000 DP until the end of your opponent's turn.",
                "【自分のメインフェイズ開始時】【進化時】相手のターン終了まで、このデジモンをDP+3000。",
                "【我方主要階段開始時】【進化時】在對方回合結束前，此數碼寶貝的DP值+3000。",
                "【我方的主要阶段开始时】【进化时】直到对方的回合结束为止，此数码宝贝的DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_plus_3000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_plus_3000(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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

    static REPTILE3: CardDef = CardDef {
        number: "T-REP3",
        name: "Reptilemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.3 → only the special (trait) line can match
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 top so Tyrannomon's INHERITED [Your Turn] +2000 DP is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // The special line accepts a Lv.3 [Reptile] source of ANY colour at cost 2.
    #[test]
    fn special_reptile_line_no_colour_gate() {
        let line = &CARD.digivolve[2];
        assert!(
            crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&REPTILE3)),
            "an off-colour Lv.3 [Reptile] source satisfies the trait special line"
        );
        assert!(
            !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&SMALL)),
            "a Lv.3 non-[Reptile] source does NOT satisfy the special line"
        );
    }

    // [When Digivolving]: self gains +3000 DP (5000 → 8000).
    #[test]
    fn when_digivolving_plus_3000() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SM"])); // Red Lv.3 base
        g.players[0].hand = vec!["EX8-011".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "[When Digivolving] +3000 (5000 base → 8000)"
        );
    }

    // Box coverage: effect[1] `[Start of Your Main Phase]` — the same +3000 body on the
    // other trigger, opened by advancing Breeding → Main on your own turn.
    #[test]
    fn start_of_main_plus_3000() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = base_game();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires the box
        g.players[0].battle.push(inst(1, &["EX8-011"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "[Start of Your Main Phase] +3000 (5000 base → 8000)"
        );
    }

    // [Security] O3: the Security Digimon FIGHTS first (deleting the ≤5000 attacker), THEN Tyrannomon
    // is played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-SM"])); // attacker, 3000 (≤5000)
        g.players[1].security = vec!["EX8-011".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Attacker (3000) lost the §13-1-8-3 battle to Tyrannomon (5000) — battle before play.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        // Tyrannomon was then played to p1's field (not trashed).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-011"))
        );
        assert_eq!(c.players[1].security.len(), 0);
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-011", "T-TOP"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
