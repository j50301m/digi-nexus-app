//! ST17-02 Terriermon（テリアモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve][Gummymon]: Cost 0
//!         [Main][Once Per Turn] You may play 1 green Tamer card or 1 level 3 Digimon card with
//!           [Lopmon] in its name from your hand with the play cost reduced by 2.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::st17_02 as query;
use crate::cards::prelude::*;

// "You may play 1 green Tamer OR 1 level-3 [Lopmon] Digimon" — mixed card-type, so the
// pick needs a prompt precise enough to show both candidates are valid targets.
use crate::decision::prompt::catalog::st17_02::PLAY_GATE;
use crate::decision::prompt::catalog::st17_02::PLAY_PICK;

fn main_play_reduced(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "1 green Tamer card OR 1 level-3 Digimon with [Lopmon] in its name" from hand.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                (d.printed_card_type() == CardType::Tamer
                    && d.printed_colors().contains(&Color::Green))
                    || (d.printed_card_type() == CardType::Digimon
                        && d.printed_level().equal_to(3)
                        && query::NAME_CONTAINS_LOPMON.matches(&d))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let pick = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?; // mandatory after gate
        let Some((index, _)) = pick.first().and_then(|&j| cands.get(j).cloned()) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            payment: Payment::PrintedCost { discount: 2 }, // "with the play cost reduced by 2"
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-02",
    name: "テリアモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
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
            // The printed [Special Digivolution Condition] is a bare bracketed name: it states
            // NO colour and NO level, so this line carries neither. A level gate
            // here would be the pool talking, not the card — every [Gummymon] happens to be a
            // Lv.2 today, and that is a dated fact, not a rule.
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("グミモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】［ターンに1回］",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] You may play 1 green Tamer card or 1 level 3 Digimon card with [Lopmon] in its name from your hand with the play cost reduced by 2.",
            "【メイン】［ターンに1回］自分の手札から、緑のテイマーカードか名称に「ロップモン」を含むLv.3のデジモンカード1枚を支払う登場コスト-2で登場できる。",
            "【主要】［每回合1次］從我方手牌中，1張綠色馴獸師卡或名稱包含「黑大耳獸」Lv.3的數碼寶貝卡耗費登場消耗值-2即可登場。",
            "【主要】[每回合1次]可以从我方的手牌中，以需支付的登场费用-2登场1张绿色驯兽师卡牌或名称中包含“垂耳兔兽”的Lv.3数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| main_play_reduced(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOPMON: CardDef = CardDef {
        number: "ST17-03",
        name: "ロップモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HENRY: CardDef = CardDef {
        number: "ST17-10",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_plays_lopmon_from_hand_with_cost_reduced_by_2() {
        let reg = Registry::new(vec![&CARD, &LOPMON, &HENRY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100; // played instances get fresh iids (≠ the manual iid 1)
        g.players[0].battle.push(stack_of(1, &["ST17-02"]));
        g.players[0].hand = vec!["ST17-03".into()]; // a level-3 [Lopmon] (cost 3)
        let mut e = Engine::new(g, &reg);
        // Gate: "you may play?" → yes, then pick the single candidate (index 0).
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Lopmon entered the field; cost 3 − 2 = 1 paid (memory 5 → 4 on p0's side).
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-03"))
        );
        assert_eq!(e.committed().memory, 4, "cost 3 reduced by 2 → paid 1");
    }

    #[test]
    fn inherited_plus_1000_dp_only_while_suspended() {
        let reg = Registry::new(vec![&CARD, &LOPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Lopmon (top) over a Terriermon (inherited egg-line) → Terriermon's inherited buff applies.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST17-02", "ST17-03"]));
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_dp_zero_boundary(e.committed(), &reg, 1, 1000);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            1000,
            "unsuspended → no inherited bonus"
        );
        let mut g2 = e.committed().clone();
        g2.players[0].battle[0].suspended = true;
        let e2 = Engine::new(g2, &reg);
        crate::persistent_test_support::assert_dp_zero_boundary(e2.committed(), &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 1),
            2000,
            "suspended → +1000 inherited"
        );
    }
}
