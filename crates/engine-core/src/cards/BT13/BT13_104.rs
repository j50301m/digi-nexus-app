//! BT13-104 Final Shining Burst（ファイナルシャイニングバースト） — Option / Red,Yellow / play 8
//! [Effect]
//!   [Main] 1 of your opponent's Digimon gets -12000 DP until the end of your opponent's turn. Then,
//!     you may play 1 [Marcus Damon] from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A: (no official Q&A). `[Main]` and `[Security]` share ONE body. The −12000 is a temporary DP
//!   modifier (`Op::ModifyDp`, until the opponent's turn end); a §17 rule check then deletes the
//!   Digimon if this brought it to 0. The "you may play 1 [Marcus Damon]" is a single optional gated
//!   free play from hand.

use crate::card_query::catalog::bt13_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_104::MINUS_PICK;

/// "1 [Marcus Damon]" — a card whose name contains [Marcus Damon] (the free-play candidate).
fn marcus_damon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn main_minus12000_play_marcus(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon gets -12000 DP until the end of your opponent's turn."
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -12000,
            duration: Duration::UntilNextTurn,
        });
    }
    if ops.is_empty() {
        play_marcus(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| play_marcus(ctx)))
    }
}

fn play_marcus(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand], marcus_damon)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-104",
    name: "ファイナルシャイニングバースト",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Yellow],
    play_cost: CardNumber::new(8),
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
                "[Main] 1 of your opponent's Digimon gets -12000 DP until the end of your opponent's turn. Then, you may play 1 [Marcus Damon] from your hand without paying the cost.",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体をDP-12000。その後、自分の手札から、「大門大」1枚をコストを支払わずに登場できる。",
                "【主要】在下一個對方回合結束前，對方1隻數碼寶貝的DP值-12000。之後，從我方手牌中，1張「大門大」不需耗費消耗值即可登場。",
                "【主要】直到下个对方的回合结束为止，对方1只数码宝贝的DP-12000。此后，可以从我方的手牌中，不支付费用登场1张“大门大”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_minus12000_play_marcus(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_minus12000_play_marcus(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red AND Yellow so it satisfies BT13-104's §4-22 two-colour use requirement on its own.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARCUS",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: -12000 deletes a 13000 → 1000 survivor? no — pick a smaller one to delete; play Marcus.
    #[test]
    fn main_minus12000_then_plays_marcus() {
        let reg = Registry::new(vec![&CARD, &SRC, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 colour
        g.players[0].hand = vec!["BT13-104".into(), "T-MARCUS".into()];
        g.players[1].battle.push(inst(10, &["T-SRC"])); // a 3000-DP target → deleted by -12000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert!(crate::effective_dp(e.game(), &reg, 10) <= 0);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the -12000 deleted the target"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARCUS")),
            "Marcus Damon played for free"
        );
    }

    // [Main]: -12000 against a 13000-DP Digimon leaves it at 1000 (not deleted).
    #[test]
    fn main_minus12000_does_not_delete_13000() {
        let reg = Registry::new(vec![&CARD, &SRC, &BIG, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-104".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 13000-DP survived"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "13000 − 12000 = 1000"
        );
    }

    // [Security]: activate the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-SRC"])); // p1 attacker
        g.players[0].battle.push(inst(2, &["T-SRC"])); // a p0 Digimon (so the security has a target on p1)
        g.players[0].security = vec!["BT13-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // the security resolves for p0; its opponent is p1 → target the attacker (iid 1).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // iid 1 got -12000 (a 3000-DP attacker → deleted).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "security -12000 deleted the attacker"
        );
    }
}
