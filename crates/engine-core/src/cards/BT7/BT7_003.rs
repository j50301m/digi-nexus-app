//! BT7-003 Pusurimon（プスリモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞,
//!            1 of your opponent's Digimon gets -1000 DP for the turn.
//! Security: (none)
//!
//! References: Q1503.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_003::DP_PICK;

fn on_trashed_by_digi_burst(ctx: &Ctx) -> RunResult {
    let Event::TrashedAsDigiBurstCost { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon's ＜Digi-Burst＞" — the burst is on the controller's own Digimon. The owner of
    // the trashed card is the controller; [Your Turn] holds for a burst (the controller's action).
    if owner != ctx.controller || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -1000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-003",
    name: "プスリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このターンの間、相手のデジモン1体のDPを-1000する。",
            "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，在這個回合，對方1隻數碼寶貝的DP值-1000。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_trashed_by_digi_burst(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Digi-Burst 1＞ host: [Main] trash 1 chosen digivolution card (the burst cost), then gain 1
    // memory (the effect — must resolve BEFORE Pusurimon's -1000 per Q1503).
    static BURSTER: CardDef = CardDef {
        number: "T-BURST",
        name: "Bursermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(1)],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| digivolution_card_count(ctx.game, me) >= 1)
                })),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                            digiburst: true,
                            selected: None,
                        },
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn debuffs_opponent_after_digi_burst_resolves() {
        let reg = Registry::new(vec![&CARD, &BURSTER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Burster over Pusurimon (the burst-cost under-card).
        g.players[0].battle.push(stack(1, &["BT7-003", "T-BURST"]));
        g.players[1].battle.push(stack(10, &["T-FOE"])); // the -1000 target
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-BURST".to_string()],
            "Pusurimon trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT7-003"),
            "in the trash (no return)"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "the ＜Digi-Burst＞ effect (gain 1) still resolved (Q1503: it first)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 1000,
            "foe -1000 DP"
        );
    }

    // No opponent Digimon ⇒ the inherited box is a clean no-op (the burst effect still resolves).
    #[test]
    fn no_target_is_noop() {
        let reg = Registry::new(vec![&CARD, &BURSTER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["BT7-003", "T-BURST"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|x| x == "BT7-003")
        );
    }
}
