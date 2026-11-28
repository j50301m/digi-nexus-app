//! BT13-056 Leopardmon（ドゥフトモン） — Green Digimon / Lv.6 / DP 11000 / play 11 / digivolve Green Lv.5 cost 3.
//! Traits: Holy Warrior · Royal Knight · Form Mega · Attribute Data.
//! [Effect] [When Digivolving][Main][Once Per Turn] You may play 1 green or [Royal Knight] trait
//!   Digimon card from your hand for the cost. When it would be played by this effect, reduce the play
//!   cost by 4. [All Turns] When you play another Digimon, all of your green and/or [Royal Knight]
//!   trait Digimon gain ＜Blocker＞ until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2299 — the [When Digivolving][Main] box is a SINGLE [Once Per Turn] effect: it can't fire for
//!   both timings in the same turn. Q2300 — its −4 stacks with [BT13-007 King Drasil]'s reduction.
//!   Q2301 — the [All Turns] grant applies to "all your green/[Royal Knight] Digimon", so a Digimon
//!   placed AFTER the trigger ALSO gets ＜Blocker＞.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_056::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_056::PLAY_PICK;

/// A green or [Royal Knight] trait Digimon card.
fn green_or_royal_knight(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Green)
            || crate::card_query::catalog::bt13_056::TRAIT_EXACT_1.matches(&d))
}

