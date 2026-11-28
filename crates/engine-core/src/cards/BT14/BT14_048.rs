//! BT14-048 Leomon（レオモン） — Digimon / Green / Lv.4 / DP 4000 / play 5 / digivolve Green 2 from Lv.3
//!   / Champion / Vaccine
//! Traits: Beastkin
//! [Effect]
//!   [When Attacking] If attacked a Digimon with higher DP than this Digimon, this Digimon may
//!     digivolve into 1 level 6 Digimon card with [Leomon] in its name in your hand for a
//!     digivolution cost of 6, ignoring its digivolution requirements.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Leomon] in its name, it gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q2417, Q2418.

use crate::card_query::catalog::bt14_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_048::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt14_048::DIGIVOLVE_PICK;

/// "a Digimon card with [Leomon] in its name" of level 6.
fn level6_leomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && query::NAME_CONTAINS_LEOMON.matches(&d)
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Digimon(target),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // only when attacking a Digimon
    };
    let target = target.clone();
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "attacked a Digimon with higher DP than this Digimon" — Q2417/2418: the DECLARED target, at the
    // [When Attacking] point (effective DP, before any block).
    if ctx.dp(&target) <= ctx.dp(&me) {
        return Ok(Outcome::Nothing);
    }
    // The optional "may digivolve into a level 6 [Leomon] in your hand". §15-7-2: no eligible hand
    // card ⇒ no offer.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt14_048::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &level6_leomon,
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|card| (i, card)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "for a digivolution cost of 6, ignoring its digivolution requirements" — `Op::EffectDigivolveFromHand`
        // (fixed cost, reqs ignored).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(6),
            requirements: crate::effect_evolution::catalog::bt14_048::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Your Turn]` +2000 DP while the carrier's name contains [Leomon].
fn inherited_leomon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_LEOMON))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-048",
    name: "レオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If attacked a Digimon with higher DP than this Digimon, this Digimon may digivolve into 1 level 6 Digimon card with [Leomon] in its name in your hand for a digivolution cost of 6, ignoring its digivolution requirements.",
            "【アタック時】このデジモンよりDPの高いデジモンにアタックしていたなら、このデジモンを手札の名称に「レオモン」を含むLv.6のデジモンカード1枚に進化条件を無視して、進化コスト6で進化できる。",
            "【攻擊時】若攻擊DP值比此數碼寶貝高的數碼寶貝，此數碼寶貝可無視進化條件，耗費進化消耗值6進化成手牌中1張名稱包含「獅子獸」Lv.6的數碼寶貝卡。",
            "【攻击时】若攻击DP高于此数码宝贝DP的数码宝贝，则可以无视进化条件，支付6费用将此数码宝贝进化成手牌中1张名称中包含“狮子兽”的Lv.6数码宝贝卡牌。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_leomon_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SABER: CardDef = CardDef {
        number: "T-SABER",
        name: "サーベルレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BFOE",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SFOE",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking] a HIGHER-DP Digimon: digivolve Leomon → Lv.6 [Leomon] from hand for cost 6.
    #[test]
    fn attacking_higher_dp_digivolves_into_lv6_leomon() {
        let reg = Registry::new(vec![&CARD, &SABER, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-048"], false)); // 4000 attacker
        g.players[0].hand = vec!["T-SABER".into()];
        g.players[0].deck = vec!["T-SABER".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-BFOE"], true)); // 7000 (higher), suspended → attackable
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-SABER"),
            "digivolved into the Lv.6 Leomon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 6,
            "paid the fixed cost 6"
        );
    }

    // Attacking a LOWER-or-equal-DP Digimon: the condition fails, no digivolve offered.
    #[test]
    fn attacking_lower_dp_does_not_qualify() {
        let reg = Registry::new(vec![&CARD, &SABER, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-048"], false)); // 4000
        g.players[0].hand = vec!["T-SABER".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"], true)); // 2000 (lower)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Leomon may have died in the battle; assert it did NOT digivolve into SaberLeomon.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SABER")),
            "no digivolve (target DP not higher)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SABER"),
            "the Lv.6 Leomon stayed in hand"
        );
    }

    // inherited [Your Turn] +2000 while the top's name contains [Leomon].
    #[test]
    fn inherited_leomon_plus_2000() {
        let reg = Registry::new(vec![&CARD, &SABER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(inst(1, &["BT14-048", "T-SABER"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            15000,
            "13000 + 2000 (top name has Leomon)"
        );
    }
}
