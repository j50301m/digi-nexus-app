//! EX2-028 Parasitemon（パラサイモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / digivolve Green 3 from Lv.5
//!   / Mega / Virus
//! Traits: Parasite
//! [Effect]
//!   [End of Attack] You may place this Digimon under 1 of your Digimon as its bottom digivolution
//!     card.
//! [Inherited]
//!   ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q3320 — the digivolution cards under THIS Digimon are trashed; only THIS card is placed under
//!   the chosen Digimon. Q3321 — the chosen Digimon may be one without a level. Q3323 (errata) — the
//!   target is your OTHER Digimon; it cannot place itself under itself.

use crate::cards::prelude::*;

fn end_of_attack(ctx: &ActivationCtx) -> RunResult {
    match place_self_under(ctx, |d| d.is_digimon())? {
        Some(op) => Ok(Outcome::Sequence(vec![op])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "EX2-028",
    name: "パラサイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PARASITE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Attack]",
            "【アタック終了時】",
            "【攻擊結束時】",
            "【攻击结束时】",
        )),
        text: PromptText::new(
            "[End of Attack] You may place this Digimon under 1 of your Digimon as its bottom digivolution card.",
            "【アタック終了時】このデジモンを自分のデジモン1体の進化元の1番下に置ける。",
            "【攻擊結束時】可將此數碼寶貝放在我方1隻數碼寶貝的進化元最下方。",
            "【攻击结束时】可以将此数码宝贝置于我方1只数码宝贝的进化源最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_attack(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARRIER",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A vanilla security Tamer — flipping it in a security check just trashes it (no §11 battle).
    static SECTAMER: CardDef = CardDef {
        number: "T-STAM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Attack]: after attacking, place Parasitemon under another Digimon; its own under-card
    // is trashed (Q3320) and only Parasitemon is placed at the host's stack bottom.
    #[test]
    fn end_of_attack_places_self_under_other_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &SECTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        // Parasitemon (top) with an under-card, plus a separate host Digimon.
        g.players[0].battle.push(inst(1, &["T-UNDER", "EX2-028"]));
        g.players[0].battle.push(inst(2, &["T-HOST"]));
        g.players[1].security = vec!["T-STAM".into()]; // one security → the attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Parasitemon left the battle area"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack_bottom().unwrap(),
            "EX2-028",
            "placed as the host's bottom digivolution card"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UNDER"),
            "Q3320: Parasitemon's own under-card is trashed"
        );
    }

    // Inherited: +2000 DP on your turn (and ＜Security Attack +1＞ every turn).
    #[test]
    fn inherited_your_turn_dp_and_security_attack() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Parasitemon as a digivolution card under a Lv.6 carrier (9000 DP).
        g.players[0].battle.push(inst(1, &["EX2-028", "T-CARRIER"]));
        // Your turn → carrier 9000 + 2000.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000, "your turn → +2000");
        assert!(
            crate::has_security_attack(&g, &reg, 1),
            "＜Security Attack +1＞ every turn"
        );
        // Opponent's turn → the +2000 is gone (SecurityAttack persists).
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "opponent turn → no +2000"
        );
        assert!(
            crate::has_security_attack(&g, &reg, 1),
            "＜Security Attack +1＞ still granted on the opponent's turn"
        );
    }
}
