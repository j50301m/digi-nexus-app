//! BT5-039 ShootingStarmon（シューティングスターモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Super Major],
//! Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Deletion]: a self self-deletion trigger (§15-8-3) — pick 1 opponent Digimon →
//! `Op::ModifyDp { -3000, ThisTurn }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_039::PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-039",
    name: "シューティングスターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::SUPER_MAJOR],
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
            "[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【消滅時】このターンの間、相手のデジモン1体のDPを-3000する。",
            "【消滅時】此回合內，對方1隻數碼寶貝的DP值-3000。",
            "【消灭时】本回合中，对方1只数码宝贝的DP-3000。",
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Deleting ShootingStarmon (via an effect) fires its [On Deletion]: -3000 to a chosen opponent.
    #[test]
    fn on_deletion_reduces_opponent_dp() {
        // A simple deleter: [Main] delete 1 of your own Digimon (for the test trigger).
        static SUICIDE: CardDef = CardDef {
            number: "T-SUI",
            name: "Suimon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &SUICIDE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT5-039")); // gets deleted
        g.players[0].battle.push(on_field(2, "T-SUI")); // the deleter
        g.players[1].battle.push(on_field(5, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![5]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 5), 2000); // 5000 − 3000
    }
}
