//! BT8-036 Ankylomon（アンキロモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Ankylosaur], Free.
//! Digivolve: Yellow/Blue Lv.3: Cost 2.
//! Effect: When you would play this card from your hand, if you have a blue Digimon in play, reduce
//!         the play cost of this card by 1.
//! Inherited: [When Attacking] If you have a blue Digimon in play, 1 of your opponent's Digimon
//!            gets -3000 DP for the turn.
//! Security: (none)
//!
//! - digivolve: "YellowBlue 2 from Lv.3" = a 2-colour card's requirement satisfied by a Lv.3 source
//!   of EITHER colour (§8-1-2-1 OR), encoded as TWO single-colour lines (the ST10-04 convention;
//!   `digivolve_line_ok` ANDs a line's `colors`, so `&[Yellow, Blue]` would wrongly demand a
//!   dual-colour source).
//! - effect[0] (self-play-cost reduction, `CardDef::play_cost_mods`, §7-1-3): "−1 if you have a blue
//!   Digimon in play". A flat reduction whose AMOUNT is conditional — `blue_in_play_reduction`
//!   returns 1 when the controller has ≥1 battle-area FIELD Digimon whose printed colours include
//!   blue, else 0. Read while the card is in hand by `Sim::play_costs`; the engine floors the final
//!   cost at 0. (No mandatory-trigger box, so this is a `play_cost_mods` entry, not a
//!   `When::WouldBePlayed` effect — there is no optional cost to pay.)
//! - inherited box (`When::WhenAttacking`, `ActiveAt::Inherited`, fires when the Digimon carrying
//!   this card attacks): gate on "you have a blue Digimon in play" (the same board read), then a
//!   mandatory 1-target -3000 DP for the turn (`Op::ModifyDp { delta: -3000, ThisTurn }`). The
//!   attacker itself, if blue, satisfies the gate; an empty opponent board ⇒ no candidate ⇒ no-op.

use crate::cards::prelude::*;

/// "a blue Digimon in play" — the CONTROLLER has ≥1 battle-area field Digimon whose printed colours
/// include blue (§2-2; Tamers/Eggs aside — `is_field_digimon` includes a field Digi-Egg).
fn has_blue_digimon(d: &impl CardFacts) -> bool {
    d.has_color(Color::Blue)
}

fn blue_in_play_reduction(c: &PersistentCtx) -> i32 {
    i32::from(controls_field_digimon(
        c.game,
        c.registry,
        c.controller,
        |d| has_blue_digimon(d),
    ))
}

use crate::decision::prompt::catalog::bt8_036::DEBUFF_TARGET;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have a blue Digimon in play" — the gate (the attacker itself, if blue, counts).
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        has_blue_digimon(d)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT8-036",
    name: "アンキロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    // oracle: "YellowBlue 2 from Lv.3" — a Lv.3 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
    ],
    traits: &[crate::TypeTrait::ANKYLOSAUR],
    play_cost_mods: &[PlayCostMod {
        reduction: blue_in_play_reduction,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have a blue Digimon in play, 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【アタック時】青の自分のデジモンがいるとき、このターンの間、相手のデジモン1体をDP-3000。",
            "【攻擊時】場上存在我方藍色數碼寶貝時，在這個回合，對方1隻數碼寶貝的DP值-3000。",
            "【攻击时】当我方的场上存在蓝色数码宝贝时，本回合中，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods: −1 when you have a blue Digimon in play (the digivolve source itself is blue).
    #[test]
    fn play_cost_reduced_by_1_with_blue_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &YELLOW3]);
        // With a blue Digimon: cost 4 − 1 = 3.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3"])); // blue field Digimon
        g.players[0].hand = vec!["BT8-036".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            3,
            "4 − 1 with a blue Digimon"
        );

        // No blue Digimon (only a yellow one): full cost 4.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT8-036".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            4,
            "no blue Digimon → full cost"
        );
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. A
    // printed-yellow Digimon an effect made blue (§2-2 gained colour, Q1728) IS blue — the −1
    // applies. (The printed read answered "yellow" and charged the full 4.)
    #[test]
    fn play_cost_reduced_by_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &YELLOW3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        let mut ally = inst(1, &["T-Y3"]); // printed YELLOW
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        g.players[0].hand = vec!["BT8-036".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            3,
            "the ally is blue NOW ⇒ 4 − 1"
        );
    }

    // Inherited [When Attacking] with a blue Digimon in play: one opponent Digimon drops 3000 DP.
    #[test]
    fn inherited_attacking_debuffs_3000_with_blue() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-036", "T-CARRY"])); // attacker, Ankylomon under it
        g.players[0].battle.push(inst(2, &["T-B3"])); // a blue Digimon in play
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            2000,
            "5000 - 3000"
        );
    }

    // Q1725: the attacker carrying Ankylomon is ITSELF the only blue Digimon → the gate is met.
    #[test]
    fn inherited_attacking_counts_self_when_blue_q1725() {
        // A blue carrier sitting over Ankylomon — the only blue Digimon in play is the attacker itself.
        static BLUE_CARRIER: CardDef = CardDef {
            number: "T-BCAR",
            name: "BlueCarriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-036", "T-BCAR"])); // blue attacker over Ankylomon
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            2000,
            "the blue attacker satisfies 'a blue Digimon in play' (Q1725)"
        );
    }

    // Inherited box without a blue Digimon: the gate fails — no debuff, no pick.
    #[test]
    fn inherited_attacking_does_nothing_without_blue() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-036", "T-CARRY"])); // carrier is yellow, no blue
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle,
            "no blue Digimon → the inherited box is dormant"
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            5000,
            "unchanged"
        );
    }
}
