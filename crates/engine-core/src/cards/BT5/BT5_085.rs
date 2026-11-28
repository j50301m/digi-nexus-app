//! BT5-085 Armageddemon（アーマゲモン） — White Digimon, Lv.7, DP 15000, play cost 15, Mega, [Unidentified],
//! Unknown attribute.
//! Digivolve: Black/White Lv.6: Cost 3.
//! Effect: When playing this card from your hand, you may delete 1 of your [Diaboromon] to reduce
//!           this card's play cost by 12.
//!         ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!         [All Turns] The [When Digivolving] effects on level 7 Digimon don't activate.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1354, Q1355, Q5523, Q5520.

use crate::card_query::catalog::bt5_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_085::SAC_DIABOROMON;

fn is_level_7(d: &impl CardFacts) -> bool {
    // The oracle says "level 7 Digimon" = exactly Lv.7 (not "or higher").
    d.is_level(7)
}

// M7: when THIS card would be played from hand, optionally delete a Diaboromon to reduce its cost.
static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SAC_DIABOROMON),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_DIABOROMON))
        },
        read: None,
        prompt: &SAC_DIABOROMON,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(12)),
});

pub static CARD: CardDef = CardDef {
    number: "BT5-085",
    name: "アーマゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // Official "BlackWhite 3 from Lv.6" = a [Black] Lv.6 OR a [White] Lv.6 source (two ALTERNATIVE
    // single-colour lines, per BT3-112's `[red,black]`=OR convention) — NOT one source that must
    // be BOTH (`colors: &[Black, White]` in ONE req means AND).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 3,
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
            colors: &[Color::White],
            level: Some(6),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    properties: &[Property::Rush],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "When playing this card from your hand, you may delete 1 of your [Diaboromon] to reduce this card's play cost by 12.",
            "手札のこのカードを登場させるとき、自分の「ディアボロモン」1体を消滅させることで、支払う登場コストを-12する。",
            "使手牌中這張卡片登場時，消滅1隻我方的「超惡魔獸」，耗費登場消耗值-12。",
            "当从手牌中登场此卡牌时，可消灭我方的1只“超恶魔兽”，并使需支付的登场费用-12。",
        ),
    }],
    effects: &[Effect::staged_hand(
        HandTiming::WouldBePlayed,
        StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_BE_PLAYED_STAGES,
        },
    )],
    persistent: &[
        // "[All Turns] the [When Digivolving] effects on level 7 Digimon don't activate" — YOUR Lv.7.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourInstanceMatching(|d, _| is_level_7(d)),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::WhenDigivolvingEffects)],
            },
        },
        // … and the OPPONENT's Lv.7 (the text is unqualified "level 7 Digimon" = both sides).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|d, _| is_level_7(d)),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::WhenDigivolvingEffects)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIABOROMON: CardDef = CardDef {
        number: "T-DIAB",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.7 with a [When Digivolving] that gains memory — must be SUPPRESSED while Armageddemon is up.
    static OTHER_LV7: CardDef = CardDef {
        number: "T-LV7",
        name: "OtherSeven",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M7: playing Armageddemon, sacrifice a Diaboromon → play cost 15 − 12 = 3.
    #[test]
    fn would_be_played_reduces_cost_by_12() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "T-DIAB"));
        g.players[0].hand = vec!["BT5-085".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision); // the gate yes/no
        // pick the Diaboromon
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DIAB")),
            "the Diaboromon was deleted (the cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT5-085"))
        );
        assert_eq!(crate::memory_from(c, 0), -3, "15 − 12 = 3 paid");
    }

    // box3: while Armageddemon is in play, a Lv.7's [When Digivolving] does NOT fire.
    #[test]
    fn lv7_when_digivolving_suppressed() {
        let reg = Registry::new(vec![&CARD, &OTHER_LV7, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "BT5-085")); // the suppressor
        g.players[0].battle.push(stack_of(2, &["T-LV6"])); // the Lv.6 about to become Lv.7
        g.players[0].hand = vec!["T-LV7".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Digivolve the Lv.6 into the Lv.7 (cost 4) → its [When Digivolving] (+3 memory) is suppressed.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision — the [When Digivolving] never fired"
        );
        let c = e.committed();
        // memory: before − 4 (digivolve cost) only; the +3 was suppressed.
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -4,
            "the Lv.7 [When Digivolving] (+3) was suppressed (Q1355) — only the digivolve cost paid"
        );
    }
    #[test]
    fn aura_prevents_opponents_entry_trigger() {
        static BASE: CardDef = CardDef {
            number: "TEST-ENTRY-BASE",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        static ENTRY: CardDef = CardDef {
            number: "TEST-ENTRY-DRAW",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(0),
            digivolve: &[DigivolveReq {
                colors: &[Color::White],
                level: Some(6),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &ENTRY]);
        for source in [true, false] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.next_iid = 30;
            if source {
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
            }
            g.players[1]
                .battle
                .push(Instance::new(2, vec![BASE.number.into()]));
            g.players[1].hand = vec![ENTRY.number.into()];
            for player in &mut g.players {
                player.deck = vec![BASE.number.into(); 5];
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 1,
                    hand_idx: 0,
                    target: 2
                }),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[1].hand.len(),
                1 + if source { 0 } else { 2 }
            );
        }
    }
}
