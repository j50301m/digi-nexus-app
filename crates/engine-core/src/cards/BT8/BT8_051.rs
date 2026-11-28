//! BT8-051 Digmon（ディグモン） — Green/Yellow Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Insectoid], Free.
//! Digivolve: Green Lv.3: Cost 3 / [Digivolve] 2 from [Armadillomon].
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Armadillomon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Attacking] 1 of your opponent's suspended Digimon gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: BOTH the printed generic line `Green Lv.3: Cost 3` (authoritative
//!   `digivolve_requirements`) AND the special name-line `[Digivolve] 2 from [Armadillomon]`
//!   (name_exact "アルマジモン", colour-agnostic, cost 2). Same dual-line shape as ST17-06 Rapidmon.
//! - properties: ＜Armor Purge＞ (§16-19, A2 — would-be-deleted, trash the top card to survive).
//! - effect `[When Attacking]`: pick 1 opponent SUSPENDED Digimon
//!   (`Filter::opponent_digimon().suspended(true)`) → -3000 DP for the turn (`Duration::ThisTurn`).
//!   Mandatory single pick; no suspended opponent ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_051::DEBUFF_PICK;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &DEBUFF_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no suspended opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-051",
    name: "ディグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("アルマジモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] 1 of your opponent's suspended Digimon gets -3000 DP for the turn.",
            "【アタック時】このターンの間、レスト状態の相手のデジモン1体をDP-3000。",
            "【攻擊時】此回合內，對方1隻休息狀態的數碼寶貝的DP值-3000。",
            "【攻击时】本回合中，对方1只处于休息状态的数码宝贝DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARMADILLO: CardDef = CardDef {
        number: "T-ARM",
        name: "アルマジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUSP_FOE: CardDef = CardDef {
        number: "T-SF",
        name: "Suspfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNSUSP_FOE: CardDef = CardDef {
        number: "T-UF",
        name: "Unsuspfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Special Digivolution Condition]: digivolves from an [Armadillomon] for 2 (name-line).
    #[test]
    fn armor_digivolves_from_armadillomon_for_two() {
        let reg = Registry::new(vec![&CARD, &ARMADILLO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-ARM"], false));
        g.players[0].hand = vec!["BT8-051".into()];
        g.players[0].deck = vec!["T-ARM".into()];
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-051")
        );
        assert_eq!(c.memory, 3, "[Digivolve] 2 from [Armadillomon] (5 − 2)");
    }

    // [When Attacking]: only a SUSPENDED opponent Digimon is a candidate; it gets -3000 DP this turn.
    #[test]
    fn debuffs_suspended_opponent_only() {
        let reg = Registry::new(vec![&CARD, &SUSP_FOE, &UNSUSP_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT8-051"], false));
        g.players[1].battle.push(inst(10, &["T-SF"], true)); // suspended → candidate
        g.players[1].battle.push(inst(11, &["T-UF"], false)); // unsuspended → NOT a candidate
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "suspended opponent is a candidate");
                    assert!(
                        !options.contains(&11),
                        "unsuspended opponent is NOT a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000 - 3000,
            "suspended foe −3000"
        );
    }

    // No suspended opponent → the attack proceeds with no debuff (mandatory pick over an empty set).
    #[test]
    fn no_suspended_opponent_no_debuff() {
        let reg = Registry::new(vec![&CARD, &UNSUSP_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT8-051"], false));
        g.players[1].battle.push(inst(11, &["T-UF"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 11),
            5000,
            "no debuff to the unsuspended foe"
        );
    }
}
