//! BT1-113 Forbidden Temptation（フォービドゥンテンプテイション） — Green Option, play cost 4.
//! Effect: [Main] Until the end of your opponent's next turn, 1 of your opponent's Digimon
//!         can't attack or block.
//! Inherited: (none)
//! Security: [Security] Your opponent's Digimon don't unsuspend during their next unsuspend
//!           phase.
//!
//! - [Security]: all opposing Digimon skip only their next unsuspend phase.
//!
//! References: §11-1-2, §12-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_113::RESTRICT_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-113",
    name: "フォービドゥンテンプテイション",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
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
                "[Main] Until the end of your opponent's next turn, 1 of your opponent's Digimon can't attack or block.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン1体はアタックとブロックができない。",
                "【主要】在下一個對方回合結束前，對方1隻數碼寶貝無法攻擊和格擋。",
                "【主要】直到下个对方的回合结束时为止，对方的1只数码宝贝无法进行攻击和阻挡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Your opponent's Digimon don't unsuspend during their next unsuspend phase.",
                "【セキュリティ】次の相手のアクティブフェイズでは、相手のデジモン全てはアクティブにならない。",
                "【安全區】在對方下一個活動階段，對方全體數碼寶貝將無法活動。",
                "【安防】下个对方的激活阶段中，对方无法将任何数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &RESTRICT_PROMPT,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![
                            Op::Restrict {
                                iid: iid.clone(),
                                restriction: Restriction::Attack,
                                duration: Duration::UntilEndOfOpponentsNextTurn,
                            },
                            Op::Restrict {
                                iid,
                                restriction: Restriction::Block,
                                duration: Duration::UntilEndOfOpponentsNextTurn,
                            },
                        ]),
                        None => Outcome::Nothing,
                    },
                )
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::SetNextUnsuspendPhaseLock {
                        max_dp: None,
                        digimon_only: true,
                        player: 1 - ctx.controller,
                    }]))
                },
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
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn restricted(inst: &Instance, r: Restriction) -> bool {
        inst.buffs().iter().any(|b| b.kind == BuffKind::Restrict(r))
    }

    #[test]
    fn main_restricts_attack_and_block() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[0].hand = vec!["BT1-113".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let inst = &e.committed().players[1].battle[0];
        assert!(restricted(inst, Restriction::Attack));
        assert!(restricted(inst, Restriction::Block));
    }

    #[test]
    fn security_marks_opponents_no_unsuspend() {
        // p0 attacks p1; p1 reveals → every p0 Digimon gets the no-unsuspend marker.
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SRC")); // attacker
        g.players[0].battle.push(on_field(2, "T-FOE"));
        g.players[1].security = vec!["BT1-113".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .len(),
            1
        );
        assert_eq!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects[0]
                .affected,
            vec![0]
        );
        assert!(!crate::state::restriction_active(
            c,
            &reg,
            1,
            Restriction::Unsuspend
        ));
    }
}
