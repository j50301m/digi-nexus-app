//! ST12-16 Quake! Blast! Fire! Father!（地神！神鳴！神馳！親父！） — Black Option, play cost 7.
//! Effect: While you have a Digimon with [Huckmon] or [Sistermon] in its name or [Royal Knight] in
//!         its traits in play, you may use this card without meeting its color requirements.
//!         [Main] Delete 1 of your opponent's Digimon with a play cost of 13 or less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - A6: the colour-requirement waiver (`color_waiver`) — while the controller has a
//!   [Huckmon]/[Sistermon]/[Royal Knight] Digimon, the §4-22 black requirement is waived.
//! - [Main] / [Security]: delete 1 opponent Digimon with play cost ≤ 13 (`Filter::max_play_cost`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_16::DELETE_LE13;

fn main_effect(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(13),
        false,
        &DELETE_LE13,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        huckmon_sistermon_or_rk(
            d,
            &crate::card_query::catalog::st12_16::NAME_CONTAINS_1,
            &crate::card_query::catalog::st12_16::NAME_CONTAINS_2,
            &crate::card_query::catalog::st12_16::TRAIT_EXACT_1,
        )
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST12-16",
    name: "地神！神鳴！神馳！親父！",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] Delete 1 of your opponent's Digimon with a play cost of 13 or less.",
                "【メイン】登場コスト13以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻登場消耗值13以下的數碼寶貝。",
                "【主要】消灭对方1只登场费用不高于13的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx), // "[Security] Activate this card's [Main] effect."
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // red, NOT black — only the waiver lets the black option be used
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤ 13 → a legal delete target
        ..CardDef::EMPTY
    };
    static BIGOPP: CardDef = CardDef {
        number: "T-BIGOPP",
        name: "BigOppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14), // > 13 → NOT a legal target
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HUCK, &OPP, &BIGOPP])
    }

    #[test]
    fn waiver_lets_a_black_option_be_used_without_a_black_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-HUCK"])); // red Huckmon → waiver active
        g.players[0].hand = vec!["ST12-16".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        // With the waiver, the black option is usable despite no black field card.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10)); // ≤13 deleted
    }

    #[test]
    fn no_waiver_no_black_means_unusable() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // No Huckmon/Sistermon/RK and no black Digimon → the black colour requirement isn't met.
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // a blue Digimon of p0's
        g.players[0].hand = vec!["ST12-16".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn cannot_delete_a_cost_14_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-HUCK"]));
        g.players[0].hand = vec!["ST12-16".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIGOPP"])); // cost 14 — out of range
        let mut e = Engine::new(g, &reg);
        // No legal ≤13 target ⇒ the effect auto-resolves with no deletion (forced empty pick).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10)); // survived
    }

    // box #1 [Security]: checked on the opponent's attack, the same body deletes one of the
    // ATTACKING player's ≤13-cost Digimon; their cost-14 one is out of range.
    #[test]
    fn security_deletes_an_attacker_side_digimon_within_cost_13() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // cost 5 — the attacker, in range
        g.players[1].battle.push(stack_of(11, &["T-BIGOPP"])); // cost 14 — out of range
        g.players[0].security = vec!["ST12-16".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤13-cost attacker was deleted by the [Security] effect"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-14 Digimon was never a candidate"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
