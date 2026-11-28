//! BT10-052 Cherrymon（ジュレイモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Vegetation], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Digisorption -2＞ (When one of your Digimon would digivolve into this card from your
//!           hand, you may suspend 1 of your Digimon to reduce the digivolution cost by 2.)
//!         [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, you may switch the
//!           target of attack to 1 of your suspended Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1975, Q1976, §15-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_052::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt10_052::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt10_052::SWITCH_GATE;
use crate::decision::prompt::catalog::bt10_052::SWITCH_PICK;

fn digisorption_2(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 2, &SUSPEND_GATE, &SUSPEND_PICK)
}

fn opponent_turn_switch_to_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your suspended Digimon" — incl. this Cherrymon itself if suspended (Q1975).
    let cands = ctx.all_digimons(Filter::your_digimon().suspended(true));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-052",
    name: "ジュレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    properties: &[Property::Digisorption(-2)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, you may switch the target of attack to 1 of your suspended Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をレスト状態の自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可以將攻擊對象變為我方1隻休息狀態的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只处于休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "before-timing-header",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Digisorption -2＞ (When one of your Digimon would digivolve into this card from your hand, you may suspend 1 of your Digimon to reduce the digivolution cost by 2.)",
                "≪吸収進化-2≫（手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コスト-2）",
                "《吸收進化-2》（進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-2）",
                "《吸收进化-2》（当将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-2）",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption_2(ctx),
        }),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_turn_switch_to_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    static G4: CardDef = CardDef {
        number: "T-G4-52",
        name: "Greenfourmon52",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER52",
        name: "Othermon52",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER52: CardDef = CardDef {
        number: "T-FILL52",
        name: "Fillmon52",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // N1 pool-3: digivolving into Cherrymon (in hand) opens the <Digisorption -2> window;
    // suspending another Digimon pays 2 - 2 = 0 of the printed cost.
    #[test]
    fn digisorption_window_reduces_by_two_when_paid() {
        let reg = Registry::new(vec![&CARD, &G4, &OTHER, &FILLER52]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-G4-52"], false));
        g.players[0].battle.push(inst(2, &["T-OTHER52"], false));
        g.players[0].hand = vec!["BT10-052".into()];
        g.players[0].deck = vec!["T-FILL52".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 9,
            "printed line cost 3, minus Digisorption -2 = 1 paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon was suspended as the cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("BT10-052")),
            "digivolved into Cherrymon"
        );
    }

    // [Opponent's Turn]: an opponent attacks the player; Cherrymon switches the attack onto a friendly
    // SUSPENDED ally (here forced — the only suspended candidate).
    #[test]
    fn switches_attack_to_suspended_ally() {
        let reg = Registry::new(vec![&CARD, &ALLY, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-052"], false)); // Cherrymon (unsuspended)
        g.players[0].battle.push(inst(2, &["T-ALY"], true)); // a suspended ally (the new target)
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].deck = vec!["T-ATK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the switch gate was offered");
        // The suspended ally (5000) loses to the 6000 attacker → deleted; Cherrymon untouched.
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the attack hit the redirected ally"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Cherrymon untouched"
        );
    }

    // No suspended friendly Digimon → no switch gate.
    #[test]
    fn no_switch_without_a_suspended_friendly() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-052"], false)); // unsuspended Cherrymon (no susp ally)
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].deck = vec!["T-ATK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "no suspended friendly → no switch gate");
    }
}
