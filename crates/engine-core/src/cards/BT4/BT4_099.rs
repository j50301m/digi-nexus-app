//! BT4-099 Heir of Dragons（竜の力を継ぐもの） — option / red / Lv.— / DP — / play 3 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、名称に「グレイモン」か「ドラモン」を含む自分のデジモンがいるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::card_query::catalog::bt4_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_099::DELETE_PICK;

fn greymon_or_dramon(def: &impl CardFacts) -> bool {
    greymon_named(def, &crate::card_query::catalog::bt4_099::NAME_CONTAINS_2)
        || def.matches_name(&query::NAME_CONTAINS_1)
}

fn main_draw_then_delete(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _| delete_after_draw(ctx),
    ))
}

fn delete_after_draw(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "if one of your Digimon has 「グレイモン」 or 「ドラモン」 in its name" — board gate.
    let has_dragon = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| greymon_or_dramon(&d))
        });
    if has_dragon
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )?
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-099",
    name: "竜の力を継ぐもの",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Main] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, if one of your Digimon has [Greymon] or [Dramon] in its name (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]), delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【メイン】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、名称に「グレイモン」か「ドラモン」を含む自分のデジモンがいるとき、DP4000以下の相手のデジモン1体を消滅させる。",
                "【主要】《2抽》（從我方的卡組中抽取2張卡片）。之後，場上存在我方名稱包含「暴龍獸」或「龍獸」的數碼寶貝時，消滅對方1隻DP值4000以下的數碼寶貝。",
                "【主要】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，当我方场上存在名称中包含“暴龙兽”或“龙兽”的数码宝贝时，消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_then_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_draw_then_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BURNING: CardDef = CardDef {
        number: "T-BURN",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallopp",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigopp",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: with a [Greymon] on the board, Draw 2 then delete a ≤4000 opponent Digimon.
    #[test]
    fn main_draws_and_deletes_with_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OPP_SMALL, &OPP_BIG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-GREY"])); // the gate-satisfying Digimon
        g.players[0].hand = vec!["BT4-099".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-OS"])); // 4000 → deletable
        g.players[1].battle.push(stack_of(11, &["T-OB"])); // 7000 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().players[0].hand.len(),
            2,
            "Draw completes before Delete selection"
        );
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "drew 2");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000 survives"
        );
    }

    // effect[1] [Security]: activates the same draw-2-then-delete body off a security check — with
    // a [Greymon] on the defender's board, the attacker (≤4000 DP) is a legal delete target.
    #[test]
    fn security_draws_and_deletes_the_attacker() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OPP_SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-GREY"])); // the gate-satisfying Digimon
        g.players[1].battle.push(stack_of(10, &["T-OS"])); // attacker, 4000 DP
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec!["BT4-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "drew 2 via [Security]");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker (≤4000 DP) was deleted via [Security]"
        );
    }

    // Only a ヴリトラモン, which holds neither name → the gate fails, so just the draw.
    #[test]
    fn main_only_draws_without_qualifying_dragon() {
        let reg = Registry::new(vec![&CARD, &BURNING, &OPP_SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BURN"])); // ヴリトラモン
        g.players[0].hand = vec!["BT4-099".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "no qualifying dragon → no delete decision"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "still drew 2");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion"
        );
    }
}
