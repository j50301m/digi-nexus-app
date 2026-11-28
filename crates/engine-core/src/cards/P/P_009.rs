//! P-009 アグモン — Red Lv.3 Digimon; DP 2000; play cost 3; 成長期; ワクチン種; 爬虫類型.
//! Digivolve: Red Lv.2 for 0. Main/security: none.
//! Inherited: 【自分のターン】このデジモンが名称に「グレイモン」を含む間、このデジモンのDPを+2000する。

use crate::card_query::catalog::p_009 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-009",
    name: "アグモン",
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.this_instance()
                    .and_then(|instance| top_card_def(ctx.game, ctx.registry, instance.iid()))
                    .is_some_and(|card| card.matches_name(&query::GREYMON))
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "inherited-1",
        registrations: &[],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] While this Digimon has [Greymon] in its name, it gets +2000 DP.",
            "【自分のターン】このデジモンが名称に「グレイモン」を含む間、このデジモンのDPを+2000する。",
            "【我方回合】此數碼寶貝在名稱包含「暴龍獸」時，此數碼寶貝的DP值+2000。",
            "【我方的回合】此数码宝贝名称中包含“暴龙兽”期间，此数码宝贝DP+2000。",
        ),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inherited_bonus_requires_greymon_and_your_turn_and_applies_in_battle() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["P-009".into(), "ST1-07".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["P-009".into(), "ST1-03".into()]));
        game.players[0]
            .battle
            .push(Instance::new(3, vec!["P-009".into()]));
        assert_eq!(crate::effective_dp(&game, &registry, 1), 6000);
        assert_eq!(crate::effective_dp(&game, &registry, 2), 2000);
        assert_eq!(crate::effective_dp(&game, &registry, 3), 2000);
        game.turn = 1;
        assert_eq!(crate::effective_dp(&game, &registry, 1), 4000);
        game.turn = 0;
        game.players[1].security = vec!["ST1-02".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert!(engine.committed().players[1].security.is_empty());
    }
}
