//! BT8-013 BetelGammamon（ベテルガンマモン） — Red Digimon, Lv.4, DP 6000, play cost 5, Champion, [Dragonkin], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn grant_blitz(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: iid }]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT8-013",
    name: "ベテルガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGONKIN],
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
            "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
            "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
            "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
            "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| grant_blitz(ctx),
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_blitz_on_digivolve() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4; // affords the cost-2 digivolve
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-013".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "BetelGammamon gained ＜Blitz＞ on digivolve"
        );
    }

    // Possession does not require activating the printed effect.
    #[test]
    fn holds_blitz_without_digivolving() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT8-013"])); // placed directly, not digivolved
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blitz),
            "the printed Blitz effect is held without resolving it"
        );
    }
}
