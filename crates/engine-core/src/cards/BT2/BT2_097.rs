//! BT2-097 Lightning Paw（ネコパンチ） — Yellow Option, play cost 3.
//! Effect: [Main] 3 of your opponent's level 3 Digimon get -4000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main]: "3 of your opponent's level 3 Digimon" carries no "up to" — §15-10 chooses 3, or as many
//! as exist (§1-3-2), so the window is forced at min == max. Each → `Op::ModifyDp{-4000, ThisTurn}`.
//! [Security] reuses the same `run` (the controller is the defender, so "your opponent" = the
//! attacking player). Filter = opponent Digimon with level exactly 3 (`max_level(3).min_level(3)`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_097::DEBUFF_PICK;

fn debuff_lv3(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(3).min_level(3));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // No "up to" in the printed text: §15-10 chooses 3, §1-3-2 as many as possible ⇒ min == max.
    let n = cands.len().min(3) as u8;
    let targets = ctx.pick_from_iids_prompt(cands, n, n, &DEBUFF_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::ModifyDp {
            targets,
            delta: -4000,
            duration: Duration::ThisTurn,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-097",
    name: "ネコパンチ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 3 of your opponent’s level 3 Digimon get -4000 DP for the turn.",
                "【メイン】このターンの間、Lv.3の相手のデジモン3体のDPを-4000する。",
                "【主要】此回合內，對方3隻Lv.3數碼寶貝的DP值-4000。",
                "【主要】本回合中，对方3只Lv.3数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| debuff_lv3(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Levelthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Levelfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: debuff two of the opponent's Lv.3 Digimon (the Lv.4 isn't a candidate).
    #[test]
    fn main_debuffs_chosen_lv3_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &L3, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT2-097".into()];
        g.players[0].battle.push(on_field(1, "T-SRC")); // §4-22 yellow source
        g.players[1].battle.push(on_field(10, "T-L3")); // Lv.3 candidate
        g.players[1].battle.push(on_field(11, "T-L3")); // Lv.3 candidate
        g.players[1].battle.push(on_field(12, "T-L4")); // NOT a candidate
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        // 5000 − 4000 = 1000 on both Lv.3s; the Lv.4 unchanged.
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000);
        assert_eq!(crate::effective_dp(c, &reg, 11), 1000);
        assert_eq!(crate::effective_dp(c, &reg, 12), 5000);
    }

    // [Security] activates the same [Main]: p0 attacks, the revealed Lightning Paw debuffs the
    // attacking player's Lv.3 Digimon.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SRC, &L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SRC")); // attacker
        g.players[0].battle.push(on_field(2, "T-L3")); // attacker's own Lv.3 → the security target
        g.players[1].security = vec!["BT2-097".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The [Security] [Main] runs with the defender (p1) as controller ⇒ "your opponent" = p0.
        let mut r = r;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            1000,
            "5000 − 4000"
        );
    }

    // "3 of your opponent's level 3 Digimon get -4000 DP" carries no "up to" (§15-10): the window
    // is forced at min == max, so a short answer must re-ask instead of resolving.
    #[test]
    fn the_debuff_window_is_forced_not_up_to() {
        let reg = Registry::new(vec![&CARD, &SRC, &L3, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT2-097".into()];
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[1].battle.push(on_field(10, "T-L3"));
        g.players[1].battle.push(on_field(11, "T-L3"));
        g.players[1].battle.push(on_field(12, "T-L3"));
        g.players[1].battle.push(on_field(13, "T-L4")); // not a candidate
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseDigimon {
            options, min, max, ..
        } = e.decision().expect("d").kind.selection_kind().clone()
        else {
            panic!("the [Main] asks for Digimon");
        };
        assert_eq!((min, max), (3, 3), "3 targets, not 'up to 3'");
        assert_eq!(
            options.len(),
            3,
            "only the three Lv.3 opponents are offered"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision,
            "answering with fewer than 3 must re-ask, not resolve"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11, 12])),
            StepResult::Idle
        );
        let c = e.committed();
        for iid in [10, 11, 12] {
            assert_eq!(crate::effective_dp(c, &reg, iid), 1000, "5000 − 4000");
        }
        assert_eq!(crate::effective_dp(c, &reg, 13), 5000);
    }
}
