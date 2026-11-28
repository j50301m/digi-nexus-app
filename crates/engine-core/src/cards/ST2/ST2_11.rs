//! ST2-11 MetalGarurumon（メタルガルルモン） — Blue Digimon, Lv.6, DP 11000, play cost 12, [Cyborg].
//! Digivolve: cost 4 from Lv.5 Blue.
//! Effect: [When Attacking][Once Per Turn] Unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Attacking suspends the attacker (§11-2). The [When Attacking] effect then
//! unsuspends MetalGarurumon immediately, allowing it to attack again or be used
//! as a blocker later in the turn.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-11",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Mega,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] Unsuspend this Digimon.",
            "【アタック時】［ターンに1回］このデジモンをアクティブにする。",
            "【攻擊時】［每回合1次］此數碼寶貝置為活動狀態。",
            "【攻击时】［每回合1次］将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| match ctx.self_iid.clone() {
                Some(iid) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }])),
                None => Ok(Outcome::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn when_attacking_unsuspends_metal_garurumon() {
        // §11-2 suspends the attacker at declaration, then [When Attacking] fires and
        // unsuspends MetalGarurumon. After the attack resolves it must NOT be suspended.
        let reg = Registry::new(vec![&CARD, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker: MetalGarurumon (iid 1), not suspended, not played this turn.
        g.players[0].battle.push(stack_of(1, &["ST2-11"], false));
        // p1 has one non-Digimon security card so the attack ends without a win.
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // The [When Attacking] unsuspend fires, so the attacker is NOT suspended after.
        assert!(!e.committed().players[0].battle[0].suspended);
    }
}
