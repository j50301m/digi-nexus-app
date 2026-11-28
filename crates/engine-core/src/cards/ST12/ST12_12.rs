//! ST12-12 Sistermon Blanc（シスタモン ブラン） — White Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Puppet], Vaccine.
//! Digivolve: (none)
//! Effect: [On Play] By trashing 1 card in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)
//!         [All Turns] While you have a Digimon in play with [Huckmon] in its name or [Royal
//!         Knight] in its traits, this Digimon gains ＜Decoy (Red/Black)＞. (When one of your other
//!         red or black Digimon would be deleted by an opponent's effect, you may delete this
//!         Digimon to prevent that deletion.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_12::TRASH_FOR_DRAW;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_FOR_DRAW),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_FOR_DRAW,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

fn decoy_grant_condition(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        huckmon_or_rk(
            d,
            &crate::card_query::catalog::st12_12::NAME_CONTAINS_1,
            &crate::card_query::catalog::st12_12::TRAIT_EXACT_1,
        )
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST12-12",
    name: "シスタモン ブラン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By trashing 1 card in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札を1枚破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】廢除我方手牌1張，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可丢弃1张我方的手牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: decoy_grant_condition,
            grants: &[Modifier::Keyword(Property::Decoy {
                colors: &[Color::Red, Color::Black],
                traits: &[],
            })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static REDGUY: CardDef = CardDef {
        number: "T-REDGUY",
        name: "Redguymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILLER",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless [Main] "delete 1 of your opponent's Digimon" option — to drive an
    // opponent-effect deletion (no colour requirement so it can always be used).
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A colourless [Main] "delete 1 of YOUR OWN Digimon" — to verify ＜Decoy＞ does NOT trigger on
    // your own effect (§16-18 "by an OPPONENT's effect").
    static SELFKILL: CardDef = CardDef {
        number: "T-SELFKILL",
        name: "SelfKillmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HUCK, &REDGUY, &FILLER, &KILL, &SELFKILL])
    }

    #[test]
    fn optional_on_play_cost_can_be_declined_after_restore() {
        let reg = registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.turn_count = 2;
        game.players[0].hand = vec!["ST12-12".into(), "T-FILLER".into(), "T-FILLER".into()];
        game.players[0].deck = vec!["T-FILLER".into(); 3];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Optional(None)), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 2);
        assert_eq!(game.players[0].deck.len(), 3);
        assert!(game.players[0].trash.is_empty());
        assert_eq!(game.players[0].battle.len(), 1);
    }

    #[test]
    fn on_play_trashes_one_then_draws_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST12-12".into(), "T-FILLER".into(), "T-FILLER".into()];
        g.players[0].deck = vec!["T-FILLER".into(), "T-FILLER".into(), "T-FILLER".into()];
        let mut e = Engine::new(g, &reg);
        // Play Blanc → [On Play] asks which of the 2 remaining hand cards to trash.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        // Net +1 card: 2 left in hand after playing Blanc, −1 trashed, +2 drawn = 3.
        assert_eq!(c.players[0].hand.len(), 3);
        assert_eq!(c.players[0].trash.len(), 1);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    #[test]
    fn decoy_saves_a_red_digimon_from_an_opponents_effect() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT (p1) is acting / it's their effect
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0: Blanc (iid 1, white), a Huckmon (iid 2, supplies the Decoy condition), and the red
        // Digimon to protect (iid 3).
        g.players[0].battle.push(stack_of(1, &["ST12-12"]));
        g.players[0].battle.push(stack_of(2, &["T-HUCK"]));
        g.players[0].battle.push(stack_of(3, &["T-REDGUY"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        // p1 uses the kill option → choose the target (p0's red Digimon, iid 3).
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![3])),
            StepResult::AwaitDecision
        );
        // ＜Decoy＞: p0 (the decoy owner) may delete Blanc (iid 1) to prevent. Choose to.
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 3)); // red Digimon saved
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Blanc deleted as the cost
        assert!(c.players[0].trash.iter().any(|x| x == "ST12-12"));
    }

    #[test]
    fn no_decoy_without_a_huckmon_or_royal_knight() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // No Huckmon / Royal Knight in play → Blanc has no ＜Decoy＞.
        g.players[0].battle.push(stack_of(1, &["ST12-12"]));
        g.players[0].battle.push(stack_of(3, &["T-REDGUY"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Target the red Digimon; with no Decoy active there is no prevention prompt → it dies.
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 3));
    }

    #[test]
    fn decoy_does_not_trigger_on_your_own_effect() {
        // §16-18 "by an OPPONENT's effect": deleting your own red Digimon with your own effect
        // must NOT offer the Decoy — even with Decoy active (a Huckmon in play).
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // p0's own turn / own effect
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST12-12"])); // Blanc (Decoy active via Huckmon)
        g.players[0].battle.push(stack_of(2, &["T-HUCK"]));
        g.players[0].battle.push(stack_of(3, &["T-REDGUY"]));
        g.players[0].hand = vec!["T-SELFKILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Choose to delete your own red Digimon (iid 3) — no Decoy prompt follows; it just dies.
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 3)); // deleted, no Decoy prevention
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // Blanc not sacrificed
    }
}
