//! ST17-05 Gargomon（ガルゴモン） — Green/Black Digimon, Lv.4, DP 5000, play cost 6, Champion, [Beastkin],
//! Vaccine.
//! Digivolve: Green Lv.3: Cost 3 / Black Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Terriermon]/[Lopmon] in name: Cost 2
//!         [Your Turn][Once Per Turn] When this Digimon becomes suspended, 1 of your Digimon gains
//!           ＜Jamming＞ for the turn.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_05::GRANT_PROMPT;

fn when_suspended_grant_jamming(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    // "When THIS Digimon becomes suspended" — the broadcast event must name self.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-05",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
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
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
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
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("テリアモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("ロップモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon becomes suspended, 1 of your Digimon gains ＜Jamming＞ for the turn.",
            "【自分のターン】［ターンに1回］このデジモンがレストしたとき、ターン終了まで、自分のデジモン1体は≪ジャミング≫を得る。",
            "【我方回合】［每回合1次］此數碼寶貝休息時，在回合結束前，我方1隻數碼寶貝獲得《干擾》。",
            "【我方的回合】[每回合1次]当此数码宝贝转换为休息状态时，直到回合结束为止，我方的1只数码宝贝获得《干扰》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_suspended_grant_jamming(ctx),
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_jamming_when_it_becomes_suspended_by_attacking() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST17-05"]));
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-OPP"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        // Attacking suspends Gargomon → its WhenSuspended fires; grant target forced to self.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        if r == StepResult::AwaitDecision {
            assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Jamming),
            "becoming suspended granted ＜Jamming＞"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = true;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
