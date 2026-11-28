//! BT8-100 Disaster Blaster（アラミタマ） — Yellow Option, play cost 3.
//! Effect: [Main] 1 of your opponent's Digimon gets -3000 DP for the turn. If you have a Digimon in
//!         play with 2 or more colors, or with 2 or more colors in one of its digivolution cards, 1
//!         of your opponent's Digimon gets -6000 DP instead.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Two boxes share one `[Main]` body (effect[0] Hand, effect[1] Security):
//!
//! - The cap-raising board condition is identical to BT8-096 Top Gun (Q1779 mirrors Q1771): one of
//!   YOUR field Digimon with ≥2 EFFECTIVE colours, OR one carrying a SINGLE digivolution card with
//!   ≥2 PRINTED colours (NOT two mono cards). Each card owns its own copy of this small board read
//!   (one file = one card; no cross-card coupling — the two Options are independent).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_100::DEBUFF_PICK;

/// "you have a Digimon in play with 2 or more colors, or with 2 or more colors in one of its
/// digivolution cards" (Q1779 = Q1771): one of YOUR field Digimon with ≥2 EFFECTIVE colours, or one
/// carrying a SINGLE digivolution card with ≥2 PRINTED colours (NOT two mono under-cards).
fn has_two_color_digimon_or_under_card(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        let is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon {
            return false;
        }
        if ctx.game.effective_colors(ctx.registry, &inst.iid()).len() >= 2 {
            return true;
        }
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_colors().len() >= 2)
    })
}

fn main_disaster_blaster(ctx: &Ctx) -> RunResult {
    // -3000 normally; -6000 "instead" when the "2+ colours" board condition holds (Q1779 = Q1771).
    let mag = if has_two_color_digimon_or_under_card(ctx) {
        6000
    } else {
        3000
    };
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -mag,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-100",
    name: "アラミタマ",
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
                "[Main] 1 of your opponent's Digimon gets -3000 DP for the turn. If you have a Digimon in play with 2 or more colors, or with 2 or more colors in one of its digivolution cards, 1 of your opponent's Digimon gets -6000 DP instead.",
                "【メイン】このターンの間、相手のデジモン1体をDP-3000。2色以上の自分のデジモンか、進化元に2色以上のカードを持つ自分のデジモンがいるなら、 代わりにこのターンの間、相手のデジモン1体をDP-6000。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-3000。場上存在我方2色以上的數碼寶貝，或進化元中持有2色以上卡片的數碼寶貝時，則對方1隻數碼寶貝的DP值-6000。",
                "【主要】本回合中，对方1只数码宝贝的DP-3000。若我方场上存在颜色为2种或更多的数码宝贝，或进化源中持有颜色为2种或更多的卡牌的数码宝贝，则效果改为本回合中，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_disaster_blaster(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_disaster_blaster(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YB: CardDef = CardDef {
        number: "T-YB",
        name: "YellowBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with 5000 DP: -3000 leaves it at 2000 (alive); -6000 drops it to 0 (dies).
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Mono board → -3000: the 5000-DP opponent drops to 2000 and survives.
    #[test]
    fn main_minus_3000_without_two_color_board() {
        let reg = Registry::new(vec![&CARD, &YEL, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-YEL"]));
        g.players[0].hand = vec!["BT8-100".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let i = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive at 2000");
        assert_eq!(
            crate::effective_dp(c, &reg, i.iid),
            2000,
            "5000 − 3000 = 2000"
        );
    }

    // A 2-colour Digimon → -6000: the 5000-DP opponent drops to 0 and is deleted (§17 rule check).
    #[test]
    fn main_minus_6000_with_two_color_digimon_deletes() {
        let reg = Registry::new(vec![&CARD, &YB, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-YB"])); // yellow/blue raises the magnitude
        g.players[0].hand = vec!["BT8-100".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.is_empty(),
            "5000 − 6000 ≤ 0 → deleted"
        );
    }

    // [Security] activates the [Main].
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL, &OPP5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, &["T-YEL"]));
        g.players[0].security = vec!["BT8-100".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let i = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive at 2000");
        assert_eq!(
            crate::effective_dp(c, &reg, i.iid),
            2000,
            "[Security] applied -3000"
        );
    }
}
