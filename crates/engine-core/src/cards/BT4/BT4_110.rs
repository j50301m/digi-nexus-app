//! BT4-110 Dark Roar（ダークロアー） — Black Option, play cost 3.
//! Effect: [Main] Delete 1 of your opponent's Digimon with a play cost of 3 or less. For each of
//!         your Digimon with [D-Brigade] in its type, add +1 to the maximum play cost of the Digimon
//!         you can choose with this effect.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` (`When::Main`/`When::Security`, one body): the choosable max play cost is DYNAMIC —
//!   `3 + (count of YOUR field Digimon with the [D-Brigade] trait)` (Q1277: 1 D-Brigade → ≤4, 2 → ≤5,
//!   …). Build the `Filter::opponent_digimon().max_play_cost(cap)` at run time, pick 1 (mandatory
//!   single), `Op::Delete`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_110::DELETE_PICK;

fn dark_roar(ctx: &Ctx) -> RunResult {
    // "+1 to the max play cost for each of your [D-Brigade] Digimon" (Q1277).
    let brigade = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt4_110::TRAIT_EXACT_1),
        )
        .len() as i32;
    let cap = 3 + brigade;
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(cap),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-110",
    name: "ダークロアー",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] Delete 1 of your opponent's Digimon with a play cost of 3 or less. For each of your Digimon with [D-Brigade] in its type, add +1 to the maximum play cost of the Digimon you can choose with this effect.",
                "【メイン】登場コスト3以下の相手のデジモン1体を消滅させる。特徴に「D-ブリガード」を持つ自分のデジモン1体ごとに、この効果で選べる登場コストを+1する。",
                "【主要】消滅對方1隻登場消耗值3以下的數碼寶貝。我方每有1隻擁有「D-旅團」特徵的數碼寶貝，以此效果可選擇的登場消耗值+1。",
                "【主要】消灭对方1只登场费用不高于3的数码宝贝。我方场上每存在1只拥有“D-旅团”特征的数码宝贝，可选择为此效果对象的对方数码宝贝的登场费用+1。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dark_roar(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dark_roar(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static C3: CardDef = CardDef {
        number: "T-C3",
        name: "Costthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static C4: CardDef = CardDef {
        number: "T-C4",
        name: "Costfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // A plain black (non-[D-Brigade]) Digimon — the §4-22 colour source that keeps the cap at 3.
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // No [D-Brigade]: cap = 3. A cost-4 opponent is NOT a valid target; a cost-3 one is.
    #[test]
    fn base_cap_is_three() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3, &C4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-110".into()];
        g.players[0].battle.push(inst(1, "T-BLK")); // black source, no D-Brigade → cap 3
        g.players[1].battle.push(inst(10, "T-C3")); // cost 3 — valid
        g.players[1].battle.push(inst(11, "T-C4")); // cost 4 — invalid at cap 3
        let mut e = Engine::new(g, &reg);
        // Mandatory single pick prompts; only iid 10 (cost 3) is a candidate at cap 3.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "cost-4 (iid 11) not choosable at cap 3")
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-4 untouched at cap 3"
        );
    }

    // effect[1] [Security]: activates the same dynamic-cap delete body off a security check — the
    // attacker (cost 3, within the base cap) is a legal target.
    #[test]
    fn security_deletes_the_attacker_within_base_cap() {
        let reg = Registry::new(vec![&CARD, &C3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-C3"));
        g.players[0].security = vec!["BT4-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted via [Security]"
        );
    }

    // One [D-Brigade]: cap = 4 (Q1277). A cost-4 opponent becomes a valid target.
    #[test]
    fn one_brigade_raises_cap_to_four() {
        let reg = Registry::new(vec![&CARD, &BRIG, &C4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-110".into()];
        g.players[0].battle.push(inst(1, "T-BRIG")); // black D-Brigade source → cap 4
        g.players[1].battle.push(inst(10, "T-C4")); // cost 4 — valid now
        let mut e = Engine::new(g, &reg);
        // One [D-Brigade] raises the cap to 4, so the cost-4 iid 10 is now choosable (Q1277).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "cost-4 choosable at cap 4")
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "cost-4 deleted at cap 4"
        );
    }
}
