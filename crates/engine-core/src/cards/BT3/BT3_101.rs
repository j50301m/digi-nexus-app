//! BT3-101 Bifrost（ビフロスト） — Yellow Option, play cost 3.
//! Effect: [Main] 1 of your opponent's Digimon gets -3000 DP and ＜Security Attack -1＞ (This
//!           Digimon checks 1 fewer security card) until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: [Security] 1 of your opponent's Digimon gets -3000 DP and ＜Security Attack -1＞ (This
//!           Digimon checks 1 fewer security card) for the turn.
//!
//! `[Main]` and `[Security]` share one body parameterised by DURATION:
//!
//! References: §17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_101::DEBUFF_PICK;

fn debuff(ctx: &Ctx, duration: Duration) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: -3000,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(-1),
            duration,
        },
    ]))
}

fn main_debuff(ctx: &Ctx) -> RunResult {
    debuff(ctx, Duration::UntilEndOfOpponentsNextTurn)
}

fn security_debuff(ctx: &Ctx) -> RunResult {
    debuff(ctx, Duration::ThisTurn)
}

pub static CARD: CardDef = CardDef {
    number: "BT3-101",
    name: "ビフロスト",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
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
                "[Main] 1 of your opponent's Digimon gets -3000 DP and ＜Security Attack -1＞ (This Digimon checks 1 fewer security card) until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン1体のDPを-3000し、そのデジモンに≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
                "【主要】在下一個對方回合結束前，對方1隻數碼寶貝的DP值-3000，並造成該數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
                "【主要】直到下个对方的回合结束时为止，对方1只数码宝贝的DP-3000，并给与其《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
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
                "[Security] 1 of your opponent's Digimon gets -3000 DP and ＜Security Attack -1＞ (This Digimon checks 1 fewer security card) for the turn.",
                "【セキュリティ】このターンの間、相手のデジモン1体のDPを-3000し、そのデジモンに≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
                "【安全區】此回合內，對方1隻數碼寶貝的DP值-3000，並造成該數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
                "【安防】本回合中，对方1只数码宝贝的DP-3000，并给与其《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_debuff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        properties: &[Property::SecurityAttack(1)], // checks 2 normally → -1 brings it to +0
        ..CardDef::EMPTY
    };
    // A yellow Digimon source for the §4-22 colour requirement.
    static YEL_SRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellow Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: the chosen opponent Digimon gets -3000 DP and ＜Security Attack -1＞.
    #[test]
    fn main_applies_dp_and_security_attack_debuff() {
        let reg = Registry::new(vec![&CARD, &FOE, &YEL_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-101".into()];
        g.players[0].battle = vec![inst(20, &["T-YSRC"])]; // §4-22 colour
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000, "7000 − 3000");
        // The granted ＜Security Attack -1＞ landed. (The engine's `security_check_count` SUMS it
        // with FOE's printed +1 to a net +0 bonus; `has_keyword` matches exact-valued icons, not
        // the sum, so we assert the grant's presence directly.)
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "the ＜Security Attack -1＞ grant was applied"
        );
    }

    // [Security]: a checked Bifrost applies the same debuff (for the turn) — the security owner picks.
    #[test]
    fn security_applies_debuff() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-FOE"])]; // attacker (p1)
        g.players[0].security = vec!["BT3-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(d.chooser, 0, "the security owner picks");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000,
            "7000 − 3000 from the [Security] debuff"
        );
    }
}
