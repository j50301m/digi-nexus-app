//! BT15-044 Mushroomon（マッシュモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Virus
//! Traits: Vegetation
//! [Effect]
//!   [On Deletion] 1 of your opponent's Digimon can't unsuspend until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0] `[On Deletion]`: a mandatory pick of 1 opponent Digimon (none → skipped) →
//!   `Op::Restrict { Restriction::Unsuspend }` for `until_their_turn_end` (the ST17/ST20 idiom:
//!   "can't unsuspend until the end of their turn" = the §6-2-1 unsuspend restriction with the
//!   `ThisTurn`/`UntilNextTurn` form chosen by which turn the deletion fired on).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_044::RESTRICT_PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Unsuspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-044",
    name: "マッシュモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] 1 of your opponent's Digimon can't unsuspend until the end of their turn.",
            "【消滅時】相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
            "【消滅時】在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
            "【消灭时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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

    // [On Deletion]: deleting Mushroomon restricts 1 opponent Digimon from unsuspending.
    #[test]
    fn on_deletion_restricts_opponent_unsuspend() {
        // A no-color Option that deletes Mushroomon (iid 1) to fire its [On Deletion].
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-044"]));
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10])); // the On Deletion restrict target
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "opponent Digimon can't unsuspend"
        );
    }
}
