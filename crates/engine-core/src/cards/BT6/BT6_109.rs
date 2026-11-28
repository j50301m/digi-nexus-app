//! BT6-109 Fly Bullet（フライバレット） — Purple Option, play cost 7.
//! Effect: If you have a Digimon with [Three Musketeers] in its type in play, you may use this
//!         Option card without meeting its color requirements.
//!         [Main] Delete 1 of your opponent's level 6 or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `color_waiver`: while the controller has a battle-area Digimon whose top has the [Three
//!   Musketeers] trait, the §4-22 purple requirement is waived (Q1493 — even with no purple
//!   Digimon/Tamer). (The ST16-15 `color_waiver` field pattern.)
//! - `[Main]` / `[Security]` (shared body): a mandatory labeled pick of 1 opponent Digimon of level
//!   6 or lower (`Filter::max_level(6)`) → `Op::Delete`. No eligible target ⇒ nothing happens.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_109::DELETE_PICK;

/// A card with the [Three Musketeers] trait (the §A7 rule-trait view).
fn three_musketeers(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt6_109::TRAIT_EXACT_1.matches(&def)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        three_musketeers(d)
    })
}

fn delete_body(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-109",
    name: "フライバレット",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    color_waiver: Some(waiver),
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
                "[Main] Delete 1 of your opponent's level 6 or lower Digimon.",
                "【メイン】Lv.6以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.6以下的數碼寶貝。",
                "【主要】消灭对方1只等级不高于Lv.6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MUSKETEER: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // NOT purple — only the waiver lets the purple option be used
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Lv7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1493: a [Three Musketeers] Digimon (even non-purple) waives the purple colour requirement.
    #[test]
    fn waiver_lets_purple_option_be_used() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"]));
        g.players[0].hand = vec!["BT6-109".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // effect[1] [Security]: activates the same delete-Lv≤6 body off a security check — the
    // attacker (Lv6, sole opponent Digimon) is a legal, deletable target.
    #[test]
    fn security_deletes_the_attacker_under_level_cap() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-L6"]));
        g.players[0].security = vec!["BT6-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted via [Security]"
        );
    }

    // [Main]: only a Lv≤6 opp Digimon may be deleted (the Lv7 is not a legal target).
    #[test]
    fn main_deletes_lv6_or_lower_only() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER, &LV6, &LV7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"])); // waiver source
        g.players[0].hand = vec!["BT6-109".into()];
        g.players[1].battle.push(stack_of(20, &["T-L6"])); // Lv6 (deletable)
        g.players[1].battle.push(stack_of(21, &["T-L7"])); // Lv7 (not deletable)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "Lv6 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "Lv7 survives"
        );
    }
}
