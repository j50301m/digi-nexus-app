//! BT5-095 Transcendent Sword（グレイソード） — option / red / Lv.— / DP — / play 7 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP11000以下の相手のデジモン1体を消滅させる。名称に「グレイモン」か「オメガモン」を含む自分のデジモンがいるとき、代わりにDP15000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::card_query::catalog::bt5_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_095::DELETE_PICK;

fn omnimon_or_greymon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        || greymon_named(d, &crate::card_query::catalog::bt5_095::NAME_CONTAINS_1)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let boosted = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| omnimon_or_greymon(&d))
        });
    let threshold: i32 = if boosted { 15000 } else { 11000 };
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(threshold).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT5-095",
    name: "グレイソード",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(7),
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
                "[Main] Delete 1 of your opponent's Digimon with 11000 DP or less. If you have a Digimon in play with [Omnimon] or [Greymon] (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) in its name, delete 1 of your opponent's Digimon with 15000 DP or less instead.",
                "【メイン】DP11000以下の相手のデジモン1体を消滅させる。名称に「グレイモン」か「オメガモン」を含む自分のデジモンがいるとき、代わりにDP15000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值11000以下的數碼寶貝。場上存在我方名稱含有「暴龍獸」或「奧米加獸」的數碼寶貝時，則消滅對方1隻DP值15000以下的數碼寶貝。",
                "【主要】消灭对方1只DP不高于11000的数码宝贝。当我方场上存在名称中包含“暴龙兽”或“奥米加兽”的数码宝贝时，则效果改为消灭对方1只DP不高于15000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx), // "[Security] Activate this card's [Main] effect."
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A plain RED Digimon on your field to satisfy the Option's §4-22 colour requirement (its name
    // has no [Omnimon]/[Greymon], so it does NOT raise the threshold).
    static RED_SRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Without an Omnimon/Greymon, only ≤11000 is targetable.
    #[test]
    fn base_threshold_11000() {
        let reg = Registry::new(vec![&CARD, &BIG, &MID, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.players[0].battle.push(on_field(1, "T-RSRC")); // §4-22 red source (not Omnimon/Greymon)
        g.players[0].hand = vec!["BT5-095".into()];
        g.players[1].battle.push(on_field(10, "T-MID")); // 11000 (eligible)
        g.players[1].battle.push(on_field(11, "T-BIG")); // 15000 (NOT eligible at base)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("d").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&10) && !options.contains(&11),
                    "≤11000 only at base"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    }

    // box #1 [Security]: activates the [Main] body from a security check — deletes an ≤11000 opponent
    // (base threshold, no Omnimon/Greymon on the defender's side).
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &MID]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-MID")); // the attacker (also the ≤11000 target)
        g.players[0].security = vec!["BT5-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the ≤11000 attacker was deleted by the security-triggered [Main] body"
        );
    }

    // With an Omnimon, the threshold raises to 15000.
    #[test]
    fn boosted_threshold_15000() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &BIG, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.players[0].battle.push(on_field(1, "T-OMNI")); // an Omnimon in play (raises threshold)
        g.players[0].battle.push(on_field(2, "T-RSRC")); // §4-22 red source (the Option is Red)
        g.players[0].hand = vec!["BT5-095".into()];
        g.players[1].battle.push(on_field(11, "T-BIG")); // 15000 (now eligible)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "15000 deleted (boosted)"
        );
    }
}
