//! BT2-096 The Ray of Victory（シャイニングVフォース） — Blue Option, play cost 5.
//! Effect: [Main] Return 1 of your opponent's level 5 or lower Digimon to their hand. (Trash all of
//!         the digivolution cards of that Digimon.) Then, if you have a blue Tamer in play,
//!         unsuspend 1 of your Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]`/`[Security]` share the body: bounce 1 opponent Lv≤5 Digimon (`Op::ReturnToHand`; §4-7-8
//! trashes its digivolution + link cards automatically). Then, gated on a blue Tamer in play
//! (`controls_field_card`), a labeled mandatory pick of 1 of your Digimon to `Op::Unsuspend`. Run
//! from security the controller is the defender, so "your opponent" = the attacker.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_096::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt2_096::UNSUSPEND_PICK;

fn ray_of_victory(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &BOUNCE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::ReturnToHand { iid }],
            |ctx, _| unsuspend_if_blue_tamer(ctx),
        ));
    }
    unsuspend_if_blue_tamer(ctx)
}

fn unsuspend_if_blue_tamer(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.has_color(Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-096",
    name: "シャイニングVフォース",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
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
                "[Main] Return 1 of your opponent's level 5 or lower Digimon to their hand. (Trash all of the digivolution cards of that Digimon.) Then, if you have a blue Tamer in play, unsuspend 1 of your Digimon.",
                "【メイン】Lv.5以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。その後、青の自分のテイマーがいるとき、自分のデジモン1体をアクティブにする。",
                "【主要】將對方1隻Lv.5以下的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元卡。之後，場上存在我方藍色馴獸師時，將我方1隻數碼寶貝置為活動狀態。",
                "【主要】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。此后，当我方的场上存在蓝色驯兽师时，将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| ray_of_victory(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| ray_of_victory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static TAMER_BLUE: CardDef = CardDef {
        number: "T-TMB",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] with a blue Tamer: bounce a Lv5 opponent, then unsuspend your Digimon.
    #[test]
    fn main_bounces_and_unsuspends_with_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &HIGH, &TAMER_BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], true)); // suspended → unsuspend target
        g.players[0].battle.push(inst(2, &["T-TMB"], false)); // blue Tamer
        g.players[0].hand = vec!["BT2-096".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-OPP"], false)); // Lv5 with a digivolution card
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // Lv6 → not a bounce candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // bounce target
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the return has completed before choosing the unsuspend target"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // bounced
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv6 untouched
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution card trashed
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // unsuspended
    }

    static TAMER_RED: CardDef = CardDef {
        number: "T-TMR",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer — the unsuspend
    // half runs. (The printed read answered "red" and only bounced.)
    #[test]
    fn main_unsuspends_with_a_tamer_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], true));
        let mut tamer = inst(2, &["T-TMR"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT2-096".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("src")
                .suspended,
            "the Tamer is blue NOW, so the unsuspend ran"
        );
    }

    // [Main] WITHOUT a blue Tamer: only the bounce happens.
    #[test]
    fn main_only_bounces_without_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], true)); // suspended (would-be unsuspend target)
        g.players[0].hand = vec!["BT2-096".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // bounced
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // NOT unsuspended
    }

    // [Security]: activates the [Main] body (the defender bounces the attacker side).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // p0 attacker
        g.players[0].battle.push(inst(2, &["T-OPP"], false)); // p0's other Digimon (a bounce target for the defender)
        g.players[1].security = vec!["BT2-096".into()]; // defender's only security card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // bounce a p0 Digimon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The defender (p1) used the security [Main]; from p1's POV "your opponent" = p0, so a p0
        // Digimon is bounced (here iid 2; the attacker iid 1 is also a candidate).
        assert!(c.players[1].security.is_empty()); // the option resolved + was trashed
    }
}