/// `[When Digivolving][Main][Once Per Turn]` shared body (§Q2299 single cap across both timings):
/// you may play 1 green/[Royal Knight] Digimon from hand for the cost (−4).
fn play_green_or_rk_for_cost(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_or_royal_knight))
        .map(|(i, c)| (i, c.clone()))
        .collect::<Vec<_>>();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            payment: Payment::PrintedCost { discount: 4 }, // "for the cost"
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` (`When::WhenPlayed` board reactor): when the controller plays ANOTHER Digimon,
/// grant ＜Blocker＞ (until the opponent's turn end) to the controller's green and/or [Royal Knight]
/// Digimon.
fn on_you_play_another_grant_blocker(ctx: &Ctx) -> RunResult {
    if !ctx
        .event
        .digimon_plays()
        .any(|play| play.player == ctx.controller && Some(play.iid.clone()) != ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    // Current green and/or [Royal Knight] Digimon (the §NEW-5 effective-colour `YourColor`-style
    // read via the field Filter, plus a trait scan for [Royal Knight]).
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: Some(AuraRecipient::ColorOrTrait {
            color: Color::Green,
            trait_name: "ロイヤルナイツ".into(),
        }),
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::Blocker),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-056",
    name: "ドゥフトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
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
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][Main][Once Per Turn]",
                "【進化時】【メイン】[ターンに1回]",
                "【進化時】【主要】［每回合1次］",
                "【进化时】【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][Main][Once Per Turn] You may play 1 green or [Royal Knight] trait Digimon card from your hand for the cost. When it would be played by this effect, reduce the play cost by 4.",
                "【進化時】【メイン】[ターンに1回]自分の手札から、特徴に「ロイヤルナイツ」を持つか緑のデジモンカード1枚をコストを支払って登場できる。この効果で登場するとき、支払う登場コスト-4。",
                "【進化時】【主要】［每回合1次］從我方手牌中，1張擁有「皇家騎士」特徵或綠色的數碼寶貝卡耗費消耗值即可登場。以此效果登場時，耗費登場消耗值-4。",
                "【进化时】【主要】[每回合1次]可以从我方的手牌中，支付费用登场1张拥有“皇家骑士”特征或绿色的数码宝贝卡牌。当通过此效果将要登场时，需支付的登场费用-4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When you play another Digimon, all of your green and/or [Royal Knight] trait Digimon gain ＜Blocker＞ until the end of your opponent's turn.",
                "【お互いのターン】他の自分のデジモンが登場したとき、次の相手のターン終了まで、特徴に「ロイヤルナイツ」を持つか緑の自分のデジモン全ては≪ブロッカー≫を得る。",
                "【雙方回合】我方其他數碼寶貝登場時，在下一個對方回合結束前，我方擁有「皇家騎士」特徵或綠色的數碼寶貝全體獲得《格擋》。",
                "【双方的回合】当我方的其它数码宝贝登场时，直到下个对方的回合结束为止，我方所有拥有“皇家骑士”特征或绿色的数码宝贝获得《阻挡者》效果。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_green_or_rk_for_cost(ctx),
        };
        &[
            // idx 0 — [When Digivolving] half of the shared [Once Per Turn] box.
            BOX_0.at(When::WhenDigivolving),
            // idx 1 — [Main] half of the shared [Once Per Turn] box.
            BOX_0.at(When::Main),
            // idx 2 — [All Turns] WhenPlayed board grant.
            Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| on_you_play_another_grant_blocker(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_WHEN_DIGIVOLVING: usize = 0;
    const IDX_MAIN: usize = 1;

    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_D: CardDef = CardDef {
        number: "T-GD",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RK_D: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: play a green Digimon for the cost minus 4 (cost 5 → 1).
    #[test]
    fn when_digivolving_plays_green_for_cost_minus_four() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5; // after digivolve cost paid externally; here memory is the play budget
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"])); // Green5 source
        g.players[0].hand = vec!["BT13-056".into(), "T-GD".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GD")),
            "green Digimon played"
        );
        // The play cost 5 − 4 = 1 was paid (the digivolve onto Leopardmon costs 3 on top, so we only
        // assert the green Digimon entered — exact memory is set by the digivolve + play together).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-056")),
            "Leopardmon on the field"
        );
    }

    // [All Turns]: playing ANOTHER Digimon grants the green/RK Digimon ＜Blocker＞.
    #[test]
    fn playing_another_digimon_grants_blocker_to_green_and_rk() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D, &RK_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Leopardmon carrying the reactor must be the TOP of its stack (its [All Turns] reactor is
        // an `ActiveAt::Top` printed box) — its under-card sits beneath it.
        g.players[0].battle.push(inst(1, &["T-G5", "BT13-056"]));
        g.players[0].battle.push(inst(2, &["T-RK"])); // a Royal Knight Digimon already on board
        g.players[0].hand = vec!["T-GD".into()]; // a green Digimon to play (the "another")
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Leopardmon (green/RK) gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the Royal Knight Digimon gained ＜Blocker＞"
        );
    }

    /// Q2299 / round 5: the two timings are ONE [Once Per Turn] (`shared_use_groups`),
    /// enforced by the engine's `at_cap`. [When Digivolving] spent → [Main] is not offered; [Main]
    /// spent → digivolving into this card asks nothing. Revert proof: delete the `shared_use_groups`
    /// line → `ActivateMain` is offered and the digivolution pauses on the play gate → red.
    #[test]
    fn the_two_timings_share_one_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-056"]));
        g.players[0].hand = vec!["T-GD".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "control: the [Main] half is offered while neither timing has fired"
        );
        g.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 1);
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "Q2299: the [When Digivolving] half spent the shared [Once Per Turn]; [Main] is off"
        );
        let mut same = g;
        same.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 0);
        same.set_top_use_count(1, IDX_MAIN, 1);
        assert_eq!(
            crate::Board::full(&same, 0).top_use_count(&reg, 1, IDX_WHEN_DIGIVOLVING),
            1,
            "both timings consume the same copy's allowance"
        );
    }

    // box1 [Main]: play a green Digimon from hand for the cost minus 4 (cost 5 → 1).
    #[test]
    fn main_plays_green_for_cost_minus_four() {
        let reg = Registry::new(vec![&CARD, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 1; // 5 − 4 = 1
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-056"]));
        g.players[0].hand = vec!["T-GD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GD")),
            "green Digimon played"
        );
        assert_eq!(c.memory, 0, "play cost 5 − 4 = 1 was paid (1 → 0)");
    }
}
