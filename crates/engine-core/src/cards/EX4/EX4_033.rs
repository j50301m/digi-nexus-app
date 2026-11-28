//! EX4-033 Terriermon Assistant（テリアモン助手） — Digimon / Green / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!          [Beast].
//! Digivolve: Green Lv.2: Cost 0.
//! Effect:
//!   (Rule) Name: Also treated as [Terriermon].
//!   [Your Turn] When an effect suspends this Digimon, 1 of your Digimon gets +4000 DP for the turn.
//! Inherited: [Your Turn] When ＜Alliance＞ suspends one of your Digimon, this Digimon may digivolve
//!     into a 2-color green Digimon card in your hand for the cost. When this Digimon would
//!     digivolve by this effect, reduce the cost by 2.
//! Security: (none)
//!
//! References: Q3478, Q3479.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_033::BUFF_PROMPT;
use crate::decision::prompt::catalog::ex4_033::M1_GATE;
use crate::decision::prompt::catalog::ex4_033::M1_TARGET;

/// `[Your Turn]` reactor: when an effect suspends THIS Digimon, 1 of your Digimon gets +4000 DP.
fn on_self_effect_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me && m.by_effect) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::your_digimon());
    let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &BUFF_PROMPT)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: t,
        delta: 4000,
        duration: Duration::ThisTurn,
    }]))
}

/// The hand digivolve target for the M1 inherited box: a 2-color green Digimon card.
fn two_color_green_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && d.printed_colors().len() == 2
}

/// Inherited M1 `[Your Turn]` (`When::WhenAllianceSuspends`): identical to EX4-032.
fn m1_alliance_suspend_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::AllianceSuspended { owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing); // "one of YOUR Digimon"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        two_color_green_digimon,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&M1_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &M1_TARGET)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex4_033::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-033",
    name: "テリアモン助手",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    also_named: &["テリアモン"],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect suspends this Digimon, 1 of your Digimon gets +4000 DP for the turn.",
                "【自分のターン】このデジモンが効果でレストしたとき、このターンの間、自分のデジモン1体をDP+4000。",
                "【我方回合】此數碼寶貝因效果而休息時，在這個回合，我方1隻數碼寶貝的DP值+4000。",
                "【我方的回合】当此数码宝贝因效果转换为休息状态时，本回合中，我方1只数码宝贝的DP+4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When ＜Alliance＞ suspends one of your Digimon, this Digimon may digivolve into a 2-color green Digimon card in your hand for the cost. When this Digimon would digivolve by this effect, reduce the cost by 2.",
                "【自分のターン】自分のデジモンが≪連携≫の効果でレストしたとき、このデジモンを自分の手札の緑を含む2色のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【我方回合】我方數碼寶貝因《聯手》效果而休息時，此數碼寶貝可以耗費進化消耗值進化成我方手牌中含有綠色的2色數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【我方的回合】当我方数码宝贝因《联协》的效果转换为休息状态时，可以支付进化费用将此数码宝贝进化成手牌中包含绿色的2色数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_effect_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenAllianceSuspends,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| m1_alliance_suspend_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] suspender: suspends a chosen Digimon (an effect-suspend, V3 `by_effect`).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The (Rule) name alias: this card is also treated as [Terriermon].
    // The ＜Alliance＞ integration fixture: an Alliance attacker, a plain ally to suspend, the
    // carrier's Lv.4 top and a 2-color green Lv.5 hand target its printed line accepts.
    static ALLIANCE_ATK: CardDef = CardDef {
        number: "T-AATK",
        name: "Alliancemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Alliance],
        ..CardDef::EMPTY
    };
    static PLAIN_ALLY: CardDef = CardDef {
        number: "T-PALLY",
        name: "Plainallymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN2_LV5: CardDef = CardDef {
        number: "T-G2L5",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_SEC: CardDef = CardDef {
        number: "T-OSEC",
        name: "Oppsecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn] (effect index 1): ＜Alliance＞ suspending an ally lets the CARRIER
    // self-digivolve into a 2-color green hand card at the line cost minus 2.
    #[test]
    fn inherited_alliance_suspend_lets_host_digivolve_discounted() {
        let reg = Registry::new(vec![
            &CARD,
            &ALLIANCE_ATK,
            &PLAIN_ALLY,
            &HOST4,
            &GREEN2_LV5,
            &OPP_SEC,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AATK"])); // the ＜Alliance＞ attacker
        g.players[0].battle.push(inst(2, &["T-PALLY"])); // the ally the Alliance suspends
        g.players[0].battle.push(inst(3, &["EX4-033", "T-HOST4"])); // the carrier wearing the box
        g.players[0].hand = vec!["T-G2L5".into()];
        g.players[0].deck = vec!["T-HOST4".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].security = vec![
            SecCard::down("T-OSEC".into()),
            SecCard::down("T-OSEC".into()),
            SecCard::down("T-OSEC".into()),
        ];
        g.players[1].deck = vec!["T-OSEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![2]), // ＜Alliance＞: suspend the plain ally
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the 2-color green hand card
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-G2L5"),
            "the carrier self-digivolved into the 2-color green Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the ＜Alliance＞ ally was suspended"
        );
        assert_eq!(c.memory, 10 - 2, "line cost 4 reduced by 2");
    }

    #[test]
    fn name_alias_terriermon() {
        assert!(CARD.also_named.contains(&"テリアモン"));
        assert!(crate::test_name_contains(&CARD, "テリアモン"));
    }

    // [Your Turn]: an effect suspends Terriermon Assistant → 1 of your Digimon gets +4000 DP.
    #[test]
    fn effect_suspend_grants_dp() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["EX4-033"]), // Terriermon Assistant
            inst(2, &["T-ALLY"]),  // the +4000 target
            inst(3, &["T-SUS"]),   // the suspender
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        // Both picks (the suspender's target, then the reactor's buff target) offer the same iids
        // (all of p0's Digimon), so distinguish by ORDER: decision 1 = suspend Terriermon Assistant
        // (iid 1), decision 2 = buff the DIFFERENT ally (iid 2) so the +4000 is observable on iid 2.
        let mut suspended_yet = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } if !suspended_yet => {
                    suspended_yet = true;
                    e.answer_choice(Answer::Iids(vec![1])) // suspend Terriermon Assistant
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // buff the ally
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 4000,
            "the ally gained +4000 DP from the effect-suspend reactor"
        );
    }

    // A DECLARATION suspend (attacking) is NOT "an effect" → no +4000.
    #[test]
    fn attack_self_suspend_does_not_grant() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX4-033"]), inst(2, &["T-ALLY"])];
        g.players[1].battle = vec![inst(5, &["T-ALLY"])];
        // suspend the opponent target so it can be attacked without a security detour.
        if let Some(i) = g.players[1].battle.iter_mut().find(|i| i.iid == 5) {
            i.suspended = true;
        }
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            4000,
            "attacking (a declaration suspend, not an effect) must NOT grant +4000"
        );
    }
}
