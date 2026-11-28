//! EX2-031 Guardromon（ガードロモン） — Digimon / Black / Lv.4 / DP 4000 / play 5 / Champion / Virus / [Machine].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!            the opponent to attack it instead.)
//!          [On Play] 1 of your Digimon gets +3000 DP until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] (none)
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_031::DP_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-031",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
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
            "[On Play] 1 of your Digimon gets +3000 DP until the end of your opponent's turn.",
            "【登場時】次の相手のターン終了時まで、自分のデジモン1体をDP+3000。",
            "【登場時】在下一個對方回合結束前，我方1隻數碼寶貝的DP值+3000。",
            "【登场时】直到下个对方的回合结束时为止，我方1只数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_buffs_a_friendly_digimon_by_3000() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX2-031".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 3000,
            "the chosen ally gets +3000 DP"
        );
    }

    #[test]
    fn guardromon_has_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX2-031"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
    #[test]
    fn guardromon_survives_current_opponent_end_until_the_next_one() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let game = witness::kaiser_game(owner, "EX2-031", "BT14-062");
            let base_dp = crate::effective_dp(&game, &registry, 1);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player,
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                base_dp + 3000
            );
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(
                    crate::effective_dp(engine.game(), &registry, 1),
                    base_dp + 3000,
                    "next opponent end excludes both the current opponent end and the intervening own end"
                );
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), base_dp);
        }
    }
    #[test]
    fn own_play_guardromon_control_reaches_only_upcoming_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![witness::instance(1, &["ST1-03"])];
            game.players[owner].hand = vec!["EX2-031".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 5000);
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 5000);
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 2000);
        }
    }
}
