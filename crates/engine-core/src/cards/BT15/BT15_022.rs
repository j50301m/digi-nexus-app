//! BT15-022 Betamon（ベタモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Amphibian · Form Rookie · Attribute Virus
//! [Effect]
//!   [On Play] If played by an effect, 1 of your opponent's Digimon can't attack until the end of
//!     their turn.
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_022::CANT_ATTACK_PICK;

fn on_played_by_effect(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { iid, .. } = play.receipt();
        if *iid != me {
            return false; // "If [THIS card was] played by an effect"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CANT_ATTACK_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::Restrict {
                iid: target,
                restriction: Restriction::Attack,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-022",
    name: "ベタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-registration-0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] If played by an effect, 1 of your opponent's Digimon can't attack until the end of their turn.",
            "【登場時】効果で登場していたなら、相手のターン終了まで、相手のデジモン1体はアタックできない。",
            "【登場時】若因效果登場，在對方回合結束前，對方1隻數碼寶貝無法攻擊。",
            "【登场时】若是通过效果登场，则直到对方的回合结束为止，对方的1只数码宝贝无法进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_played_by_effect(ctx),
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An Option whose [Main] plays hand[0] from the hand by an effect (free).
    fn effect_play(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }
    static PLAYER_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Playoption",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| effect_play(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Hard play (PlayFromHand) is NOT "played by an effect" → no can't-attack.
    #[test]
    fn hard_play_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-022".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "hard play asks for no target");
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 20).unwrap();
        assert!(
            !opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Attack))),
            "no restriction on a hard play"
        );
    }

    // Played by an effect → 1 opp Digimon can't attack until end of their turn.
    #[test]
    fn effect_play_restricts_opponent_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &PLAYER_OPT, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // A Blue Digimon in play satisfies the §4-22 colour requirement for using the Blue Option.
        g.players[0].battle.push(inst(1, &["T-CAR"]));
        // hand[0] = Betamon (the card the Option plays by effect); the Option is used from hand.
        g.players[0].hand = vec!["BT15-022".into(), "T-POPT".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp on field");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Attack))),
            "the effect-played Betamon restricted the opponent"
        );
    }

    // inherited ＜Jamming＞ on the buried card.
    #[test]
    fn inherited_jamming() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-022", "T-CAR"])); // Betamon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
    #[test]
    fn effect_played_betamon_attack_lock_ends_this_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let game = witness::kaiser_game(owner, "BT15-022", "EX4-018");
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::Attack
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(
                !crate::restriction_active(engine.game(), &registry, 10, Restriction::Attack),
                "the restriction has ended even during the intervening own turn"
            );
        }
    }
}
