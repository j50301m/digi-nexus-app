//! BT3-057 MegaGargomon（セントガルゴモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Mega, [Machine], Vaccine.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon. It doesn't unsuspend during
//!         your opponent's next unsuspend phase.
//!         [Your Turn] While your opponent has a suspended Digimon in play, this Digimon gains
//!         ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_057::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "Suspend 1 of your opponent's Digimon" — mandatory if able.
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    // "It doesn't unsuspend during your opponent's next unsuspend phase" — scoped to that target.
    Ok(Outcome::Sequence(vec![
        Op::Suspend { iid: t.clone() },
        Op::SkipNextUnsuspend { iid: t },
    ]))
}

// [Your Turn] While the opponent has a suspended Digimon in play, ＜Security Attack +1＞.
fn sec_plus1_while_opponent_suspended_condition(pctx: &PersistentCtx) -> bool {
    if pctx
        .matching(InstanceFilter::opponent_digimon().suspended(true))
        .is_empty()
    {
        return false;
    }
    true
}

pub static CARD: CardDef = CardDef {
    number: "BT3-057",
    name: "セントガルゴモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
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
    traits: &[crate::TypeTrait::MACHINE],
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
            "[When Digivolving] Suspend 1 of your opponent's Digimon. It doesn't unsuspend during your opponent's next unsuspend phase.",
            "【進化時】相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
            "【進化時】使對方1隻數碼寶貝休息。在對方下一個活動階段，該數碼寶貝無法為活動狀態。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: sec_plus1_while_opponent_suspended_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving G5 → MegaGargomon suspends the opponent's Digimon AND restricts
    // it from unsuspending.
    #[test]
    fn when_digivolving_suspends_and_restricts() {
        let reg = Registry::new(vec![&CARD, &G5, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["BT3-057".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert!(opp.suspended, "the opponent's Digimon was suspended");
        assert!(!crate::state::restriction_active(
            c,
            &reg,
            10,
            Restriction::Unsuspend
        ));
        let mut phase = c.clone();
        phase.turn = 1;
        phase.turn_count += 1;
        phase.phase = Phase::Unsuspend;
        assert!(
            crate::state::restriction_active(&phase, &reg, 10, Restriction::Unsuspend),
            "locked during the named phase"
        );
    }

    // [Your Turn] ＜Security Attack +1＞ is live only while the opponent has a suspended Digimon.
    #[test]
    fn sec_attack_plus1_while_opponent_has_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT3-057"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended ⇒ condition met
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        // Unsuspend the opponent ⇒ no bonus.
        g.players[1].battle[0].suspended = false;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        // [Your Turn]: dormant on the opponent's turn even with a suspended Digimon.
        g.players[1].battle[0].suspended = true;
        g.turn = 1;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    #[test]
    fn next_phase_lock_allows_cyclonic_kick_after_phase() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for player in &mut game.players {
                player.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT3-054".into()]));
            game.players[0].hand.push("BT3-057".into());
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["BT3-054".into()]).with_suspended(true));
            game.players[1].hand.push("BT4-108".into());
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                },
                &[Answer::Iids(vec![10])],
            );
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(
                (engine.game().turn, engine.game().phase),
                (1 - seat, Phase::Main)
            );
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "the named phase keeps the target rested"
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::UseOption {
                    player: 1 - seat,
                    hand_idx: 0,
                },
                &[Answer::Iids(vec![10]), Answer::Iids(vec![1])],
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "Cyclonic Kick can unsuspend after the named phase"
            );
        }
    }
}
