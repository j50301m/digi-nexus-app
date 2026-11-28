//! ST9-13 GranKuwagamon（グランクワガーモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Mega, [Insectoid], Free.
//! Digivolve: cost 3 from a Lv.5 Green.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [When Digivolving] This Digimon gets +4000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-4.

use crate::cards::prelude::*;

fn when_digivolving_plus_4000(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST9-13",
    name: "グランクワガーモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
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
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::SecurityAttack(1)],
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
            "[When Digivolving] This Digimon gets +4000 DP for the turn.",
            "【進化時】このターンの間、このデジモンのDPを+4000する。",
            "【進化時】此回合內，此數碼寶貝的DP值+4000。",
            "【进化时】本回合中，此数码宝贝的DP+4000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_plus_4000(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_security_attack_plus_1() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST9-13"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn when_digivolving_gives_plus_4000_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 digivolve
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // Lv.5 green base (7000)
        g.players[0].hand = vec!["ST9-13".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 15000); // 11000 + 4000
    }
}
