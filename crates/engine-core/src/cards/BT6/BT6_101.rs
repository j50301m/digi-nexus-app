//! BT6-101 Wyvern's Breath（ブレス・オブ・ワイバーン） — Yellow Option, play cost 8.
//! Effect: [Main] 1 of your opponent's Digimon gets -15000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` / `[Security]` (shared body): a mandatory labeled pick of 1 opponent Digimon →
//!   `Op::ModifyDp{-15000, ThisTurn}` (a §17 rule check then deletes it if this brought it to 0 DP).
//!   No opponent Digimon ⇒ nothing happens.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_101::DP_PICK;

fn dp_body(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -15000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-101",
    name: "ブレス・オブ・ワイバーン",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(8),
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
                "[Main] 1 of your opponent's Digimon gets -15000 DP for the turn.",
                "【メイン】このターンの間、相手のデジモン1体のDPを-15000する。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-15000。",
                "【主要】本回合中，对方1只数码宝贝的DP-15000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dp_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dp_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A YELLOW Digimon on the user's field satisfies the §4-22 colour requirement for this Yellow Option.
    static USER_YELLOW: CardDef = CardDef {
        number: "T-UYEL",
        name: "Useryellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[1] [Security]: activates the same -15000 DP body off a security check — the
    // attacker (12000 DP, sole opponent Digimon) is deleted via the §17 rule check.
    #[test]
    fn security_minus_15000_deletes_the_attacker() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-OPP"]));
        g.players[0].security = vec!["BT6-101".into()];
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
            "the attacker dropped to 0 DP and was deleted via [Security]"
        );
    }

    // [Main]: -15000 DP brings a 12000 Digimon below 0 → §17 deletes it.
    #[test]
    fn main_minus_15000_deletes_via_rule_check() {
        let reg = Registry::new(vec![&CARD, &OPP, &USER_YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-101".into()];
        g.players[0].battle.push(stack_of(1, &["T-UYEL"])); // §4-22: a yellow Digimon to use the yellow Option
        g.players[1].battle.push(stack_of(20, &["T-OPP"])); // 12000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the Digimon dropped to 0 DP and was deleted"
        );
    }
}
