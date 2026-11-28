//! BT2-106 Infinity Cannon（∞キャノン） — Black Option, play cost 6.
//! Effect: [Main] Trigger ＜De-Digivolve 4＞ on 1 of your opponent's Digimon. (Trash up to 4 cards
//!         from the top of one of your opponent's Digimon. If it has no digivolution cards, or
//!         becomes a level 3 Digimon, you can't trash any more cards.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! ＜De-Digivolve 4＞ (§16-12) = `Op::DeDigivolve { max: 4 }` on 1 chosen opponent Digimon (the
//! op stops at a Lv.3-or-lower top / no digivolution cards). `[Main]` and `[Security]` share the
//! one body.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_106::DEDIGIV_PICK;

/// Shared [Main]/[Security] body: ＜De-Digivolve 4＞ on 1 opponent Digimon.
fn infinity_cannon(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 4,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-106",
    name: "∞キャノン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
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
                "[Main] Trigger ＜De-Digivolve 4＞ on 1 of your opponent's Digimon. (Trash up to 4 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【メイン】相手のデジモン1体を≪退化4≫（相手のデジモンに重ねられたカードを、上から4枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
                "【主要】將對方1隻數碼寶貝《退化4》（從最上面開始廢除至多4張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【主要】将对方的1只数码宝贝《退化4》（丢弃重叠在对方数码宝贝最上方的最多4张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| infinity_cannon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| infinity_cannon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A black Digimon source on p0's field satisfies the §4-22 colour requirement for this black Option.
    static BLACK_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Black Source",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[1] [Security]: activates the same ＜De-Digivolve 4＞ body from the security stack.
    #[test]
    fn security_dedigivolves_down_to_lv3() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1]
            .battle
            .push(stack_of(1, &["T-LV3", "T-LV4", "T-LV5"])); // attacker
        g.players[0].security = vec!["BT2-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert_eq!(
            t.stack_top().map(String::as_str),
            Some("T-LV3"),
            "stripped to the Lv.3 base via [Security]"
        );
    }

    #[test]
    fn main_dedigivolves_down_to_lv3() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &LV5, &BLACK_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["BT2-106".into()];
        // §4-22: a black Digimon satisfies the colour requirement to use this black Option.
        g.players[0].battle.push(stack_of(5, &["T-BSRC"]));
        // Lv.5 over Lv.4 over Lv.3 — ＜De-Digivolve 4＞ stops at the Lv.3 (can't reduce below Lv.3).
        g.players[1]
            .battle
            .push(stack_of(10, &["T-LV3", "T-LV4", "T-LV5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        // §16-12: declare 1..2 — the Lv.3 floor already bounds the printed 4. Declaring
        // the maximum reproduces what the engine used to peel on its own.
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        let t = c.players[1].battle.iter().find(|i| i.iid == 10).expect("t");
        assert_eq!(t.stack_top().map(String::as_str), Some("T-LV3")); // stripped to the Lv.3 base
    }
}
