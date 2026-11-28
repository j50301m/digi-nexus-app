//! ST15-15 Breakthrough of Courage（勇気の前進） — Black Option, play cost 4.
//! Effect: While you have a Tamer with [Tai Kamiya] in its name, you may use this card without
//!         meeting its color requirements.
//!         [Main] Unsuspend 1 of your Digimon. Then, 1 of your Digimon with [Greymon] in its name
//!         isn't affected by the effects of your opponent's Digimon until the end of your
//!         opponent's turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
use crate::card_query::catalog::st15_15 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_15::IMMUNITY_TARGET;
use crate::decision::prompt::catalog::st15_15::UNSUSPEND_TARGET;

fn has_tai_tamer(def: &FieldCard<'_>) -> bool {
    def.is_tamer() && def.matches_name(&query::PRINTED_1)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        has_tai_tamer(d)
    })
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Resolve the unsuspend before choosing the independent immunity recipient.
    if let Some(u) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_TARGET)? {
        ops.push(Op::Unsuspend { iid: u });
    }
    let after = |ctx: &Ctx| {
        let mut ops = Vec::new();
        // "Then, 1 of your Digimon with [Greymon] in its name isn't affected by opponent Digimon
        // effects until the end of your opponent's turn."
        if let Some(t) = ctx.pick_digimon_prompt(
            Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GREYMON),
            false,
            &IMMUNITY_TARGET,
        )? {
            ops.push(Op::GrantImmunity {
                targets: vec![t],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(Outcome::Sequence(ops))
    };
    if ops.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| after(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST15-15",
    name: "勇気の前進",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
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
                "[Main] Unsuspend 1 of your Digimon. Then, 1 of your Digimon with [Greymon] in its name isn't affected by the effects of your opponent's Digimon until the end of your opponent's turn.",
                "【メイン】自分のデジモン1体をアクティブにする。その後、相手のターン終了まで、名称に「グレイモン」を含む自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【主要】將我方1隻數碼寶貝置為活動狀態。之後，在對方回合結束前，我方1隻名稱包含「暴龍獸」的數碼寶貝不受對方數碼寶貝的效果影響。",
                "【主要】将我方的1只数码宝贝转换为活跃状态。此后，直到对方的回合结束为止，我方1只名称中包含“暴龙兽”的数码宝贝不会受到对方数码宝贝的效果影响。",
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

    static TAI: CardDef = CardDef {
        number: "ST15-14",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red], // red Tamer — only the waiver lets the black option be used
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREY: CardDef = CardDef {
        number: "ST15-08",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn waiver_lets_a_black_option_be_used_with_a_tai_tamer() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST15-14"])); // red Tai Kamiya → waiver active
        g.players[0].hand = vec!["ST15-15".into()];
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
    fn no_tai_no_black_means_unusable() {
        let reg = Registry::new(vec![&CARD, &GREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST15-08"])); // a red Greymon, no Tai → no waiver
        g.players[0].hand = vec!["ST15-15".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack and p1's
    // revealed card runs the same body from p1's seat (their Greymon unsuspends and gains the
    // immunity).
    #[test]
    fn security_unsuspends_and_grants_greymon_immunity() {
        let reg = Registry::new(vec![&CARD, &GREY, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(1, &["T-OTH"])); // the attacker
        let mut grey = stack_of(20, &["ST15-08"]);
        grey.suspended = true;
        g.players[1].battle.push(grey);
        g.players[1].security = vec!["ST15-15".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![20]), // unsuspend the security owner's Greymon
                Answer::Iids(vec![20]), // …and make it immune to opponent Digimon effects
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| !i.suspended),
            "the security owner's Digimon unsuspended"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "…and gained the immunity"
        );
    }

    #[test]
    fn main_unsuspends_and_grants_greymon_immunity() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREY, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST15-14"])); // Tai (waiver)
        let mut grey = stack_of(2, &["ST15-08"]); // a [Greymon]
        grey.suspended = true; // will be the unsuspend target AND the immune target
        g.players[0].battle.push(grey);
        g.players[0].hand = vec!["ST15-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Unsuspend the Greymon (iid 2).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        // Grant immunity to the Greymon (iid 2 — the only [Greymon]).
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "unsuspended"
        );
        // The Greymon carries the immunity modifier now.
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "immune granted"
        );
    }
    #[test]
    fn security_courage_unsuspends_independently_and_immunity_ends_current_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].security = vec![SecCard::down("ST15-15".into())];
            game.players[owner].battle = vec![
                witness::instance(1, &["ST1-03"]),
                witness::instance(2, &["EX10-007"]),
            ];
            game.players[owner].battle[0].suspended = true;
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![2])),
                StepResult::Idle
            );
            assert!(
                !engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended
            );
            assert!(
                crate::collect_modifiers(engine.game(), &registry, 2)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
            );
            assert!(
                !crate::collect_modifiers(engine.game(), &registry, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                "the two picks are independent"
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(
                !crate::collect_modifiers(engine.game(), &registry, 2)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                "the immunity ends with the current opponent turn"
            );
        }
    }
}
