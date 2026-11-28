//! ST17-03 Lopmon（ロップモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve][Kokomon]: Cost 0
//!         [Main][Once Per Turn] 1 of your Digimon gains ＜Alliance＞ for the turn.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_03::GRANT_PROMPT;

fn main_grant_alliance(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Alliance,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-03",
    name: "ロップモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] is a bare bracketed name: it states
            // NO colour and NO level, so this line carries neither. A level gate
            // here would be the pool talking, not the card — every [Kokomon] happens to be a
            // Lv.2 today, and that is a dated fact, not a rule.
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("チョコモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】［ターンに1回］",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] 1 of your Digimon gains ＜Alliance＞ for the turn.",
            "【メイン】［ターンに1回］ターン終了まで、自分のデジモン1体は≪連携≫を得る。",
            "【主要】［每回合1次］在回合結束前，我方1隻數碼寶貝獲得《聯手》。",
            "【主要】[每回合1次]直到回合结束为止，我方的1只数码宝贝获得《联协》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| main_grant_alliance(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_grants_alliance_for_the_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST17-03"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        if r == StepResult::AwaitDecision {
            assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "Lopmon's [Main] granted ＜Alliance＞"
        );
    }
}
