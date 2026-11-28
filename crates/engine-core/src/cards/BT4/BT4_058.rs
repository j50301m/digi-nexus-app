//! BT4-058 Orochimon（オロチモン） — Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Dark Dragon], Virus.
//! Digivolve: cost 3 from a Lv.4 Green.
//! Effect: [When Digivolving] 1 of your Digimon gains ＜Piercing＞ for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! A `[When Digivolving]` self-trigger granting one chosen friendly Digimon ＜Piercing＞ for the
//! turn (`Op::GrantKeyword { keyword: Kw::Piercing, duration: ThisTurn }`). Q1214: the target may
//! be Orochimon itself — `Filter::your_digimon()` includes the source (the just-digivolved top),
//! so no exclusion. The carrier always exists ⇒ never empty.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_058::GRANT_PIERCING;

pub static CARD: CardDef = CardDef {
    number: "BT4-058",
    name: "オロチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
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
            "[When Digivolving] 1 of your Digimon gains ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
            "【進化時】このターンの間、自分のデジモン1体は、≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
            "【進化時】此回合內，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
            "【进化时】本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PIERCING)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::Piercing,
                    duration: Duration::ThisTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_piercing_to_self() {
        // Q1214: Orochimon may target itself.
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-G4"]));
        g.players[0].hand = vec!["BT4-058".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // The sole friendly Digimon (the just-digivolved Orochimon, iid 1) is forced.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Piercing
        ));
    }
}
