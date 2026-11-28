//! ST13-15 Direct Smasher（ディレクトスマッシャー） — Red Option, play cost 7.
//! Effect: While you have a Digimon with [Legend-Arms] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Delete 1 of your opponent's Digimon with the highest DP.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! References: §2-5, §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_15::DELETE_HIGHEST_DP;

fn main_effect(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opps.iter().map(|i| ctx.dp(i)));
    if !max.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon to delete
    }
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_dp(max),
        false,
        &DELETE_HIGHEST_DP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        legend_arms(d, &crate::card_query::catalog::st13_15::TRAIT_EXACT_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST13-15",
    name: "ディレクトスマッシャー",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Main] Delete 1 of your opponent's Digimon with the highest DP.",
                "【メイン】最もDPの高い相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值最高的數碼寶貝。",
                "【主要】消灭对方1只DP最高的数码宝贝。",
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

    static LA: CardDef = CardDef {
        number: "T-LA",
        name: "LegendArmsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // NOT red — only the waiver lets the red option be used
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LA, &BIG, &SMALL])
    }

    #[test]
    fn waiver_lets_the_red_option_be_used_with_a_legend_arms_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LA"])); // blue Legend-Arms → waiver active
        g.players[0].hand = vec!["ST13-15".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIG"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn no_legend_arms_no_red_means_unusable() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-BIG"])); // blue, no Legend-Arms
        g.players[0].hand = vec!["ST13-15".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // effect[1] [Security]: activates the same delete-highest-DP body from the security stack.
    #[test]
    fn security_deletes_the_highest_dp_opponent() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-BIG"])); // attacker, 11000 = highest
        g.players[1].battle.push(stack_of(11, &["T-SMALL"])); // 3000
        g.players[0].security = vec!["ST13-15".into()];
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
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the highest-DP attacker was deleted via [Security]"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    #[test]
    fn main_deletes_the_highest_dp_opponent() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LA"])); // waiver
        g.players[0].hand = vec!["ST13-15".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIG"])); // 11000 = highest
        g.players[1].battle.push(stack_of(11, &["T-SMALL"])); // 3000
        let mut e = Engine::new(g, &reg);
        // Only the 11000 (highest) is a legal target → forced single pick.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let p1 = &e.committed().players[1];
        assert!(p1.battle.iter().all(|i| i.iid != 10)); // highest deleted
        assert!(p1.battle.iter().any(|i| i.iid == 11)); // the smaller survived
    }
}
