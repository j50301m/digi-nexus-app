//! BT8-049 Namakemon（ナマケモン） — Green Digimon, Lv.4, DP 3000, play cost 4, Champion, [Puppet], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [Main] You may suspend this Digimon to reveal the top 3 cards of your deck. Add 1 green
//!         Digimon card among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7, §15-7-2, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_049::MAIN_GATE;

/// "1 green Digimon card" — a Digimon whose printed colours include green.
fn green_digimon(c: &impl CardFacts) -> bool {
    c.is_digimon_card() && c.printed_colors().contains(&Color::Green)
}

const MAIN_ABILITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the cost is "suspend THIS Digimon" — unavailable if it is already suspended.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-4: "You may suspend this Digimon to …" — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: reveal and pick only once the suspend really happened.
            Ok(Outcome::reveal(
                ctx.controller,
                3,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let revealed = ctx.revealed(&batch);
                    let chosen = pick_one_revealed(ctx, &revealed, green_digimon)?;
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                        rest: RevealRemainder::DeckBottom,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-049",
    name: "ナマケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[EffectText {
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
            "[Main] You may suspend this Digimon to reveal the top 3 cards of your deck. Add 1 green Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【メイン】このデジモンをレストさせることで、デッキの上から3枚オープンする。その中の緑のデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【主要】使此數碼寶貝休息，並從卡組最上面翻開3張卡片。將其中1張綠色的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【主要】可将此数码宝贝转换为休息状态，并翻开我方卡组最上方的3张卡牌。将其中的1张绿色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
            // performed — an already-suspended or suspend-locked source cannot pay.
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                })
            })),
            stages: &MAIN_ABILITY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_DIGI: CardDef = CardDef {
        number: "T-GD",
        name: "Greendigi",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_OPTION: CardDef = CardDef {
        number: "T-GO",
        name: "Greenopt",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RD",
        name: "Reddigi",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Namakemon on the field, unsuspended.
        g.players[0].battle.push(inst(1, &["BT8-049"], false));
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // [Main]: activate → suspend Namakemon, reveal 3, add the 1 green Digimon; rest to deck bottom.
    // A green OPTION among the revealed is NOT addable (the filter is "green DIGIMON").
    #[test]
    fn suspends_self_then_adds_green_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI, &GREEN_OPTION, &RED_DIGI]);
        // Top 3 = GREEN_DIGI (offset 0), GREEN_OPTION (1), RED_DIGI (2). Only offset 0 is addable.
        let g = game_with_deck(&["T-GD", "T-GO", "T-RD"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::AwaitDecision);
        // Accept the gate, then the forced add of the only green Digimon (offset 0).
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Namakemon suspended (cost)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GD"),
            "green Digimon added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GO"),
            "the green Option is NOT addable"
        );
        // The non-added revealed cards went to the deck bottom.
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "2 of 3 revealed returned to the deck bottom"
        );
    }

    // No green Digimon among the 3 → the suspend still pays and nothing is added.
    #[test]
    fn no_green_digimon_still_suspends() {
        let reg = Registry::new(vec![&CARD, &RED_DIGI]);
        let g = game_with_deck(&["T-RD", "T-RD", "T-RD"]);
        let mut e = Engine::new(g, &reg);
        // No candidate → the gate is the only question; the Main then resolves.
        assert_eq!(
            act_with_reveal_order(&mut e, Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Bool(true)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "suspended (cost paid)"
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-RD"),
            "nothing added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "all 3 returned to the deck bottom"
        );
    }

    // §15-7-4: declining the gate suspends nothing and reveals nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI, &GREEN_OPTION, &RED_DIGI]);
        let g = game_with_deck(&["T-GD", "T-GO", "T-RD"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Namakemon stayed unsuspended"
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-GD"),
            "nothing was added to hand"
        );
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
    }

    // The [Main] is NOT offered while Namakemon is already suspended (its suspend is the cost).
    #[test]
    fn main_not_offered_when_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI]);
        let mut g = game_with_deck(&["T-GD", "T-GD", "T-GD"]);
        g.players[0]
            .battle
            .iter_mut()
            .for_each(|i| i.suspended = true); // already suspended
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspended Namakemon can't pay its own suspend cost → no [Main]: {legal:?}"
        );
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI]);
        let mut g = game_with_deck(&["T-GD", "T-GD", "T-GD"]);
        g.players[0].battle.iter_mut().for_each(|i| {
            i.buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Suspend),
                crate::DurationData::ThisTurn,
            ))
        });
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Namakemon cannot declare the [Main]: {legal:?}"
        );
    }
}
