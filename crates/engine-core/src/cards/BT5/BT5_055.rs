//! BT5-055 BanchoLillymon（バンチョーリリモン） — Green Digimon, Lv.6, DP 11000, play cost 11, Mega, [Fairy/Boss], Data.
//! Digivolve: Green Lv.5: Cost 3.
//! Effect: [On Deletion] Return 1 of your opponent's suspended Digimon to the bottom of its owner's
//!         deck. Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Deletion]: pick 1 of the opponent's SUSPENDED Digimon (`Filter::opponent_digimon().suspended
//! (true)` — a stock filter dimension) → `Op::ReturnToDeckBottom { iid, top: false }`. §4-7-8: the top goes to
//! the deck bottom and the rest of the stack (digivolution + link cards) is trashed at the same
//! time, which IS the "trash all of the digivolution cards of that Digimon" sentence — no separate
//! op needed.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_055::PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().suspended(true), false, &PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-055",
    name: "バンチョーリリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::BOSS],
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
            "[On Deletion] Return 1 of your opponent's suspended Digimon to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
            "【消滅時】レスト状態の相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
            "【消滅時】將對方1隻休息狀態的數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
            "【消灭时】将对方1只处于休息状态的数码宝贝放回到其卡组最下方。丢弃该数码宝贝所有的进化源。",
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

    static OPP_TOP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUICIDE: CardDef = CardDef {
        number: "T-SUI",
        name: "Suimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Deleting BanchoLillymon returns a suspended opponent Digimon to the deck bottom; its
    // digivolution card is trashed (§4-7-8).
    #[test]
    fn on_deletion_returns_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &SUICIDE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT5-055"], false)); // gets deleted
        g.players[0].battle.push(inst(2, &["T-SUI"], false)); // the deleter
        // Opponent suspended Digimon over 1 digivolution card.
        g.players[1].battle.push(inst(5, &["T-OU", "T-OPP"], true));
        g.players[1].deck = vec![];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![5]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the suspended opponent left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-OPP"),
            "top → deck bottom"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OU"),
            "its digivolution card was trashed"
        );
    }

    // An UNSUSPENDED opponent Digimon is not a legal target (filter = suspended only).
    #[test]
    fn unsuspended_opponent_not_targetable() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &SUICIDE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT5-055"], false));
        g.players[0].battle.push(inst(2, &["T-SUI"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false)); // unsuspended → not a target
        let mut e = Engine::new(g, &reg);
        // No suspended opponent → the [On Deletion] resolves with nothing to return.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 5),
            "unsuspended opponent untouched"
        );
    }
}
