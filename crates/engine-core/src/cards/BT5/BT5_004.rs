//! BT5-004 Yokomon（ピョコモン） — Green Digi-Egg, Lv.2, In-Training, [Bulb].
//! Effect: [Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞,
//!         1 of your Digimon gets +2000 DP for the turn.
//! Inherited: (none — a Digi-Egg's printed effect IS its inherited effect)
//! Security: (none)
//!
//! M4 (BT4-008/021/052/064/077 family): a `When::TrashedAsDigiBurstCost` reactor. The
//! [`Event::TrashedAsDigiBurstCost`] is enqueued PENDING when this very card is trashed as the
//! ＜Digi-Burst x＞ cost (§16-14), so it resolves AFTER the burst effect (Q1155). Gate `[Your Turn]`
//! with `owner == controller` (the card was trashed from the controller's OWN ＜Digi-Burst＞), then a
//! labeled pick of 1 of your Digimon for +2000 DP this turn. No candidate ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_004::DP_PICK;

fn trashed_by_burst(ctx: &Ctx) -> RunResult {
    let Event::TrashedAsDigiBurstCost { owner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || *owner != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] + your own ＜Digi-Burst＞
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-004",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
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
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, 1 of your Digimon gets +2000 DP for the turn.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このターンの間、自分のデジモン1体のDPを+2000する。",
            "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，在這個回合，我方1隻數碼寶貝的DP值+2000。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，本回合中，我方1只数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trashed_by_burst(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Digi-Burst 1＞ Champion: [Main] trash 1 chosen digivolution card as the burst cost,
    // then gain 1 memory (a trivial payoff so the burst body resolves).
    static BURSTER: CardDef = CardDef {
        number: "T-BURST",
        name: "Bursermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_after_digiburst_trashes_this_egg() {
        let reg = Registry::new(vec![&CARD, &BURSTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Yokomon is Bursermon's ONLY digivolution card → the ＜Digi-Burst 1＞ pick is forced onto it.
        g.players[0].battle.push(inst(1, &["BT5-004", "T-BURST"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // The reactor offers a +2000 target — choose Bursermon itself (the only Digimon).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT5-004"),
            "egg trashed by burst"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "5000 + 2000 from the reactor"
        );
    }
}
