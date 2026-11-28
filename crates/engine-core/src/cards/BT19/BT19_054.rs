//! BT19-054 MegaGargomon（セントガルゴモン） — Green Digimon / Lv.6 / DP 13000 / play 13 /
//!   digivolve Green 5 from Lv.5 / Mega / Vaccine / [Machine].
//! Effect: ＜Security A. +1＞ (When this Digimon attacks a player, this Digimon checks 1 additional
//!           security card.)
//!         [When Digivolving] [When Attacking] You may return 1 of your opponent's suspended Digimon
//!           to the bottom of the deck.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_054::RETURN_GATE;
use crate::decision::prompt::catalog::bt19_054::RETURN_PICK;

/// `[When Digivolving]`/`[When Attacking]`: optionally return 1 suspended opponent Digimon to the
/// bottom of the deck.
fn return_suspended(ctx: &ActivationCtx) -> RunResult {
    // `Filter` is `Copy`, so the same value feeds both the gate check and the pick.
    let filter = Filter::opponent_digimon().suspended(true);
    // "you may" — labeled yes/no gate, offered only when a suspended opponent Digimon exists.
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        match ctx.pick_digimon_prompt(filter, false, &RETURN_PICK)? {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid,
                top: false,
            }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-054",
    name: "セントガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] You may return 1 of your opponent's suspended Digimon to the bottom of the deck.",
            "【進化時】【アタック時】レスト状態の相手のデジモン1体をデッキの下に戻せる。",
            "【進化時】【攻擊時】可將對方1隻休息狀態的數碼寶貝放回卡組下面。",
            "【进化时】【攻击时】可以将对方1只休息状态的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_security_attack_plus_one() {
        assert!(
            CARD.properties.contains(&Property::SecurityAttack(1)),
            "＜Security A. +1＞"
        );
    }

    // [When Digivolving]: return an opponent's SUSPENDED Digimon to the bottom of the deck.
    #[test]
    fn digivolving_returns_suspended_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // green Lv.5 source
        g.players[0].hand = vec!["BT19-054".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true; // the suspended target
        g.players[1].battle.push(foe);
        g.players[1].deck = vec!["T-FOE".into()];
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended foe left the battle area"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "it went to the bottom of the deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FOE"),
            "at the deck bottom (index 0)"
        );
    }

    // effect[1] [When Attacking]: same body, driven by a real attack.
    #[test]
    fn when_attacking_returns_suspended_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-054"]));
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true; // the suspended target
        g.players[1].battle.push(foe);
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        g.players[1].deck = vec!["T-FOE".into()];
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended foe left the battle area via [When Attacking]"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "it went to the bottom of the deck"
        );
    }

    // The gate: an UNSUSPENDED opponent Digimon is not a candidate → no return offered.
    #[test]
    fn skips_when_no_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT19-054".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // NOT suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !any_gate,
            "no return offered with no suspended opponent Digimon"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended foe stayed"
        );
    }
}
