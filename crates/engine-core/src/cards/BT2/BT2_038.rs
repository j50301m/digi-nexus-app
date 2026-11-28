//! BT2-038 RizeGreymon（ライズグレイモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] You may play 1 yellow Tamer card from your hand without paying its
//!         memory cost. Any [On Play] effects on the Tamer played with this effect don't activate.
//! Inherited: [Your Turn] While you have 3 or more yellow Tamers in play, this Digimon gains
//!            ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_038::PLAY_GATE;
use crate::decision::prompt::catalog::bt2_038::PLAY_PICK;

fn when_digivolving_play_tamer(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidates = yellow Tamer cards in the controller's hand (positions in the hand vec).
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer
                    && d.printed_colors().contains(&Color::Yellow)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some(&j) = chosen.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_idx) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: false, // "Any [On Play] effects … don't activate."
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// [Your Turn] ＜Security Attack +1＞ while you have ≥3 yellow Tamers in play.
fn security_attack_with_three_yellow_tamers_condition(pctx: &PersistentCtx) -> bool {
    let n = pctx
        .game
        .battle(pctx.controller)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .count();
    n >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT2-038",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may play 1 yellow Tamer card from your hand without paying its memory cost. Any [On Play] effects on the Tamer played with this effect don't activate.",
            "【進化時】自分の手札から、黄のテイマーカード1枚をコストを支払わずに登場できる。この効果で登場したテイマーの【登場時】効果は発揮しない。",
            "【進化時】從我方手牌中，使1張黃色馴獸師卡不需耗費消耗值即可登場。以此效果登場的馴獸師不會發揮【登場時】效果。",
            "【进化时】可以从我方的手牌中不支付费用登场1张黄色驯兽师卡牌，通过此效果登场的驯兽师不发动【登场时】效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_tamer(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: security_attack_with_three_yellow_tamers_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Yellowfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A yellow Tamer with an [On Play] that gains memory — must NOT fire when played by this effect.
    fn tamer_on_play(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 3,
            },
        ]))
    }
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| tamer_on_play(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // A plain yellow Tamer (no [On Play]) for the persistent test.
    static YTAMER_PLAIN: CardDef = CardDef {
        number: "T-YTP",
        name: "Plain Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve SRC4 → RizeGreymon, accept the gate, play the yellow Tamer free;
    // its [On Play] (gain 3 memory) must NOT activate.
    #[test]
    fn when_digivolving_plays_yellow_tamer_free_without_on_play() {
        let reg = Registry::new(vec![&CARD, &SRC4, &YTAMER, &TOP6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3; // pays cost 3 → 0 after the digivolve
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT2-038".into(), "T-YTMR".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Yes-gate, then pick the sole yellow Tamer.
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YTMR")),
            "the yellow Tamer entered the field"
        );
        assert_eq!(
            c.memory, 0,
            "the Tamer was free AND its [On Play] (+3) did not fire"
        );
    }

    // Inherited [Your Turn] ＜Security Attack +1＞ when ≥3 yellow Tamers are in play (RizeGreymon as
    // a digivolution card under a Lv.6 top, so the inherited box is live).
    #[test]
    fn inherited_security_attack_with_three_yellow_tamers() {
        let reg = Registry::new(vec![&CARD, &YTAMER_PLAIN, &TOP6]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-038", "T-TOP6"])); // carrier
        g.players[0].battle.push(stack_of(2, &["T-YTP"]));
        g.players[0].battle.push(stack_of(3, &["T-YTP"]));
        g.players[0].battle.push(stack_of(4, &["T-YTP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "≥3 yellow Tamers grants ＜Security Attack +1＞"
        );
        // Remove one Tamer → only 2 → no grant.
        g.players[0].battle.pop();
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    static RTAMER_PLAIN: CardDef = CardDef {
        number: "T-RTP",
        name: "Plain Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: the third "yellow Tamer" is counted by its CURRENT colour — a
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) completes the three.
    #[test]
    fn inherited_security_attack_when_the_third_tamer_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &YTAMER_PLAIN, &RTAMER_PLAIN, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-038", "T-TOP6"]));
        g.players[0].battle.push(stack_of(2, &["T-YTP"]));
        g.players[0].battle.push(stack_of(3, &["T-YTP"]));
        let mut third = stack_of(4, &["T-RTP"]); // printed RED
        third.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(third);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the third Tamer is yellow NOW, so the grant is live"
        );
    }
}
