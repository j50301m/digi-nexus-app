//! EX6-013 Xiquemon（シーチューモン） — Digimon / Blue / Lv.4 / DP 4000 / play cost 4 / Champion / Vaccine / [Avian].
//!   (Rule) Trait: Has [Aquatic] type.
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect] [On Play] ＜Draw 1＞. If played from digivolution cards, gain 1 memory.
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: Q3708 — when played FROM digivolution cards, BOTH ＜Draw 1＞ AND "gain 1 memory" activate.

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(play) = ctx.event.digimon_plays().find(|play| play.iid == me) else {
        return Ok(Outcome::Nothing);
    };
    let from_digivolution = play.from_digivolution();
    // Clause 1 (always): ＜Draw 1＞.
    let mut ops = vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }];
    // Clause 2 (only "when played from digivolution cards", Q3708 — both fire).
    if from_digivolution {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-013",
    name: "シーチューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    rule_traits: &["水棲型"],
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
            "[On Play] ＜Draw 1＞. If played from digivolution cards, gain 1 memory.",
            "【登場時】≪1ドロー≫。進化元から登場していたなら、メモリー+1。",
            "【登場時】《1抽》。若從進化元中登場，記憶體+1。",
            "【登场时】《抽1张卡》。若从进化源中登场，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A host whose [Main] plays the under-card (Xiquemon) out as a fresh Digimon (from-under play).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(1),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Hard play from hand: ＜Draw 1＞ only — NO extra memory (not from digivolution cards).
    #[test]
    fn hard_play_draws_one_no_memory() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-013".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ (hand had 0 after play, +1 draw)"
        );
        assert_eq!(c.players[0].deck.len(), 3, "one card drawn");
        // Play cost 4 was paid → memory fell by 4; no +1 memory clause on a hard play.
        assert_eq!(
            c.memory,
            mem_before - 4,
            "only the play cost moved memory (no +1 gain)"
        );
    }

    // Played FROM digivolution cards: ＜Draw 1＞ AND +1 memory (Q3708 — both fire).
    #[test]
    fn from_digivolution_draws_one_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILL, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1: HOST on top, Xiquemon at stack_index 0 (a digivolution card).
        g.players[0].battle.push(inst(1, &["EX6-013", "T-HOST"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-013")),
            "Xiquemon entered as a fresh Digimon (played from digivolution cards)"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞ fired");
        assert_eq!(
            c.memory,
            mem_before + 1,
            "+1 memory (free play, so only the +1 gain moved memory)"
        );
    }

    // Inherited ＜Jamming＞ grants to the host while Xiquemon is buried (all turns).
    #[test]
    fn inherited_jamming_grants_to_host() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX6-013", "T-HOST"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
        assert_eq!(CARD.rule_traits, ["水棲型"], "(Rule) Trait [Aquatic]");
    }
}
