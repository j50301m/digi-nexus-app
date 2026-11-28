//! BT10-109 Reinforcement Plug-In O（強化プラグインO） — White Option, play cost 2.
//! Effect: While you have a Tamer in play, you may use this card without meeting its color
//!         requirements.
//!         [Main] 1 of your Digimon gets +3000 DP until the end of your opponent's turn.
//! Inherited: (none)
//! Security: [Security] Gain 1 memory and add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:
//! - `color_waiver`: while the controller has a battle-area Tamer, the White requirement is waived.
//! - `[Main]` (`ActiveAt::Hand`): +3000 DP to 1 of your Digimon for `Duration::UntilNextTurn`
//!   ("until the end of your opponent's turn") — `Op::ModifyDp`.
//! - `[Security]` (`ActiveAt::Security`): `Op::GainMemory{+1}` then `Op::ReturnThisSecurityCard`
//!   ("add this card to its owner's hand").

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_109::DP_PICK;

/// `color_waiver`: while the controller has any battle-area Tamer, the colour requirement is waived.
fn tamer_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}

fn main_buff(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: 3000,
        duration: Duration::UntilNextTurn,
    }]))
}

fn security_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        Op::ReturnThisSecurityCard,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-109",
    name: "強化プラグインO",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    color_waiver: Some(tamer_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Gain 1 memory and add this card to its owner's hand.",
                "【セキュリティ】メモリー+1し、このカードを手札に加える。",
                "【安全區】記憶體+1，並將這張卡片加入手牌。",
                "【安防】内存值+1，且此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon gets +3000 DP until the end of your opponent's turn.",
                "【メイン】次の相手のターン終了まで、自分のデジモン1体をDP+3000。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝的DP值+3000。",
                "【主要】直到下个对方的回合结束为止，我方1只数码宝贝DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static DGM: CardDef = CardDef {
        number: "T-DGM",
        name: "Digi",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // color_waiver: a Tamer in play lets the White option be used with no white card.
    #[test]
    fn color_waiver_with_tamer() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-109".into()];
        g.players[0].battle.push(inst(1, "T-TAM")); // red Tamer, no white anywhere
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a Tamer waives the white colour requirement"
        );
    }

    // [Main]: +3000 DP to a chosen Digimon.
    #[test]
    fn main_grants_plus_3000() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-109".into()];
        g.players[0].battle.push(inst(1, "T-TAM"));
        g.players[0].battle.push(inst(2, "T-DGM")); // base 5000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            8000,
            "+3000 DP applied"
        );
    }

    // [Security]: gain 1 memory and add this card to the owner's hand.
    #[test]
    fn security_gains_memory_and_returns_self() {
        let reg = Registry::new(vec![&CARD, &DGM]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-DGM")); // p1 attacker
        g.players[0].security = vec!["BT10-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 1, "[Security] gained 1 memory");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT10-109"),
            "the Option was added to the owner's hand"
        );
    }
}
