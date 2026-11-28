//! BT15-067 Ouryumon（オウリュウモン） — Digimon / Black·Green / Lv.6 / DP 12000 / play 12 /
//!   digivolve Black 4 from Lv.5, Green 4 from Lv.5 / Mega / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[X Antibody]/[DigiPolice] trait: Cost 4
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] If a Tamer card with the [DigiPolice] trait is in this Digimon's digivolution
//!     cards, return 1 of your opponent's suspended Digimon or Tamers to the bottom of the deck.
//!   [All Turns][Once Per Turn] When this Digimon becomes suspended, you may play 1 Digimon card with
//!     the [Beast Dragon] or [DigiPolice] trait and 5000 DP or less from your hand without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: two single-colour OR lines (Black/Green Lv.5 cost 4) PLUS the special line
//!   `[Digivolve] Lv.5 w/[X Antibody]/[DigiPolice] trait: Cost 4` (an OR of traits = two lines).
//!
//! - `[X Antibody]` canonical trait = `"X-Antibody"` (hyphen).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_067::PLAY_GATE;
use crate::decision::prompt::catalog::bt15_067::RETURN_PICK;

/// Whether a [DigiPolice]-trait Tamer card sits among instance `iid`'s digivolution cards (whole stack).
fn digipolice_tamer_in_stack(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    // The whole stack: the digivolution cards by their print, and the TOP as the board reads it
    // now.
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt15_067::TRAIT_EXACT_1.matches(&d)
    }) || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_tamer() && crate::card_query::catalog::bt15_067::TRAIT_EXACT_1.matches(&d)
    })
}

/// "a Digimon card with the [Beast Dragon] or [DigiPolice] trait and 5000 DP or less".
fn beast_dragon_or_police_le5000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt15_067::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt15_067::TRAIT_EXACT_1.matches(&d))
        && d.is_dp_at_most(5000)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !digipolice_tamer_in_stack(ctx, me) {
        return Ok(Outcome::Nothing); // gated on a [DigiPolice] Tamer in the digivolution cards
    }
    // "1 of your opponent's SUSPENDED Digimon or Tamers" — build the OR-pool over the opponent's
    // battle area (Tamers aren't `Filter::opponent_digimon` targets); only suspended tops.
    let opp = 1 - ctx.controller;
    let mut options: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let is_target = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if is_target && inst.suspended() {
                options.push(inst.iid());
            }
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(options, 1, 1, &RETURN_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target.clone(),
            top: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns][OPT]` `When::WhenSuspended` (self): on becoming suspended, may free-play a
/// [Beast Dragon]/[DigiPolice] ≤5000-DP Digimon from hand.
fn on_suspended_play(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // self-trigger only
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        beast_dragon_or_police_le5000,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-067",
    name: "オウリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.5 w/[X Antibody] OR [DigiPolice] trait, cost 4.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["X抗体"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If a Tamer card with the [DigiPolice] trait is in this Digimon's digivolution cards, return 1 of your opponent's suspended Digimon or Tamers to the bottom of the deck.",
                "【進化時】このデジモンの進化元に特徴に「デジ対」を持つテイマーカードがあるなら、レスト状態の相手のデジモン/テイマー1体をデッキの下に戻す。",
                "【進化時】若此數碼寶貝的進化元中有擁有「數對」特徵的馴獸師卡，將對方1隻休息狀態的數碼寶貝/馴獸師放回卡組下面。",
                "【进化时】若此数码宝贝的进化源中存在拥有“数码部队”特征的驯兽师卡牌，则将对方1只处于休息状态的数码宝贝/驯兽师放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon becomes suspended, you may play 1 Digimon card with the [Beast Dragon] or [DigiPolice] trait and 5000 DP or less from your hand without paying the cost.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、自分の手札から、特徴に「獣竜型」/「デジ対」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方手牌中，1張擁有「獸龍型」/「數對」特徵DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张拥有“兽龙型”/“数码部队”特征且DP不高于5000的数码宝贝卡牌。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_suspended_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static POLICE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Policemon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static OPP_SUSP: CardDef = CardDef {
        number: "T-OS",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BD_SMALL: CardDef = CardDef {
        number: "T-BD",
        name: "Beastling",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] with a [DigiPolice] Tamer under it → return the opponent's suspended Digimon
    // to the deck bottom.
    #[test]
    fn digivolving_returns_suspended_opponent_with_police_tamer() {
        let reg = Registry::new(vec![&CARD, &POLICE_TAMER, &LV5, &OPP_SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        // Source = a Lv.5 [DigiPolice] over a [DigiPolice] Tamer.
        g.players[0].battle.push(inst(1, &["T-PT", "T-LV5"], false));
        g.players[0].hand = vec!["BT15-067".into()];
        g.players[0].deck = vec!["T-OS".into()]; // §8-1-3 draw source
        g.players[1].battle.push(inst(10, &["T-OS"], true)); // suspended opponent
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("DigiPolice"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent left the field"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "it went to the bottom of the deck"
        );
    }

    // [When Digivolving] WITHOUT a [DigiPolice] Tamer → no return.
    #[test]
    fn digivolving_no_police_tamer_no_return() {
        static LV5_PLAIN: CardDef = CardDef {
            number: "T-LV5P",
            name: "Plain5",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5_PLAIN, &OPP_SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV5P"], false)); // no Tamer under it
        g.players[0].hand = vec!["BT15-067".into()];
        g.players[0].deck = vec!["T-OS".into()];
        g.players[1].battle.push(inst(10, &["T-OS"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [DigiPolice] Tamer → opponent stays"
        );
    }

    // [All Turns][OPT] When this becomes suspended → may free-play a Beast Dragon/DigiPolice ≤5000 DP.
    #[test]
    fn on_suspended_plays_small_beast_dragon() {
        // A driver on p1's side that suspends p0's iid 1 (the carrier) — fires the self-trigger.
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BD_SMALL, &DRIVER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — an opp effect suspends our Ouryumon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-067"], false));
        g.players[0].hand = vec!["T-BD".into()];
        g.players[1].battle.push(inst(2, &["T-DRV"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BD")),
            "the ≤5000-DP Beast Dragon was played for free when Ouryumon became suspended"
        );
    }

    #[test]
    fn blocker_and_digivolve_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }
}
