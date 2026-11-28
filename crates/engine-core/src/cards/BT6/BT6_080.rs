//! BT6-080 Ornismon（オニスモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Ancient Bird], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [On Play] Delete 1 of your opponent's level 5 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Security Attack +1＞ icon → `properties: &[Property::SecurityAttack(1)]`.
//! - effect[0] `[On Play]` (`When::OnPlay`): delete 1 opponent Digimon of level ≤5 — a mandatory
//!   labeled pick (forced when one), `Op::Delete`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_080::DELETE_LE5;

fn on_play_delete_le5(ctx: &Ctx) -> RunResult {
    let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_LE5)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-080",
    name: "オニスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::ANCIENT_BIRD],
    properties: &[Property::SecurityAttack(1)],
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
            "[On Play] Delete 1 of your opponent's level 5 or lower Digimon.",
            "【登場時】Lv.5以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻Lv.5以下的數碼寶貝。",
            "【登场时】消灭对方1只等级不高于Lv.5的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_delete_le5(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_security_attack_plus_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-080"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // [On Play]: delete 1 opponent Lv.≤5 Digimon; the Lv.6 one is not targetable.
    #[test]
    fn on_play_deletes_one_opponent_le5() {
        let reg = Registry::new(vec![&CARD, &OPP_LV5, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15; // headroom for the cost-12 play
        g.players[0].hand = vec!["BT6-080".into()];
        g.players[1].battle.push(stack_of(10, &["T-LV5"]));
        g.players[1].battle.push(stack_of(11, &["T-LV6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10])); // the only Lv.≤5 target
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.6 opponent untouched"
        );
    }
}
