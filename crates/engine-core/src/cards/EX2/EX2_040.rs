//! EX2-040 Devidramon（デビドラモン） — Digimon / Purple / Lv.4 / DP 4000 / play 5 / Champion / Virus /
//!   [Evil Dragon].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was
//!     battling.)
//! [Inherited]
//!   [When Attacking] You may trash the top 2 cards of your deck.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - printed ＜Retaliation＞ = `Property::Retaliation` (§16-13, engine-fixed trigger keyword).
//! - inherited `[When Attacking]`: a discrete optional mill (labeled yes/no gate, since it is a
//!   worded "you may") → `Op::TrashTopDeck { n: 2 }`. Feeds the purple trash-count archetype
//!   (EX2-044/074). An empty deck skips the prompt entirely.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_040::MILL_GATE;

/// Inherited `[When Attacking]`: optionally trash the top 2 cards of your deck.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let deck = ctx.game.deck_len(p);
    if deck == 0 {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&MILL_GATE)? {
        return Ok(Outcome::Nothing);
    }
    let n = 2.min(deck) as u8;
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck { player: p, n }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-040",
    name: "デビドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL_DRAGON],
    properties: &[Property::Retaliation],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash the top 2 cards of your deck.",
            "【アタック時】自分のデッキの上から2枚破棄できる。",
            "【攻擊時】可以從我方卡組最上面廢除2張卡片。",
            "【攻击时】可以丢弃我方卡组最上方的2张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Devidramon on top prints ＜Retaliation＞.
    #[test]
    fn prints_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-040"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // Inherited [When Attacking]: with Devidramon buried, its carrier may trash the top 2.
    #[test]
    fn inherited_mills_two_on_attack() {
        let reg = Registry::new(vec![&CARD, &HOST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // HOST5 on top, Devidramon as its digivolution card (inherited box live).
        g.players[0].battle.push(inst(1, &["EX2-040", "T-HOST5"]));
        g.players[0].deck = vec!["J0".into(), "J1".into(), "J2".into()];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 2, "top 2 milled");
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Declining the gate mills nothing.
    #[test]
    fn inherited_decline_mills_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-040", "T-HOST5"]));
        g.players[0].deck = vec!["J0".into(), "J1".into()];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].trash.len(),
            0,
            "declined → no mill"
        );
    }
}
