//! ST15-09 Knightmon（ナイトモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Warrior], Data.
//! Digivolve: Black Lv.4 cost 3.
//! Effect: [On Play] Delete 1 of your opponent's Digimon with a play cost of 5 or less.
//! Inherited: (none)
//! Security: (none)
//!
//! - [On Play] `When::OnPlay` (ActiveAt::Top): delete 1 opponent Digimon whose printed play cost is
//!   ≤ 5 (`Filter::opponent_digimon().max_play_cost(5)` → `Op::Delete`). No legal target ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_09::DELETE_OPP;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_OPP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-09",
    name: "ナイトモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    traits: &[crate::TypeTrait::WARRIOR],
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
            "[On Play] Delete 1 of your opponent's Digimon with a play cost of 5 or less.",
            "【登場時】登場コスト5以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻登場消耗值5以下的數碼寶貝。",
            "【登场时】消灭对方1只登场费用不高于5的数码宝贝。",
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

    static CHEAP: CardDef = CardDef {
        number: "T-CHP5",
        name: "Cheap5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5), // ≤ 5 ⇒ a valid target
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRC6",
        name: "Pricey6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6), // > 5 ⇒ NOT a valid target
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn on_play_deletes_only_a_cost_five_or_less_digimon() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST15-09".into()];
        g.players[1].battle.push(on_field(10, "T-CHP5")); // cost 5 — deletable
        g.players[1].battle.push(on_field(11, "T-PRC6")); // cost 6 — out of range
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        // Playing Knightmon fires [On Play]; only the cost-5 Digimon (iid 10) is a legal target.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // cost 5 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // cost 6 survives
    }
}
