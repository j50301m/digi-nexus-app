//! EX4-019 MachGaogamon（マッハガオガモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Cyborg]. Digivolve: Blue 3 from Lv.4.
//! [Effect]
//!   [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to its owner's hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If your opponent has 8 or more cards in their hand, unsuspend
//!     this Digimon.
//! [Security] (none)
//!
//! - digivolve: single printed Blue Lv.4 line (mono-colour → one `DigivolveReq`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_019::BOUNCE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &BOUNCE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[When Attacking][Once Per Turn]`: if the (host controller's) opponent has ≥8 cards in
/// hand, unsuspend the attacking host.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    let opp_hand = ctx.game.hand_len(opp);
    if opp_hand < 8 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-019",
    name: "マッハガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to its owner's hand.",
                "【進化時】Lv.4以下の相手のデジモン1体を手札に戻す。",
                "【進化時】將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If your opponent has 8 or more cards in their hand, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]相手の手札が8枚以上なら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若對方手牌8張以上時，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若对方持有8张或更多手牌，则将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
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
        name: "ガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve Gaogamon → MachGaogamon, bouncing the opponent's Lv.4.
    #[test]
    fn when_digivolving_bounces_lv4() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["EX4-019".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(2, &["T-OPP4"], false)); // Lv.4 (bounce target)
        g.players[1].battle.push(inst(3, &["T-OPP5"], false)); // Lv.5 (not a target)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Lv.4 was bounced"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPP4".to_string()),
            "returned to owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "Lv.5 untouched"
        );
    }

    // Inherited [When Attacking][OPT]: attacker (MachGaogamon over Gaogamon) unsuspends itself when
    // the opponent has ≥8 cards in hand.
    #[test]
    fn inherited_unsuspends_when_opponent_hand_ge_8() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        // A host over a MachGaogamon digivolution card (EX4-019 buried → its inherited box is live).
        g.players[0]
            .battle
            .push(inst(1, &["EX4-019", "T-SRC"], false));
        g.players[1].battle.push(inst(2, &["T-OPP4"], true)); // a weak suspended target (attacker wins)
        g.players[1].hand = vec!["T-OPP4".into(); 8]; // ≥8 cards
        g.players[1].deck = vec!["T-OPP4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the attacker unsuspended itself (opponent held ≥8 cards)"
        );
    }

    // Negative: with the opponent under 8 cards, the inherited box does nothing (stays suspended).
    #[test]
    fn inherited_no_unsuspend_below_8() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX4-019", "T-SRC"], false));
        g.players[1].battle.push(inst(2, &["T-OPP4"], true));
        g.players[1].hand = vec!["T-OPP4".into(); 5]; // <8
        g.players[1].deck = vec!["T-OPP4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker stays suspended (opponent had <8 cards)"
        );
    }
}
