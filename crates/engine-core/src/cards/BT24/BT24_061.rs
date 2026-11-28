//! BT24-061 Vademon（ベーダモン） — Digimon / Black / Lv.5 / DP 7000 / play 6 / Ultimate / Virus /
//!   [Alien]/[Iliad]/[TS].
//! Digivolve: Black Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 of your opponent's play cost 3 or lower Digimon or Tamers
//!     to the top of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: the printed Black Lv.4 cost-3 line + the [TS]-trait Lv.4 cost-3 line (same cost —
//!   M1 sort+dedup keeps the prompt single).
//!
//! References: §15-5, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_061::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt24_061::RETURN_PICK;

/// `[On Play]`/`[When Digivolving]`: return 1 opponent play-cost-≤3 Digimon-or-Tamer to the deck top.
fn return_cheap_to_deck_top(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Opponent battle-area Digimon OR Tamer instances (face-down = neither) with effective play
    // cost ≤ 3 (§A2 — the same effective read `Filter::max_play_cost` uses).
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        // Q843: a card with NO play cost is outside the play-cost order, so it
        // never satisfies a "play cost N or less" bound.
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, &i.iid())
                .matches(|c| c <= 3)
        })
        .map(|i| i.iid())
        .collect();
    // Mandatory ("return 1 …") — an empty pool auto-resolves to nothing.
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: true,
    }]))
}

/// Inherited `[When Attacking][OPT]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
fn attacking_dedigivolve(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DEDIGI_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-061",
    name: "ベーダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ALIEN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return 1 of your opponent's play cost 3 or lower Digimon or Tamers to the top of the deck.",
                "【登場時】【進化時】登場コスト3以下の相手のデジモン/テイマー1体をデッキの上に戻す。",
                "【登場時】【進化時】將對方1隻登場消耗值3以下的數碼寶貝/馴獸師放回卡組上面。",
                "【登场时】【进化时】将对方1只登场费用不高于3的数码宝贝/驯兽师放回到其卡组最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_cheap_to_deck_top(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_cheap_to_deck_top(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attacking_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_CHEAP: CardDef = CardDef {
        number: "T-OC",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Optamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_PRICY: CardDef = CardDef {
        number: "T-OP",
        name: "Pricymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Sourcefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] via a hard play: the cost-3 Digimon is returned to the deck TOP; the cost-7 one is
    // not an eligible target.
    #[test]
    fn on_play_returns_cheap_opponent_to_deck_top() {
        let reg = Registry::new(vec![&CARD, &OPP_CHEAP, &OPP_PRICY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-061".into()];
        g.players[1].battle.push(inst(10, &["T-OC"])); // cost 3 — eligible
        g.players[1].battle.push(inst(11, &["T-OP"])); // cost 7 — not eligible
        g.players[1].deck = vec!["T-OP".into()]; // some deck so "top of deck" is observable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the cost-3 Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 Digimon left the battle area"
        );
        // Deck stores the top at the END of the Vec; the returned card is now the deck top.
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OC"),
            "the returned card is on TOP of the deck (M8 top: true)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-7 Digimon stayed"
        );
    }

    // Also targets Tamers.
    #[test]
    fn on_play_can_return_a_cheap_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-061".into()];
        g.players[1].battle.push(inst(10, &["T-OT"])); // a cost-2 Tamer
        g.players[1].deck = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cheap Tamer left the battle area"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OT"),
            "the Tamer is on top of the deck"
        );
    }

    // Inherited [When Attacking][OPT]: attacking De-Digivolves 1 opponent Digimon by 1 (its stack
    // top peels off; a single-card stack is unaffected).
    #[test]
    fn inherited_attacking_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Vademon buried under a Lv.4 top (the inherited box is live); its own top attacks.
        g.players[0].battle.push(inst(1, &["BT24-061", "T-SRC4"]));
        // A 2-card opponent stack to De-Digivolve. §16-12: the TOP must be Lv.4+ (a Lv.3-or-lower
        // top can't be de-digivolved), so a Lv.4 face (T-SRC4) over a Lv.3 digivolution card.
        g.players[1].battle.push(inst(10, &["T-OC", "T-SRC4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survived");
        assert_eq!(
            opp.stack().len(),
            1,
            "the opponent's Digimon lost 1 digivolution card (De-Digivolve 1)"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Vademon returns the cheap opponent Digimon to the deck top.
    #[test]
    fn when_digivolving_returns_cheap_opponent_to_deck_top() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_CHEAP, &OPP_PRICY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT24-061".into()];
        g.players[1].battle.push(inst(10, &["T-OC"]));
        g.players[1].battle.push(inst(11, &["T-OP"]));
        g.players[1].deck = vec!["T-OP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the cost-3 Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OC"),
            "the returned card is on TOP of the deck (M8 top: true)"
        );
    }
}
