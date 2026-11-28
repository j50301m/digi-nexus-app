//! BT19-092 Wadatsumi Purification（海神之祓） — Option / Blue / play cost 5 / [LIBERATOR].
//! Effect:
//!   [Main] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck. By
//!     returning 1 of your blue Digimon to the bottom of the deck, instead return 1 of your opponent's
//!     level 6 or lower Digimon to the bottom of the deck.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effects.
//! Q&A: Q3165 — when you return one of YOUR blue Digimon to the bottom of the deck, you CAN activate the
//!   upgrade and then return 1 of your opponent's level 6 or lower Digimon to the bottom of the deck.
//!
//! - [Main] (`When::Main`, `ActiveAt::Hand`) — one effect with an OPTIONAL "by returning 1 of your blue
//!   Digimon" cost that UPGRADES the target cap from ≤Lv.4 to ≤Lv.6 ("instead" → the upgraded return
//!   REPLACES the base, not in addition). Offered as a labeled yes/no gate only when you have a blue
//!   Digimon to return (§15-7 cost payable); opting in makes the own-blue pick mandatory. The opponent
//!   target return is mandatory when a legal target exists (no "may").
//! - [Security] (`When::Security`, `ActiveAt::Security`) reuses the SAME run ("Activate this card's
//!   [Main] effects"); `ctx.controller` is the security owner, so "your opponent" resolves correctly.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_092::OPP_PICK;
use crate::decision::prompt::catalog::bt19_092::OWN_BLUE_PICK;

static MAIN: EffectStage = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &OWN_BLUE_PICK,
            may_decline: true,
        }),
        benefit: &EffectStage::Process(|ctx, _| return_one_opponent(ctx, 6)),
    },
    otherwise: &EffectStage::Process(|ctx, _| return_one_opponent(ctx, 4)),
};

/// "return 1 of your opponent's Digimon with a level of `cap` or lower to the bottom of the deck."
fn return_one_opponent(ctx: &Ctx, cap: u8) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(cap), false, &OPP_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-092",
    name: "海神之祓",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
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
                "[Main] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck. By returning 1 of your blue Digimon to the bottom of the deck, instead return 1 of your opponent's level 6 or lower Digimon to the bottom of the deck.",
                "【メイン】Lv.4以下の相手のデジモン1体をデッキの下に戻す。青の自分のデジモン1体をデッキの下に戻すことで、代わりにLv.6以下の相手のデジモン1体をデッキの下に戻す。",
                "【主要】將對方1隻Lv.4以下的數碼寶貝放回卡組下面。將我方1隻藍色數碼寶貝放回卡組下面，則替換成將對方1隻Lv.6以下的數碼寶貝放回卡組下面。",
                "【主要】将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。可将我方的1只蓝色数码宝贝放回到卡组最下方，并改为将对方1只等级不高于Lv.6的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static MYBLUE: CardDef = CardDef {
        number: "T-MB",
        name: "Mybluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPP4, &OPP6, &MYBLUE])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Base path: decline the upgrade → only a ≤Lv.4 opponent Digimon may be returned (the Lv.6 is out of
    // range), and nothing of yours is returned.
    #[test]
    fn main_base_returns_le4_only() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MB"])); // a blue Digimon (so the gate is offered)
        g.players[0].hand = vec!["BT19-092".into()];
        g.players[1].battle.push(inst(2, &["T-O4"]));
        g.players[1].battle.push(inst(3, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the upgrade
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2),
                        "the Lv.4 opponent Digimon is a legal base target"
                    );
                    assert!(
                        !options.contains(&3),
                        "the Lv.6 is out of the ≤Lv.4 base range"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Lv.4 was returned"
        );
        assert!(
            c.players[1].deck.last().map(|card| card.as_str()) == Some("T-O4"),
            "to the DECK BOTTOM"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "your blue Digimon stayed (declined)"
        );
    }

    // Upgrade path (Q3165): return your blue Digimon → a ≤Lv.6 opponent Digimon may be returned instead.
    #[test]
    fn main_upgrade_returns_le6_by_returning_own_blue() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MB"]));
        g.players[0].hand = vec!["BT19-092".into()];
        g.players[1].battle.push(inst(3, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the upgrade
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&OWN_BLUE_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&3),
                        "the Lv.6 opponent Digimon is now in range"
                    );
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "your blue Digimon was returned (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.6 opponent Digimon was returned"
        );
        assert!(
            c.players[1].deck.last().map(|card| card.as_str()) == Some("T-O6"),
            "opp Digimon to the deck bottom"
        );
    }

    // [Security]: the same [Main] effect runs for the defending player (security owner) — base path.
    #[test]
    fn security_activates_main() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-O4"])); // p0 attacks p1's security
        g.players[1].security = vec!["BT19-092".into()];
        g.players[1].deck = vec!["T-O4".into(), "T-O4".into()];
        g.players[0].battle.push(inst(2, &["T-O4"])); // p0 Digimon the [Security] (p1's) can return (≤Lv.4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // p1 has no blue Digimon anyway
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Security] returned the attacker's ≤Lv.4 Digimon"
        );
    }
}
