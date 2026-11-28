//! EX4-025 Turuiemon（トゥルイエモン） — Digimon / Yellow·Green / Lv.4 / DP 4000 / play cost 4 / Champion / Data /
//!   [Beastkin]. Digivolve: Yellow/Green 3 from Lv.3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Lopmon] or [Terriermon] in name
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//! [Inherited]
//!   [End of Attack] [Once Per Turn] If you have another suspended Digimon in play, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - digivolve: the printed 2-colour Yellow/Green Lv.3 line = TWO single-colour OR lines (§8-1-2-1
//!   "Yellow/Green" accepts a mono-colour source, per the recurring dual-colour split — the matcher
//!   ANDs `req.colors`, so one line per colour). Plus the special name lines: Lv.3 w/[Lopmon] OR
//!   [Terriermon] in name (name-contains) → cost 2 (two lines, one per name alternative).
//!
//! - inherited `[End of Attack][Once Per Turn]`: if the host controller has ANOTHER suspended Digimon
//!   (excluding the host itself), 1 opponent Digimon gets -2000 DP for the turn.
//!
//! References: §16-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_025::DEBUFF_PICK;

/// Inherited `[End of Attack][Once Per Turn]`: with another of your suspended Digimon in play, 1
/// opponent Digimon gets -2000 DP for the turn.
fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    // "another suspended Digimon" = a suspended own Digimon that is NOT the host.
    let have_other_suspended = !ctx
        .all_digimons(Filter::your_digimon().suspended(true).exclude(me))
        .is_empty();
    if !have_other_suspended {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-025",
    name: "トゥルイエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Yellow/Green Lv.3 cost 3 → two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Special: Lv.3 w/[Lopmon] OR [Terriermon] in name → cost 2 (two name-contains lines).
        DigivolveReq {
            name: Some("ロップモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name: Some("テリアモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Attack][Once Per Turn]",
            "【アタック終了時】[ターンに1回]",
            "【攻擊結束時】［每回合1次］",
            "【攻击结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Attack][Once Per Turn] If you have another suspended Digimon in play, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック終了時】[ターンに1回]他のレスト状態の自分のデジモンがいるなら、このターンの間、相手のデジモン1体をDP-2000。",
            "【攻擊結束時】［每回合1次］若場上存在我方其他休息狀態的數碼寶貝，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击结束时】[每回合1次]若我方场上存在其它处于休息状态的数码宝贝，则本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_end_of_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOPMON: CardDef = CardDef {
        number: "T-LOP",
        name: "ロップモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Special digivolution: [Lopmon] (Lv.3) → Turuiemon for cost 2.
    #[test]
    fn special_digivolve_from_lopmon_costs_2() {
        let reg = Registry::new(vec![&CARD, &LOPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-LOP"], false));
        g.players[0].hand = vec!["EX4-025".into()];
        g.players[0].deck = vec!["T-LOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // memory 5 → 3 (paid the cost-2 special line, the cheapest satisfied for a Lopmon source).
        assert_eq!(e.committed().memory, 3, "the [Lopmon] special line cost 2");
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("EX4-025"),
            "Turuiemon is the new top"
        );
    }

    #[test]
    fn has_printed_alliance() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX4-025"], false));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Alliance
        ));
    }

    // Inherited [End of Attack][OPT]: with another suspended ally, an opponent Digimon loses 2000 DP.
    // The attacker beats a weak target (so it survives to fire [End of Attack]); the -2000 lands on a
    // SEPARATE surviving opponent.
    #[test]
    fn inherited_debuffs_when_another_suspended() {
        let reg = Registry::new(vec![&CARD, &ALLY, &OPP, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // A host over a Turuiemon digivolution card (EX4-025 buried → inherited live); a separate
        // ally is already suspended.
        g.players[0]
            .battle
            .push(inst(1, &["EX4-025", "T-ALLY"], false)); // attacker/host (top T-ALLY 5000)
        g.players[0].battle.push(inst(2, &["T-ALLY"], true)); // another suspended ally
        g.players[1].battle.push(inst(3, &["T-WEAK"], true)); // weak suspended target (1000 → deleted)
        g.players[1].battle.push(inst(4, &["T-OPP"], true)); // the -2000 target (6000, survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(3),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&4) => {
                    e.answer_choice(Answer::Iids(vec![4])) // the -2000 target
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline Alliance / other gates
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 4),
            4000,
            "the opponent Digimon lost 2000 DP (6000 → 4000)"
        );
    }
}
