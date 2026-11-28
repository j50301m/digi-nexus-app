//! BT17-005 Tsumemon（ツメモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Unidentified].
//! Effect: (none)
//! Inherited: [On Deletion] If this Digimon had the [Unidentified] trait, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[On Deletion]` (`ActiveAt::Inherited`, BT13-062 idiom): fires when the Digimon this
//!   card sits UNDER as a digivolution card is deleted (§4-3-3 / §15-3-4 "this card"). The instance
//!   is already gone (`ctx.self_iid` is `None`), so "this Digimon" (the deleted CARRIER) is read
//!   from `Event::Deleted`: `top` = the carrier's deleted top card, `owner` = its controller.
//! - "If this Digimon HAD the [Unidentified] trait" — read the effective facts before deletion's traits (the
//!   carrier's effective traits at deletion; a granted trait can't be re-read once the instance is
//!   gone, so the printed top traits cover the faithful case). If so, gain 1 memory for `owner`.

use crate::card_query::catalog::bt17_005 as query;
use crate::cards::prelude::*;

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let had_unidentified = ctx
        .acting_card_facts()
        .is_some_and(|facts| facts.matches_trait(&query::TRAIT_EXACT_1));
    if !had_unidentified {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-005",
    name: "ツメモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If this Digimon had the [Unidentified] trait, gain 1 memory.",
            "【消滅時】このデジモンが特徴に「種族不明」を持っていたなら、メモリー+1。",
            "【消滅時】若此數碼寶貝擁有「種族不明」特徵，記憶體+1。",
            "【消灭时】若此数码宝贝拥有“种族不明”特征，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNID_TOP: CardDef = CardDef {
        number: "T-UNID",
        name: "Unidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // p1's attacker deletes p0's [Unidentified]-trait carrier holding Tsumemon → p0 gains 1 memory.
    #[test]
    fn deletion_of_unidentified_carrier_gains_memory() {
        let reg = Registry::new(vec![&CARD, &UNID_TOP, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        // p0: Unidmon (has [Unidentified]) over a buried Tsumemon, suspended so p1 can attack it.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-005", "T-UNID"], true));
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            crate::memory_from(c, 0) > before,
            "p0 gained 1 memory (had [Unidentified])"
        );
    }

    // A carrier WITHOUT the [Unidentified] trait → no memory gained.
    #[test]
    fn deletion_of_non_unidentified_carrier_no_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-005", "T-PLN"], true));
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before,
            "no [Unidentified] → no memory"
        );
    }
}
