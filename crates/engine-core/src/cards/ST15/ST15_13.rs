//! ST15-13 HiAndromon（ハイアンドロモン） — Black Digimon, Lv.6, DP 12000, play cost 11, Mega, [Cyborg], Vaccine.
//! Digivolve: Black Lv.5 cost 4.
//! Effect: ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//!         [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 8 or less.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞ printed icon (`Property::Blocker`).
//! - [When Digivolving] `When::WhenDigivolving` (ActiveAt::Top): delete 1 opponent Digimon whose
//!   printed play cost is ≤ 8 (`Filter::opponent_digimon().max_play_cost(8)` → `Op::Delete`). No
//!   legal target ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_13::DELETE_OPP;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(8),
        false,
        &DELETE_OPP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-13",
    name: "ハイアンドロモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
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
            "[When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 8 or less.",
            "【進化時】登場コスト8以下の相手のデジモン1体を消滅させる。",
            "【進化時】消滅對方1隻登場消耗值8以下的數碼寶貝。",
            "【进化时】消灭对方1只登场费用不高于8的数码宝贝。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHP8",
        name: "Cheap8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8), // ≤ 8 ⇒ a valid target
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRC9",
        name: "Pricey9mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9), // > 8 ⇒ NOT a valid target
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn blocker_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-13"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn when_digivolving_deletes_only_a_cost_eight_or_less_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // A Lv.5 black base from a previous turn to digivolve HiAndromon onto.
        g.players[0].battle.push(stack_of(1, &["T-BLK5"]));
        g.players[0].hand = vec!["ST15-13".into()];
        g.players[1].battle.push(stack_of(10, &["T-CHP8"])); // cost 8 — deletable
        g.players[1].battle.push(stack_of(11, &["T-PRC9"])); // cost 9 — out of range
        let mut e = Engine::new(g, &reg);
        // Digivolve onto the Lv.5 base → [When Digivolving] fires; only iid 10 (cost 8) is legal.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // cost 8 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // cost 9 survives
    }
}
